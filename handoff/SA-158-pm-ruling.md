**Task ID:** SA-158-agent-teams（PM 裁決）
**From:** PM
**To:** SA（wD:p18）；副本 Lead（wD:pT）
**Date:** 2026-12-05
**依據:** handoff/SA-158-agent-teams.md；oh-my-moda/docs/requirements/sa/REQ-158-agent-teams.md；REQ-158 來源（agent-teams.md，2026-12-05 讀取）；SA-156/SA-157 裁決（handoff/SA-156-pm-ruling.md、handoff/SA-157-pm-ruling.md）；AGENTS.md §4.3（PM 對接產品線與優先序）

## 裁決結論

**條件式核准立項（M3，實驗性）。不駁回、不擱置，但設派工前置；紅線 OQ-1／OQ-2 於本裁決結案。**

本 REQ 與 SA-156／SA-157 不同軸線：agent teams 是 orchestration 層，**不依賴 moda 端點對 server tool／cache_control 的行為**，故不設 Gate 1（端點行為查證）。但是否納入產品線、以及 UI 承載面，屬產品級裁決，訂為紅線並於下結案。M3 實驗性、預設關閉、文件標示已知限制。

## (a) 立項與里程碑

核准入 backlog，**SA-158**，Source=sa、M3、Priority=Medium、Work Stream=lead、Status=Pending。
- 里程碑：M3（實驗性）。建議與 REQ-035／REQ-084 同批評估；M2 不動。
- 不駁回的理由：產品原則「ommd 對標 Claude Code」——agent teams 為 CC 現行實驗性功能，ommd 完全無此能力（REQ 現況節已實證），不納入將持續擴大落差；FR-158-01 預設關閉＋`-p` 不啟用＋文件標示已知限制，失敗模式有界；依賴鏈雖長，但各 FR 可隨依賴落地分批交付。
- 不無條件核准的理由：規模大（29 條 FR、依賴 6+ REQ）、OQ-1／OQ-2 未定前範圍不固定、實驗性語意須隨 CC 演進調整。

## (b) OQ-2（紅線）：納入產品線？旗標形式？

裁決：
1. **納入產品線，M3，實驗性。** 對標 CC 為產品原則的直接適用；預設關閉、僅互動模式可啟用、`-p`／Agent SDK 對等路徑不生成 teammate（FR-158-01 已內建，照抄）。
2. **不新增正式旗標 `--experimental-agent-teams`。** 啟用僅以 `CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1`（含 settings `env` 區塊），與 CC 完全一致；CC 未去實驗性前，ommd 不自創旗標。本裁決取代 REQ-158 FR-158-01 之外的一切旗標提案。
3. OQ-2 隨此結案。若未來 CC 正式化 agent teams，再另立 REQ 議正式化。

## (c) OQ-1（紅線）：UI 承載面

裁決：**一期僅 in-process（FR-158-08 為可驗收範圍）；split-pane（FR-158-09）列二期，另案裁決。**
- ommd 無 split-pane 能力（REQ-054 為 shell 層 tmux、REQ-154 為渲染層，皆非 teammate 窗格）；一期不得以此為由阻塞 in-process 落地。
- in-process agent panel 依 REQ-154 渲染層擴充承載（上下鍵選取、Enter 檢視、`x` 停止、Ctrl+T 任務清單、idle 摺疊列）。
- `teammateMode` 設定鍵可保留（對齊 CC 設定面），但 `tmux`／`iterm2` 值在未支援時：落 in-process 並顯示提示，不得靜默失敗、不得啟動半成品 tmux 路徑。
- 二期（split-pane／tmux／iTerm2／`claude-swarm` 殘留清理 FR-158-25 的 tmux 分支）依賴 REQ-154 完成度與 tmux 整合評估，由 Lead 於一期驗收後提請 PM 另裁；本裁決不預先核准。
- OQ-1 隨此結案。FR-158-09 於一期標記「不驗收」，驗收條件以 AC-158-08 的 in-process 部分為準。

## (d) OQ-3～OQ-10 逐項裁決

