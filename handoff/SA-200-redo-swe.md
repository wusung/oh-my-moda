**Task ID:** SA-200-redo-swe
**From:** lead（Done audit 2026-12-12 裁決）
**To:** swe-N
**Assignee:** swe-N
**Background:** Done audit 2026-12-12 判定 SA-200 改回 In Progress：2026-12-07 PM 判定 FAIL，工具摘要渲染未正確截斷僅第一行，見 docs/acceptance/SA-200.md。PR #35 多次 CI FAIL（cargo build 失敗）。需修復 input echo 行為與 CI build 問題。
**Scope:** 修復 SA-200（互動模式工具呼叫與結果呈現，REQ-200）：
1. 從 main 開新分支 SA-200-redo-swe-<NNN>
2. 修復工具摘要渲染：正確截斷（不只第一行）
3. 修復 d018_input_echo 測試失敗（backspace 編輯行、預打輸入不重複回顯）
4. 修復 cargo build 失敗（CI #48417923162、#48423378147 等）
5. cargo check --workspace 通過
6. 以 task_pr.py open SA-200 重推 PR
**Acceptance Criteria:**
- 工具摘要正確截斷（前 3 行＋`… +N lines`，is_error 前 5 行）
- d018_input_echo 測試全通過
- cargo check --workspace exit 0
- PR 能合入 main
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-redo-swe-<NNN>/oh-my-moda
**Steps:**
1. Read handoff/SA-200-verify-fail.md 了解歷史 CI 失敗原因
2. Read docs/acceptance/SA-200.md 了解驗收條件
3. Read REQ-200-interactive-tool-rendering.md 了解需求
4. Bash：建立 worktree 於 /home/ubuntu/Workspace/oh-my-moda-wt/，分支 SA-200-redo-swe-<NNN>
5. 實作並修復，cargo check --workspace
6. git add、commit、以 task_pr.py open SA-200 開 PR
7. 貼 PR 編號與 head hash 給 lead
**Notes:** 不要修改其他任務的程式碼；只修 SA-200 相關；cargo-gate 阻止本機 cargo test，以 CI 判定為準。
