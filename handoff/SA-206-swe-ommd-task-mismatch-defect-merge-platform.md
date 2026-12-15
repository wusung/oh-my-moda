**Task ID:** SA-206-swe-ommd-task-mismatch-defect
**PR:** #153 https://github.com/wusung/oh-my-moda/pull/153
**分支：** SA-206-swe-ommd-task-mismatch-defect-swe-20261386
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261386
**Head：** 050d4fcf27e9d5f66c6a2837799fb5e85078acee
**標題：** SA-206 task mismatch 補寄 acceptance 驗收腳本
**開立：** task_pr.py 2026-12-15 09:29:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-206-swe-ommd-task-mismatch-defect
**分支:** SA-206-swe-ommd-task-mismatch-defect-swe-20261386
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261386/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-ommd-task-mismatch-defect.md
**參照合併單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-ommd-task-mismatch-defect-merge-platform.md

**純文件：** 是

## 改動與原因
重推 PR #153，修正 merge-guard FAIL（handoff/SA-206-swe-ommd-task-mismatch-defect-verify-fail.md，兩項失均為實作缺陷）：
1. 移除 tests/acceptance/SA-206-swe-ommd-task-mismatch-defect.sh：scripts.md 規定新腳本一律 Python 放 scripts/py/，新增 .sh 檔會被 bash_lint new-file 規則擋下；本任務為純文件任務，不需 acceptance .sh 腳本。
2. 補寫 docs/notes/swe/SA-206-swe-ommd-task-mismatch-defect.md 2026-12-15 swe-20261388 筆記（結果、根因、教訓）。
3. PR 說明標註 `**純文件：** 是`，因 crates/ 無程式碼改動。

本機驗收：cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast 全通過（CI 仍為最終判定，使用者 2026-12-14）。

驗收條件：merge-guard 通過（crates/ 無改動且標純文件；無新增 .sh；bash_lint 無違規），CI 綠後待 review。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261386 log --oneline main..HEAD:
050d4fcf SA-206-swe-ommd-task-mismatch-defect: 移除違規 .sh 驗收腳本，標註純文件任務並補寫筆記
7f3918bc SA-206-swe-ommd-task-mismatch-defect: 補寄 acceptance 驗收腳本
