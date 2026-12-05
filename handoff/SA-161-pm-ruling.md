**Task ID:** SA-161-channels（PM 裁決）
**From:** PM
**To:** SA（wD:p18）；副本 Lead（wD:pT）
**Date:** 2026-12-05
**依據:** handoff/SA-161-channels.md；oh-my-moda/docs/requirements/sa/REQ-161-channels.md；SA-156／SA-158／SA-159／SA-160 裁決體例；AGENTS.md §4.3；ommd 現況實測（2026-12-05）

## 裁決結論

**條件式核准立項（M3，實驗性）。不駁回。無 Gate 1。派工前置：REQ-005 transport 落地＋SA 依本裁決修訂 REQ-161。** 全 OQ 於本裁決結案。

## (a) 立項與里程碑

核准入 backlog，**SA-161**，Source=sa、M3、Priority=Medium、Work Stream=lead、Status=Pending（已登錄，commit 8cb276a）。

不駁回的理由：對標 CC channels（research preview）；channels 是 ommd 目前完全缺失的「外部系統 → 進行中會話」入站路徑，與 REQ-158（agent teams）、REQ-160（workflows）、REQ-140（跨會話）正交；雙向能力（reply tool）與 permission relay 直接擴展既有 MCP 與 permission 基礎設施，而非平行造輪。moda 端點無關（純本機 MCP 協定），任何 OpenAI 相容端點皆可。
不無條件核准的理由：(1) 硬依賴 REQ-005 的 stdio/JSON-RPC transport **目前不存在**——2026-12-05 實測 `crates/oh-my-moda-agent/src/tool/mcp.rs` 明示「no MCP transport is implemented in this build」，SA-005 backlog 標 Verified 僅涵蓋 allow-list 閘門語意（SA-052），不涵蓋 transport；(2) permission relay 把「遠端遠端核准本機工具呼叫」開了一道門，屬高安全敏感介面；(3) org 控制與注入暴露面需裁決才能動工。

Milestone：M3，不得早於 REQ-005（transport）落地並驗收。與 REQ-158／REQ-160 正交，可並行設計，不排先後。M2 不動。

## (b) OQ-1～OQ-8 逐項裁決

- **OQ-1（產品線／里程碑）**：納入產品線，M3 實驗性。預設行為照抄 CC：僅 `--channels` 顯式列名者註冊；不預設啟用；文件標示 research preview。若 SA 後續評估認為應整體剔除，另以變更單提出，不在此案。
- **OQ-2（org 控制載體）**：ommd 已有 managed settings 載體（`$OMD_MANAGED_SETTINGS_FILE`，否則 `/etc/oh-my-moda/managed-settings.json`；唯讀、managed 優先序；見 `crates/oh-my-moda-config/src/settings.rs`）。裁決：`channelsEnabled`（總開關）與 `allowedChannelPlugins`（允許清單；空陣列＝全擋；僅 channelsEnabled=true 時生效）由 **managed settings** 承載，不下放 user/project 層。語意：未設定時**預設允許**（對齊 CC Console API-key 組織行為；ommd 無 claude.ai 帳號體系，Team/Enterprise 預設阻擋不適用）；managed 明示 `false` 則全擋。managed settings 載入失敗時沿用 REQ-118 fail-visible 語意：略過＋啟動警告，channels 視為未設定（預設允許）——session 級 `--channels` 顯式 opt-in 為主安全邊界，不因 org 層解析失敗而改變此邊界。警告訊息比照 REQ-118 限制揭露（檔案路徑＋原因類別，不含設定值）。AC-161-11 據此驗收。
- **OQ-3（旗標命名）**：沿用 CC 名稱 `--channels` 與 `--dangerously-load-development-channels`。ommd 無命名衝突，不做 ommd 化改寫；與 CC 肌肉記憶一致。`-p`／SDK 下 development flag 忽略並警告（FR-161-03／17 原文照抄）。
- **OQ-4（relay 工具範圍）**：**照抄 CC，不分類**。不新增 `channelRelayAllowTools`，不對工具類別設限；relay 範圍僅限 tool-use 審批（Bash／Write／Edit 等），folder trust 與 MCP server consent dialog **不 relay**（FR-161-13 紅線不變）。安全邊界由：(1) `--channels` opt-in、(2) server 端 sender gating／pairing（FR-161-15 文件紅線）、(3) first-answer-wins＋未結案 request_id 比對（FR-161-12）、(4) managed settings 總開關（OQ-2）共同構成。文件須明示：經 channel 遠端批准 `rm -rf` 之類操作的風險由部署者以 sender allowlist 自負。不做工具分類——無 CC 依據、製造行為分歧。
- **OQ-5（注入暴露面／prompt injection）**：**照抄 CC，不加 per-event 權限降級**。`<channel>` 事件以 user-role 注入為 CC 既定語意，ommd 不發明降權機制（降權會使 channel 事件觸發的工具呼叫偏離既有 permission 矩陣，且無法與 CC 對齊測試）。安全邊界＝FR-161-15（sender gating 為 server 責任、文件警示）＋FR-161-16（channel 內容視為不可信輸入；工具呼叫一律走完整 permission 矩陣；bypassPermissions 下 channel 可觸發任意工具——文件明示風險）＋不註冊未列名 server（FR-161-02）。紅線：FR-161-15／16 實作與驗收不得放寬；不得在 FR 中新增「channel 事件免權限」捷徑。
- **OQ-6（plugin 形式）**：**一期僅 `server:<name>`；`plugin:<name>@<marketplace>` 列二期**。一期實作 `--channels plugin:...` 時應明確報錯「plugin channels 於二期支援」，不得靜默忽略或誤註冊。前置：ommd plugin 系統成熟度（現多個 plugin 相關 REQ 仍 Pending）。二期另案裁決。
- **OQ-7（佇列策略）**：ommd 自定（CC 未規範），定案如下：單一 session channel 事件佇列上限 **100 則**（常數）；滿佇列時 **drop-oldest** 並寫 warn log（事件價值隨時間衰減，即時性優先於完整性）；單一 assistant turn 併批投遞上限 **20 則**，超過分多輪投遞；session 關閉時未處理事件**丟棄並記錄**，不阻塞關閉、不錯誤退出。NFR-161-02 依此驗收；佇列上限與併批上限日後可提案調整（須 PM 核可）。
- **OQ-8（moda 平台關係）**：**不做**任何 moda 平台整合。Channel 為純本機功能；moda 不管控 channel 清單、不代管 pairing、不做任何雲端仲介。與 REQ-156／157 的「端點未知數」不同類，此為「不做」裁決而非暫緩。

