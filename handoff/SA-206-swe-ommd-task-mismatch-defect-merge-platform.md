**Task ID:** SA-206-swe-ommd-task-mismatch-defect
**PR:** #153 https://github.com/wusung/oh-my-moda/pull/153
**分支：** SA-206-swe-ommd-task-mismatch-defect-swe-20261386
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261386
**Head：** 7f3918bcfe74a94770f4554271e369f66b5daf2a
**標題：** SA-206 task mismatch 補寄 acceptance 驗收腳本
**開立：** task_pr.py 2026-12-15（推分支、開 task PR、寫 PR 紀錄；不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-206-swe-ommd-task-mismatch-defect
**分支:** SA-206-swe-ommd-task-mismatch-defect-swe-20261386
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261386/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-ommd-task-mismatch-defect.md
**參照合併單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-ommd-task-mismatch-defect-merge-platform.md

## 改動與原因
補寄缺失的 acceptance 驗收腳本 `tests/acceptance/SA-206-swe-ommd-task-mismatch-defect.sh`，供 qa 實測 SA-206-swe-ommd-task-mismatch-defect 缺陷（ommd agent session/task 不匹配）。

## 本機驗收
- 腳本語法：`bash -n` 通過
- ommd --version 可執行
（CI 仍為最終判定）
