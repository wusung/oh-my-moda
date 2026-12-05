# 功能描述
`/tasks` 是 session 範圍的任務總覽：列出本 session 內所有「持續進行中、可停止」的項目，包含已排程任務、`/loop` wakeups、目前的 goal 與本對話 fork 出去的子任務；使用者可在列表中以 `x` 停止其中一項（停止前需確認）。

# Claude Code 行為（含來源）
- Claude Code 2.1.329（2026-11-19）changelog：Added this session's scheduled tasks, `/loop` wakeups, the goal and this conversation's forks to `/tasks`; `x` stops one after asking。
- 來源：`https://code.claude.com/docs/en/changelog`（2026-12-05 取得）。該版本同步變更 `/code-review` 預設行為等（與本需求無關，見 REQ-110）。
- 既有 `/tasks` 語義：background session 的 artifact 回覆監看也顯示於 `/tasks`，並可停止（見 REQ-093）；`/status`、`/usage`、`/btw` 與 `/tasks` 同列為可在 Claude 回應進行中立即執行的指令（見 REQ-097）。本需求補齊 2.1.329 起新增的「session 內部項目」列舉面。

# 使用者故事
作為同時跑了 `/loop`、設定了 goal、又 fork 了子對話的使用者，我希望在單一 `/tasks` 列表看到這些 session 內待辦，並能逐項停止，而不必記住每個功能各自的停止方式或開平行視窗。

# 功能需求 (FR)
- FR-112-01：`/tasks` 必須列出本 session 的 scheduled tasks（含一次性與週期性 CronCreate 任務、`/loop` 建立的任務）。
- FR-112-02：`/tasks` 必須列出本 session 的 `/loop` wakeups（self-paced 迴圈等待中的下一次喚醒），與一般 scheduled tasks 可區分顯示。
- FR-112-03：`/tasks` 必須列出本 session 的 active goal（若已設定），並顯示其條件摘要與已執行時長／回合數（資料來源同 `/goal`，見 REQ-091）。
- FR-112-04：`/tasks` 必須列出本對話 fork 出去的子會話／背景 fork（見 REQ-038、REQ-061），顯示 fork 識別與狀態。
- FR-112-05：每一筆列出項目必須提供 `x` 操作鍵：按下後顯示確認提示，確認後停止該項目（取消 wakeup／刪除排程／清除 goal／停止 fork）；取消確認則不停止。
- FR-112-06：停止操作必須走各項目原生的停止語義（如 goal 的「清除」、CronDelete 語義、self-paced 迴圈的取消 wakeup），不得以強制殺行程取代語義化停止（除非該項目本來就以行程形式存在且無其他停止途徑，此時必須先確認）。
- FR-112-07：`/tasks` 在 Claude 回應進行中必須可執行（不排入回合結束後），列出內容為當下快照。
- FR-112-08：項目停止後，`/tasks` 重新整理不得再顯示已停止項目；跨 session 的項目不得混入（session 範圍隔離）。
- FR-112-09：若某一項目類型無法取得狀態（如 goal 評估器暫時無回應），該列必須顯示「狀態未知」而非隱藏或報錯崩潰。

# 非功能需求
- NFR-112-01：開啟 `/tasks` 不得中斷進行中的回合；列表渲染 ≤ 200 ms（50 筆以內）。
- NFR-112-02：`x` 停止需二次確認（Enter 確認／Esc 取消），不得單鍵誤觸即停止。
- NFR-112-03：所有停止動作必須寫入 debug log（項目類型、id、結果），以利事後稽核。
- NFR-112-04：列表資料不得包含其他 session 或其他專案的項目（隱私／隔離）。

# 驗收條件（可測試）
- AC-112-01：以 `/loop 5m check the deploy` 建立固定間隔迴圈後執行 `/tasks`，清單含該 scheduled task，顯示其排程與下次觸發時間。
- AC-112-02：以無 interval 的 `/loop` 建立 self-paced 迴圈並處於等待狀態時，`/tasks` 列出該 wakeup；按 `x` 並確認後，該 wakeup 不再觸發，且 `CronList`／排程工具不再回報該項目。
- AC-112-03：設定 `/goal <條件>` 後執行 `/tasks`，清單含該 goal 及其條件摘要；按 `x` 確認後，goal 被清除（等同 `/goal clear`）。
- AC-112-04：從本對話 fork 出子會話後，`/tasks` 列出該 fork；停止後該 fork 不再接受互動（等同其原生停止語義）。
- AC-112-05：對任一項按 `x` 後按 Esc 取消，項目維持原狀不被停止。
- AC-112-06：另一 session 建立的排程任務不得出現在本 session 的 `/tasks`。
- AC-112-07：Claude 回應進行中輸入 `/tasks`，立即開啟列表且回合未被打斷。

# 相依
- REQ-088-loop-scheduled-tasks（scheduled tasks 與 wakeup 來源）
- REQ-091-goal（goal 狀態與停止語義）
- REQ-038-fork-session、REQ-061-fork-session（fork 子會話）
- REQ-093-artifacts（`/tasks` 既有 artifact 監看項目，行為須一致共存）
- REQ-097-status-command（同列「回應中立即執行」的指令語義）

# 建議里程碑
M2 — 與 `/loop`、`/goal`、fork 同批；屬 TUI 彙整層，不依賴新後端能力。

# 開放問題
- 2.1.329 changelog 未列出 `/tasks` 完整欄位與排序規則；本 REQ 以「可辨識類型＋狀態＋可停止」為最低要求，詳細欄位需實測官方 CLI 或待官方文件補充。
- fork 項目停止後是否保留其會話紀錄供 `--resume` 選取，changelog 未述明；本 REQ 以「停止互動、保留紀錄」為預設，待確認。
- scheduled tasks 與 wakeup 在清單中是否分組顯示（兩類 vs 統一清單）未述明。
