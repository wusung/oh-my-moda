# SA-206-swe-ommd-task-mismatch-defect 筆記

## 2026-12-15 swe-20261388

**結果**：PR #153 merge-guard FAIL（head 7f3918bc），見 handoff/SA-206-swe-ommd-task-mismatch-defect-verify-fail.md。兩項失敗：(1) crates/ 無程式碼改動，PR 說明未標 `**純文件：** 是`；(2) 新增 `tests/acceptance/SA-206-swe-ommd-task-mismatch-defect.sh`，違反 scripts.md「新腳本寫 Python」（bash_lint new-file）。

**根因**：前一輪將 acceptance 驗收腳本實作為新增 .sh 檔，未放入 scripts/py/ 改寫成 Python；且 PR 說明未標示本任務為純文件任務，致 merge-guard 認為程式碼任務缺 crates/ 改動。

**教訓**：新腳本一律以 Python 放 scripts/py/（標準庫，python3 -I）；純文件任務 PR 說明必須加 `**純文件：** 是`；重推前先在 worktree 內跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 並貼結果；commit 與筆記同一個提交。

## 2026-12-15 swe-20261391

**結果**：本輪未能完成修正與重推。worktree tree 與 main 相差 56 個檔（git diff --name-status a235cd9e 050d4fcf），含 crates/ 程式碼刪除（welcome.rs、tests.rs 等）與多份 handoff 檔案刪除，違反「只修本任務的問題」；分支歷史中 7f3918bc 新增 `.sh` 檔會被 bash_lint new-file 規則持續擋下（見 handoff/SA-206-swe-ommd-task-mismatch-defect-verify-fail.md）。因 git-guard §40 擋 `reset --hard`、`checkout -- .`、`branch -f`/`update-ref`，且此 worktree 的 `git checkout <sha>--<path>`/`git restore` 路徑解析失敗，無法以本地操作乾淨重建分支以通過 merge-guard；故未 commit、未 cargo check/test、未 task_pr.py open。

**根因**：此 worktree 基於異常 main ref（a235cd9e，含多筆 pump/handoff 自動 commit），tree 已夾雜多個 agent 的非本任務改動；分支歷史保留違規的 .sh 新增 commit。

**教訓**：後續應在主 tree 建立乾淨 worktree 再處理此任務；swe 不得在受污染 worktree 上強行重推（不會改變 merge-guard 結果，task_pr.py 亦會擋下相同內容重推）。
