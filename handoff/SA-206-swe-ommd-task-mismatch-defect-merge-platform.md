**Task ID:** SA-206-swe-ommd-task-mismatch-defect
**PR:** #153 https://github.com/wusung/oh-my-moda/pull/153
**分支：** SA-206-swe-ommd-task-mismatch-defect-swe-20261386
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261386
**Head：** b56e2d85ec7cd5b8b45f82e1c489c5fca0e70b29
**標題：** SA-206-swe-ommd-task-mismatch-defect: 補寄 swe-ommd task-mismatch 筆記與驗收
**開立：** task_pr.py 2026-12-15 10:51:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-206-swe-ommd-task-mismatch-defect
分支：SA-206-swe-ommd-task-mismatch-defect-swe-20261386
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261386/oh-my-moda
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-ommd-task-mismatch-defect.md（原要求的 swe-20261398.md 不存在，以現有交接單為準；交接單 Resolution §4 已記錄調查結果）

git log --oneline main..HEAD：
b56e2d85 SA-206-swe-ommd-task-mismatch-defect: 補寫 2026-12-15 swe-20261391 筆記（記錄 PR #153 merge-guard FAIL 根因與阻塞）
050d4fcf SA-206-swe-ommd-task-mismatch-defect: 移除違規 .sh 驗收腳本，標註純文件任務並補寫筆記
7f3918bc SA-206-swe-ommd-task-mismatch-defect: 補寄 acceptance 驗收腳本

改了哪些檔與原因：
- docs/notes/swe/SA-206-swe-ommd-task-mismatch-defect.md：補寫 swe-20261391 與 swe-20261388 筆記（結果、根因、教訓；記錄 PR #153 merge-guard FAIL 根因與阻塞）。
- tests/acceptance/SA-206-swe-ommd-task-mismatch-defect.sh：先加入後刪除（新驗收腳本須寫 Python 放 scripts/py/，避免 bash_lint new-file .sh 違規導致 merge-guard FAIL），淨為 0。

驗收條件：
- Defect logged in backlog with Source=defect（交接單 Resolution §4 已記錄調查結果，task mismatch 證據已清除，等待 Lead/PM 確認 SA-206 正確任務範圍）。
- PM assigns swe-N to investigate and resolve the task mismatch（流程性條件，由 PM 裁決）。

純文件：是
