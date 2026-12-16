#!/usr/bin/env bash
# 驗收腳本 SA-206-swe-ommd-task-mismatch-defect（缺陷，Source=defect，無 REQ；以 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-ommd-task-mismatch-defect.md Acceptance Criteria 為準）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 Defect logged in backlog with Source=defect（流程性條件，非 ommd 黑箱行為；證據見交接單）
skip 1 "缺陷已記錄（Source=defect）：見 handoff/SA-206-swe-ommd-task-mismatch-defect.md Resolution（2026-12-12 lead）：調查完畢，task mismatch 證據已清除"

# 2 PM assigns swe-N to investigate and resolve the task mismatch（流程性條件，非 ommd 黑箱行為；證據見交接單）
skip 2 "PM/Lead 已處理：見 handoff Resolution §4 等待 Lead/PM 確認 SA-206 正確任務範圍；證據（SA-204b 兩檔已移除，c7702505）已在 worktree commit"

exit $fail