- **OQ-3（teammate 與 subagent 的 spawn 路徑）**：採同一 Agent 工具加 `name` 分支（FR-158-02 原文）；teammate 的 definition 套用規則以 FR-158-16 為準；與 REQ-035 現行工具集計算若有衝突，實作時以 FR-158-16 為準並回補 REQ-035 或於實作文件註記差異。派工時於交接單列明。不另闢 spawn 路徑。
- **OQ-4（REQ-153 dontAsk／auto 對映）**：teammate 權限依 FR-158-18～21 照 CC 語意實作（lead 模式繼承；dontAsk→Manual；in-process 吃 lead 即時 allow/deny；split-pane 不傳 `--allowedTools`、`--disallowedTools`／`--tools` 傳入）。ommd REQ-153／REQ-128 若現行未涵蓋對應模式，缺口歸 REQ-153 補齊，不在本 REQ 內重新發明權限模型；缺口未補齊前，對應 AC（AC-158-09）所涉子項不得宣稱驗收。
- **OQ-5（mailbox／tasks 儲存位置）**：沿用 CC 路徑語意 `~/.claude/teams/` 與 `~/.claude/tasks/`（FR-158-23/24），對標 CC 為預設。ommd 寫入的 team name 加 ommd 專屬前綴（如 `ommd-<session>`），避免與 CC 共用目錄時撞名、避免 CC 驗證規則誤剔 ommd 條目；目錄語意、刪除時機、tasks 保留邏輯照 CC。文件須說明與 CC 共用 `~/.claude/` 的交互；不建 `.claude/teams/` 專案級對應物（NFR-158-05）。細節實作時定案，不阻塞立項。
- **OQ-6（跨會話／跨機）**：關閉。one team per session、lead 固定、無跨機 team——皆無討論空間，文件標示即可；跨機定位為不支援、不規劃。
- **OQ-7（hook 語意整併）**：統一實作出口。`TeammateIdle`／`TaskCreated`／`TaskCompleted` 照 CC 事件名與語意（exit 2＝阻止＋stderr 回饋）；與 REQ-137（`onFailure: "block"`）共用同一「exit code → 阻斷＋回饋」執行路徑；事件名不合併。若 REQ-137 尚未落地，本 REQ 先抽出共用路徑，REQ-137 落地時複用。
- **OQ-8（Task 工具前置）**：派工前置查證項，非裁決項。Lead 派工前須確認 ommd 工具集是否含 TaskCreate／TaskGet／TaskList／TaskUpdate；若無，agent teams 的任務清單功能須先補 Task 工具（新 REQ 或納入本 REQ 實作範圍，由 Lead 依規模提請 PM 另裁）。FR-158-13 降級路徑（無 Task 工具→訊息協調）保留可用，不得因此擋死立項，但 AC-158-07 無 Task 工具時不成立。
- **OQ-9（/usage 呈現）**：v1 沿用 REQ-081 session totals 聚合（teammate 用量計入合計，符合 NFR-158-03「可合計」）；不分 teammate 明細。分項顯示若需要，歸 REQ-081 擴充，不在本 REQ。
- **OQ-10（fork／isolation 邊界）**：對映 CC 規則——Agent 呼叫帶 `isolation` 或為 fork 時不成為 teammate（FR-158-02 已定）；ommd 若 REQ-084／worktree 路徑帶 isolation 語意，同規則適用。實作時於文件明確寫出對映表；不另立語意。

OQ-3～OQ-10 至此結案或轉為派工前置／實作期裁量；不再保留開放項。

## (e) 依賴與派工前置

硬前置：**REQ-035（Agent 工具／subagent）落地**。其餘依賴與處置：
- REQ-084（agent view）：一期 in-process panel 可逕依 REQ-154＋REQ-084 現況實作；REQ-084 未落地不阻塞派工，但 FR-158-08 UI 部分須明確標示依賴。
- REQ-153（權限）／REQ-128：見 OQ-4；缺口不補齊則 AC-158-09 不得驗收。
- REQ-137（hook）：見 OQ-7；共用 exit-2 路徑。
- REQ-154（渲染）：一期必要；若 REQ-154 未開始，Lead 派工時一併評估先後序。
- REQ-036／062（背景任務）：FR-158-28 對應；ommd 若無背景 subagent 機制，本 FR 以「拒絕 `background: true` teammate spawn」最小實作。
- REQ-031／076／081（用量鏈路）、REQ-156（FR-158-29 TTL 桶）：已存在或進行中，FR-158-29 依 REQ-156 分桶語意對齊。
- REQ-140（跨會話 SendMessage）：語意共用，不改動其範圍。
- REQ-126：無關，列出免重工。

**派工前置（Lead 派工前須回報 PM）**：(1) REQ-035 落地狀態；(2) OQ-8 Task 工具現況；(3) REQ-154 進度與一期 in-process panel 的最小可行範圍。未回報前不得派工。

## 其他

- 本 REQ 與 SA-156／SA-157 無關：無 Gate 1、無端點查證；派工前置即上節三項。
- FR-158-01 的 `-p`／SDK 不啟用、預設關閉、啟動時一次性實驗性提示，三者皆為驗收項（AC-158-01/03），不得放寬。
- NFR-158-04（bypassPermissions 傳播須明示）與 NFR-158-05（無專案級 team 設定檔）為安全紅線，實作與驗收不得退讓。
- 每會話一 team、無巢狀、lead 固定、無 resume——四項 CC 限制原樣承接，不得「順便」放寬。

## Backlog

新增 **SA-158** 列（Source=sa、M3、Medium、Pending、lead），備註引用本檔與紅線結案內容（見 backlog）。

## 後續動作

1. PM → SA：本裁決回覆；REQ-158 本文不須修訂（OQ-1/2 紅線結案、OQ-3～10 結案或轉前置）；SA 依裁決更新 README 總表註記（M3 實驗、一期 in-process）。
2. PM → Lead：SA-158 立項（無 Gate 1；派工前置見 (e)）。
3. PM → Backlog：登錄 SA-158。
