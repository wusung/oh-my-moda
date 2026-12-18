**Task ID:** MAIN-CI-fail-7f61bcab4065-verify-fail
**From:** triage
**To:** swe（依推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe）
**Assignee:** 待 swe-fix-start.sh 指派
**Background:** main push run 50372261702（commit 7f61bcab4065）**CI FAIL**，build-test failure 於 `instance::test_logs_instance_fake_herdr`（`oh-my-moda/crates/oh-my-moda-cli/tests/instance.rs`）。該測試由 D-004 引入，D-004 fix commit `629c66510` 已是 main 祖先。CI 上該測試失敗，疑似 fake herdr `agent read` 處理或 `logs_instance` 實作在並行/CI 環境下仍有競態或路徑解析問題。
**Scope:** 僅修正 `oh-my-moda/crates/oh-my-moda-cli/src/instance.rs`（`logs_instance`）與/或 `oh-my-moda/crates/oh-my-moda-cli/tests/instance.rs`（fake herdr 腳本與測試），使 `test_logs_instance_fake_herdr` 在 CI 上穩定通過；不改 `.github/`、`scripts/`；不合併 main（由 PR 合併）。
**Acceptance Criteria:** `cargo test -p oh-my-moda-cli --test instance --no-fail-fast` 通過（含 `test_logs_instance_fake_herdr`）；`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 全通過；已 commit，可由 `task_pr.py open` 開 task PR。
**Artifact Location:** main 分支（從 origin/main 開 worktree），swe worktree 由 swe-fix-start.sh 建立
**Steps:**
1. 從 origin/main 開 worktree（swe-fix-start.sh 會處理），cwd 設為 worktree 的 oh-my-moda/。
2. Read `oh-my-moda/crates/oh-my-moda-cli/src/instance.rs`（`logs_instance` 函數）與 `oh-my-moda/crates/oh-my-moda-cli/tests/instance.rs`（fake herdr 腳本與 `test_logs_instance_fake_herdr` 測試）。
3. 找出 `test_logs_instance_fake_herdr` 在 CI 上失敗的根因（疑似 `env::set_var("PATH")` 並行競態、`agent read` 輸出解析、或 pane_id 驗證問題）。
4. 修正程式碼，使測試在 fake herdr 下穩定回傳 2 行且 error 為 none。
5. 在 worktree 的 oh-my-moda/ 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`，確認全通過，貼真實輸出。
6. `git -C <worktree> commit -m "MAIN-CI-fail-7f61bcab4065: 修正 instance::test_logs_instance_fake_herdr CI 失敗" -- <檔案…>`。
7. 在 worktree 內執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-7f61bcab4065 --title "修正 instance::test_logs_instance_fake_herdr CI 失敗" --body-file -` 開 task PR（推分支、寫 PR 紀錄）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；不 prompt 自己；不送 coordinator；修正後由推進器/pr-merge.sh 合入 main，再由 release.sh 出版。
