**Task ID:** SA-160-dynamic-workflows（PM 裁決）
**From:** PM
**To:** SA（wD:p18）；副本 Lead（wD:pT）
**Date:** 2026-12-05
**依據:** handoff/SA-160-dynamic-workflows.md；oh-my-moda/docs/requirements/sa/REQ-160-dynamic-workflows.md；SA-158／SA-159 裁決體例；AGENTS.md §4.3

註：handoff 所列「紅線 OQ」編號與 REQ-160 本文 OQ 編號不一致。本裁決同時涵蓋兩套編號：OQ-A＝handoff 紅線（產品線／審批矩陣／UI 承載／deep-research／個人儲存路徑），OQ-B＝REQ 本文 OQ-1～OQ-8。

## 裁決結論

**條件式核准立項（M3，實驗性）。不駁回。無 Gate 1（無端點未知數，但 JS runtime 選型為派工前置）。** 全 OQ 於本裁決結案；SA 先依裁決修訂 REQ-160 本文，再交 Lead 排程。

## (a) 立項與里程碑

核准入 backlog，**SA-160**，Source=sa、M3、Priority=Medium、Work Stream=lead、Status=Pending。
- 不駁回的理由：對標 CC；workflows 為 CC 現行主打的第四種編排模式（腳本化 fan-out，數十至數百 agents），ommd 現無對應能力；與 agent teams 互補不重疊（workflows＝一次性編排腳本、agent teams＝持續性 lead-teammate 協作）。
- 里程碑：**M3，且不得早於 REQ-158 派工；建議與 REQ-158 同批設計、分批實作（REQ-158 先）**。不得早於 REQ-035（spawn 基礎設施）。
- 不無條件核准的理由：規模大（跨 runtime／UI／儲存／權限）；JS runtime 選型未定；UI 層依賴 REQ-154；與 REQ-158 共享 spawn／usage 記帳層，須同批設計避免雙軌。

## (b) 紅線裁決（handoff 版）

**OQ-A1（產品線／里程碑）**：納入產品線，M3 實驗性。啟用面照抄 CC：預設可用但以 `disableWorkflows`／`CLAUDE_CODE_DISABLE_WORKFLOWS=1` 可關閉；`ultracode` 僅人類親打生效；文件標示實驗性質。不新增 ommd 專屬開關語意。

**OQ-A2（審批矩陣）**：照抄 CC 語意（FR-160-05/06 原文），不依 moda 調整——審批是本機 permission 系統，與端點無關。auto＝首次提示記住、manual＝每次、bypass＝不提示、`-p`／SDK＝permission evaluation（`Workflow`／`Workflow(<name>)` allow 規則、PreToolUse allow、permission-prompt-tool）。plan mode 下 hook allow 不足。`-p` 非人類輸入、不觸發 ultracode（FR-160-03 照抄）。無任何 moda 特例。

**OQ-A3（`/workflows` UI 承載）**：依賴 REQ-154 渲染層實作最小 `/workflows` 視圖（列表＋下鑽＋按鍵 FR-160-16/17），不另立 UI REQ；REQ-154 未落地前，workflow runtime／儲存／權限（FR-160-01～15、18～21）可先行，FR-160-16/17 隨 REQ-154 落地驗收。與 SA-158 in-process 面板同一承載層，樣式一致。

**OQ-A4（`/deep-research` bundled workflow）**：一期不納入。ommd 無 WebSearch 工具；bundled workflow 機制（`workflows/` 分發、plugin 命名空間，FR-160-19/20）保留，但一期 bundled 內容為空；使用者自建 workflow 為一期範圍。`/workflow-authoring`（OQ-B5）文件歸 ommd docs，隨功能落地撰寫，不做 bundled skill。

**OQ-A5（個人級儲存路徑）**：不沿用 CC 的 `~/.claude/workflows/`。改用 **ommd config 根下 `workflows/`**（即 CC 於 config 根用 `workflows/` 的同一相對佈局，根由 ommd 的 config dir 解析，REQ-011 為準；`CLAUDE_CONFIG_DIR` 等價物有效時於其下 `workflows/`）。專案級仍為 `.claude/workflows/`（專案資產跨工具共享，對齊 CC）。symlink 拒絕規則（FR-160-18）不變。此裁決與 SA-159 seen-clones 一致：使用者層級狀態落 ommd 自己的 config/state 根，不寫共用 `~/.claude/`。

## (c) REQ 本文 OQ-1～OQ-8 裁決