## (c) 依賴與排序

1. **REQ-005（MCP）— 硬前置，現況不滿足**。現況：`--mcp-config` allow-list 閘門已實作（SA-052），但 stdio/JSON-RPC transport、`initialize` capability 協商、`notifications/*` 接收皆不存在。**SA-005 標 Verified 僅涵蓋閘門語意，不得據此派工 REQ-161。** 派工前置：REQ-005 transport 完成並驗收（或 Lead 提出等價拆分方案並經 PM 認可）。
2. REQ-066（/mcp 子命令，SA-086 Pending）、REQ-122／REQ-131（/mcp Server message 列，SA-131 Pending）：FR-161-19 的 `/mcp` 面板 channel 狀態**不硬依賴**二者落地——FR-161-19 可先以最小實作呈現（channel server 連線狀態＋failed stderr 尾行），完整面板對齊隨 SA-086／SA-131 落地。
3. REQ-011 settings（Done）：OQ-2 的 managed settings 載體即現成層，無需新載體。
4. REQ-154（渲染層）：FR-161-19 不依賴（無專用 UI）；不阻塞。
5. 與 REQ-158／REQ-160／REQ-140 正交，可並行設計。
6. Permission relay 落點＝既有 permission 矩陣（REQ-006，Done；SA-153 強化 Pending 不影響本案）。

## (d) 派工前置

1. **SA**：依本裁決修訂 REQ-161 本文（OQ-2 managed settings 語意細化、OQ-6 plugin: 一期明確拒絕＋錯誤訊息、OQ-7 佇列常數 100／drop-oldest／併批 20／session 關閉丟棄＋log、OQ-1～8 結案標記），合入 main 後回報。
2. **Lead**：(1) 回報 REQ-005 transport 落地計畫與時程（或提出拆分方案）；(2) SA-161 排程於 REQ-005 完成之後；(3) 併同回報 SA-158／SA-160 前置（REQ-035／REQ-158 進度、JS runtime 實測選型、REQ-154 進度）。
3. 未滿足 (1)(2) 前不得派工。

## 其他

- 紅線不變：FR-161-13（folder trust／MCP consent 不 relay）、FR-161-15（sender gating 為 server 責任、文件警示）、FR-161-16（注入＝不可信輸入、完整 permission 矩陣、bypassPermissions 風險明示）。實作與驗收不得放寬。
- FR-161-11 sanitization 規格（中和方向字元／空白摺疊／3,500 code points／`[REDACTED]`／`(value unserializable)`）為驗收紅線，不得放寬；AC-161-07／08 照驗。
- 文件須明示：未經 `--channels` 列名的 server 永不註冊；ommd 不驗證遠端 sender；`--dangerously-load-development-channels` 於 `-p`/SDK 下忽略（FR-161-17）。
- backlog 備註同步更新（本次一併提交）。
- 與 REQ-158／REQ-160 命名一致：本案不引入新旗標族，僅 `--channels` 與 CC 同名；SA-161 編號沿用。

## 後續動作

1. PM → SA：本裁決回覆；SA 依 (d)(1) 修訂 REQ-161 後回報。
2. PM → Lead：SA-161 立項（無 Gate 1；派工前置見 (d)）。
3. PM：backlog SA-161 備註更新（本次 commit）。
