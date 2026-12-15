# SA-206-swe-ommd-task-mismatch-defect 筆記

## 2026-12-15 swe-20261388

**結果**：PR #153 merge-guard FAIL（head 7f3918bc），見 handoff/SA-206-swe-ommd-task-mismatch-defect-verify-fail.md。兩項失敗：(1) crates/ 無程式碼改動，PR 說明未標 `**純文件：** 是`；(2) 新增 `tests/acceptance/SA-206-swe-ommd-task-mismatch-defect.sh`，違反 scripts.md「新腳本寫 Python」（bash_lint new-file）。

**根因**：前一輪將 acceptance 驗收腳本實作為新增 .sh 檔，未放入 scripts/py/ 改寫成 Python；且 PR 說明未標示本任務為純文件任務，致 merge-guard 認為程式碼任務缺 crates/ 改動。

**教訓**：新腳本一律以 Python 放 scripts/py/（標準庫，python3 -I）；純文件任務 PR 說明必須加 `**純文件：** 是`；重推前先在 worktree 內跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 並貼結果；commit 與筆記同一個提交。