- **OQ-B1（產品路線／里程碑）**：見 (a)。M3，REQ-158 之後、與之共享設計。
- **OQ-B2（JS runtime 選型）**：**不嵌 Node、不 spawn `node` 外部程序**（ommd 為單一靜態 binary，不得新增外部 runtime 依賴）。採嵌入式 JS 引擎（首選 QuickJS 系，如 `rquickjs`；若 top-level await 等語意支援不足，退 boa_engine）；純 JS 子集、無 Node API、無 fs/net 內建（FR-160-12 本來就禁腳本碰 FS/shell）。runtime 選型由 Lead 技術裁決，PM 不鎖定 crate，但「不引入 Node 依賴」為硬約束。schema 驗證、1,000 次 agent() 上限、4,096 項上限、5 次重試等 FR 語意由 ommd 側強制，不依賴引擎。
- **OQ-B3（/deep-research）**：見 OQ-A4。不納入一期。
- **OQ-B4（儲存位置／plugin 分發）**：個人級見 OQ-A5；plugin `workflows/` 分發（FR-160-19）一期不實作，列二期；專案級 `.claude/workflows/` 保留。
- **OQ-B5（`/workflow-authoring` 歸屬）**：ommd 使用者指南（docs），隨功能落地撰寫；不做 bundled skill。
- **OQ-B6（與 REQ-158 teammate／REQ-035 subagent 的共用路徑）**：三者共用 spawn 基礎設施與 usage 記帳層（`/usage` session totals 含 workflow agents）；身分不同：workflow agent 非 teammate，不生成 `~/.claude/teams|tasks/` 項目（NFR-160-05 為驗收紅線）。workflow `agent()` 與 subagent 同一 spawn 核心、帶不同 context（無主會話歷史、腳本提供 prompt）；模型選擇序 FR-160-21 照抄（spawn prompt → definition model → `CLAUDE_CODE_SUBAGENT_MODEL` → session 模型），與 REQ-158 FR-158-04 同序。
- **OQ-B7（usage-limit pause）**：ommd 無 claude.ai 用量體系，**一期不實作暫停-等待-續跑**；usage/quota 類錯誤一律視為 API 錯誤（fail fast，agent 標記 failed，run 依 resume 語意處理）。`autoContinueAtUsageLimit`、24h 上限、最多兩次等待——全部不實作；文件標示「ommd 無此語意，限額錯誤等同一般 API 錯誤」。
- **OQ-B8（ultracode／/effort 對齊）**：`/effort ultracode` 接入既有 effort 機制、隱含 xhigh（照 CC）。注意：REQ-110（repo 內為 code-review 相關檔名，是否涵蓋 effort 控制未確認）——**SA 須確認 REQ-110 是否為 effort 控制的載體；若否，`/effort ultracode` 延後至 effort 機制落地（新 REQ 或併入 REQ-126 補全），一期僅交付 `ultracode` 關鍵字觸發＋`ultracode` setting＋`disableWorkflows`/`workflowSizeGuideline`**。`/effort` 面板 Tab 切換 Ultracode 隨同延後。REQ-110 涉及範圍由 SA 在修訂 REQ-160 時註明。

全 OQ 結案，無殘留開放項。

## (d) 依賴與排程

- 硬依賴：REQ-035（spawn 基礎設施）；REQ-158（同批設計對齊）；REQ-081（usage 歸帳）；REQ-137（hook exit-2，stalled/failed 通知路徑可複用）；REQ-156（workflow agent cache TTL 桶 FR-160-11）；REQ-029/085（模型別名）；REQ-126（`/effort` 補全）；REQ-154（UI，見 OQ-A3）；REQ-011（settings：新增 disableWorkflows／workflowSizeGuideline 鍵）。
- 順序：REQ-035 → REQ-158 → REQ-160；REQ-160 不得早於 REQ-158 開工實作（可並行做設計與 runtime spike，實作排在後）。Leader 裁量微調，PM 不鎖日曆。
- M2 不動。

## (e) 派工前置

SA 修訂 REQ-160 本文（scheme 無涉；須改：OQ 結案寫入、OQ-B7 fail-fast 明文化、OQ-B5/B4 文件與儲存路徑、FR-160-13 移除 usage-pause 語意或標註 ommd 不適用、FR-160-01/02 保留、里程碑 M3＋排序註記）後方可派工；Lead 派工前回報 PM：(1) REQ-035／REQ-158 進度；(2) JS runtime 實測選型結論（QuickJS vs boa）；(3) REQ-110 是否涵蓋 effort 控制。未回報前不得派工。

## 其他

- 與 REQ-158 的界線（NFR-160-05）為驗收紅線：workflow 不得寫 teams/tasks 目錄、不得生成 teammate。
- 安全紅線：FR-160-07（腳本路徑須可讀）、NFR-160-01（腳本不碰 FS/shell、import() 失敗即拒）、FR-160-03（ultracode 僅人類親打）——實作與驗收不得放寬。
- 大 workflow 護欄（16 並行／4,096 項／1,000 次 agent()／Large workflow 警告）為 FR-160-11/15 硬需求，不得降級為純建議。
- SA Notes 提到的合併排序疑問：不合併——REQ-158（lead+teammate 常駐協作）與 REQ-160（一次性腳本編排）互補、皆 M3，分立 REQ、同批設計、分批實作。

## Backlog

新增 **SA-160** 列（Source=sa、M3、Medium、Pending、lead），備註引用本檔（見 backlog）。

## 後續動作

1. PM → SA：本裁決回覆；SA 依 (e) 修訂 REQ-160 本文後回報，方可進入派工。
2. PM → Lead：SA-160 立項（無 Gate 1；派工前置見 (e)）。
3. PM → SA：`/deep-research` bundled workflow 一期不納入；不需另立 REQ。
