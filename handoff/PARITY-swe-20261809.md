# Task ID: PARITY（swe 實例 swe-20261809，分支 PARITY-swe-20261809，從最新 main 分出）
**From:** 推進器（巡檢 2026-12-19，swe=2/4 有空位）
**To:** swe（實例 swe-20261809）
**Background：** backlog Pending 最高優先且需寫 code 的項目。PARITY 對標 Claude Code：功能盤點與差距補齊，REQ-202-agent-loop-parity.md。依 skill reference/handoff.md §4.1 派工。
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/PARITY-swe-20261809/oh-my-moda（分支 PARITY-swe-20261809，從 main 分出）
**Tab：** wD:t1YX，root pane wD:p10N，需以 `herdr pane run wD:p10N moda` 啟動。
**需求：** 對標 Claude Code 2.1.337 現有功能與 ommd 實作對照，產出 PARITY-claude-code.md 與 P0/P1/P2 分級；Scope 1（預設互動）併入 BOOT-1；產品原則：不一致以 Claude Code 為準；實測須用已部署執行檔並附真實輸出。
**Acceptance Criteria：** `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 在 worktree 的 oh-my-moda 皆通過；commit 訊息含 Task ID；以 `task_pr.py open PARITY` 開 task PR；不合併、不移除 worktree（推進器開 review tab）。
**Steps（依 skill reference/handoff.md §4.1 A.2）：**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/PARITY-swe-20261809/oh-my-moda/docs/notes/swe/PARITY.md（有就讀：之前被退回時 swe 自己寫的筆記，不要重犯；不存在則視為首次派工，無筆記）。
2. 在 worktree oh-my-moda 實作 PARITY 差距分析與差異補齊（一個功能一個檔＋對應清單一行一筆，依字母序插入，禁止檔尾附加；main.rs/lib.rs ≤200 行、其他 .rs ≤800 行、單一函式 ≤100 行、inline tests ≤30 行，以 scripts/py/module_lint.py 驗證）。
3. 在 /home/ubuntu/Workspace/oh-my-moda-wt/PARITY-swe-20261809/oh-my-moda 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`，貼最後的 test result 行；有失敗先修到通過。
4. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/PARITY-swe-20261809 commit -m "PARITY: <修正說明>"`（訊息必含 Task ID；若有 docs/notes/swe/PARITY.md 筆記，與修正同一個 commit）。
5. 重推：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open PARITY --title "PARITY 對標 Claude Code 功能盤點與差距補齊 (REQ-202)" --body-file -`（stdin 餵 PR 說明；Task ID、分支 PARITY-swe-20261809、worktree、本次修正與原因、`git -C ... log --oneline main..HEAD`、驗收條件）。看最後一行 TASKPR OPEN。
6. TASKPR OPEN 後本輪結束：不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會關本 tab。
**Notes：** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；不送 coordinator。所有檔案改動用 Claude Code Edit／Write（新檔 Write、改既有檔先 Read 再 Edit，old_string 從 Read 輸出逐字複製；交接單在主 tree /home/ubuntu/Workspace/oh-my-moda/handoff/，程式碼一律用自己 worktree 的絕對路徑）。

## Reply
**Done：** PR #376（分支 PARITY-swe-20261809，head 16547b9）2026-12-19 14:26 合入 main（37e059d）；review 退回後的修正由 swe-20261812 依 PARITY-swe-verify-fail.md 完成。（coordinator 依合併事實補記）
