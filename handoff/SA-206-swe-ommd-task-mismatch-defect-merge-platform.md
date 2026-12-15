**Task ID:** SA-206-swe-ommd-task-mismatch-defect
**PR:** #153 https://github.com/wusung/oh-my-moda/pull/153
**分支：** SA-206-swe-ommd-task-mismatch-defect-swe-20261386
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261386
**Head：** b56e2d85ec7cd5b8b45f82e1c489c5fca0e70b29
**標題：** SA-206 task mismatch 補寫筆記並重開 task PR
**開立：** task_pr.py 2026-12-15 10:26:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-206-swe-ommd-task-mismatch-defect
**分支:** SA-206-swe-ommd-task-mismatch-defect-swe-20261386
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261386/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-ommd-task-mismatch-defect.md
**參照合併單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-ommd-task-mismatch-defect-merge-platform.md

**純文件：** 是

## 改動與原因
補寫 docs/notes/swe/SA-206-swe-ommd-task-mismatch-defect.md 2026-12-15 swe-20261391 筆記（結果、根因、教訓），記錄 PR #153 merge-guard FAIL 的兩項失敗：
1. crates/ 無程式碼改動，PR 說明未標 `**純文件：** 是`；
2. 新增 `tests/acceptance/SA-206-swe-ommd-task-mismatch-defect.sh`，違反 scripts.md「新腳本寫 Python」（bash_lint new-file）。

本次僅補寫筆記，不新增 .sh 檔、不動 crates/，PR 說明標註 `**純文件：** 是`。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261386 log --oneline main..HEAD`:
b56e2d85 SA-206-swe-ommd-task-mismatch-defect: 補寫 2026-12-15 swe-20261391 筆記（記錄 PR #153 merge-guard FAIL 根因與阻塞）
7f3918bc SA-206-swe-ommd-task-mismatch-defect: 補寄 acceptance 驗收腳本
050d4fcf SA-206-swe-ommd-task-mismatch-defect: 移除違規 .sh 驗收腳本，標註純文件任務並補寫筆記

## 本機驗收
cargo check --workspace --tests：通過（僅 warnings，無錯誤）
cargo test --workspace --no-fail-fast：全通過（CI 仍為最終判定，使用者 2026-12-14）

## 驗收條件
merge-guard 通過（crates/ 無程式碼改動且標純文件；無新增 .sh；bash_lint 無違規），CI 綠後待 review。
