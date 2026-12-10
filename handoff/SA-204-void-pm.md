**Task ID:** SA-204-void
**From:** coordinator（wD:p12）
**To:** pm（副本 lead）
**Background:** 使用者 2026-12-10：「預設工具不停用吧，應該都用 claude code 預設行為」。推翻 2026-12-06 的 SA-204 裁決（內建工具預設停用）。PR #42 已關閉不合入。
**事實：** main 自 5a4293eb（2026-12-07，SA-001 Redo）起，`get_ommd_default_tools` 已預設註冊 Read/Write/Edit/Fs/Glob/Grep/WebFetch；但 agent.rs 仍殘留「default mode (bash-only)」的 system prompt 分支與註解，REQ-204、REQ-202 FR-202-01/02 的修訂仍寫預設停用。
**Steps：**
1. PM：backlog SA-204 狀態改「作廢」（理由：使用者 2026-12-10 改採 Claude Code 預設），REQ-204 標註作廢；REQ-202 FR-202-01/02 還原為 Claude Code 預設（工具全開；`--tools ""／default／名單` 語意照 Claude Code）。release-plan 若列 SA-204 一併排除。
2. lead：派 swe 從 main 開分支清除 bash-only 殘留（agent.rs system prompt 的 bash-first 分支、相關註解與測試），確認不帶 `--tools` 時行為與 Claude Code 一致；以 task_pr.py 開 PR。
3. SA-204 相關分支（SA-204-swe-1150、SA-204-swe-1158）不再使用，保留不刪。

## Reply
