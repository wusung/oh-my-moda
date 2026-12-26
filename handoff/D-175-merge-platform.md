**Task ID:** D-175
**PR:** #879 https://github.com/wusung/oh-my-moda/pull/879
**分支：** D-175-swe-20262501
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-175-swe-20262501
**Head：** fdf8684066c2c2a5ed0292af8f3ae33970c8b50b
**標題：** 閘門 any-true-wins 擴展至所有非 managed 層並補齊驗收測試
**開立：** task_pr.py 2026-12-27 04:38:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-175
分支: D-175-swe-20262501
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-175-swe-20262501
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-175-swe-20262501.md

git log --oneline main..HEAD:
fdf868406 D-175: 閘門 any-true-wins 擴展至所有非 managed 層並補齊驗收測試
500ca6920 fix: 閘門 any-true-wins 評估擴展至所有非 managed 層（D-175）

改了哪些檔與原因:
- oh-my-moda/crates/oh-my-moda-config/tests/permission_gate.rs：新增 12 個 D-175 驗收測試（兩個閘門、各層兩兩組合、source 鎖定、--settings、全部 false/未設行為不變、閘門降級警告）。
- docs/notes/swe/D-175.md：新增任務筆記（做法、測試結果）。

驗收條件:
- 閘門 any-true-wins 擴展至所有非 managed 層（project/local/user/custom），managed 不受影響；任一層設 disable 即生效，其他層的 false 不得解除；source 指向實際啟用閘門的最高優先序檔案。
- 全部未設或全為 false 時行為不變，無閘門警告。
- cargo test -p oh-my-moda-config --test permission_gate：23 passed。
- python3 -I scripts/py/module_lint.py：MODULE-LINT OK 1099，baseline 未調高。

**已合入：** PR #879 5d7ffb685f95d6880e0151509a5c06c4fbfc0b73（pr_merge.py）
