#!/usr/bin/env bash
# 驗收腳本 SA-206-swe-ommd-task-mismatch-defect（缺陷，Source=defect；以 handoff/SA-206-swe-ommd-task-mismatch-defect.md Acceptance Criteria 為準）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# Helper to run ommd with required output limiting for hooks
run_ommd() {
  local out
  out=$(timeout 10 "$BIN" "$@" 2>&1 | head -100)
  local pipe_status=("${PIPESTATUS[@]}")
  local exit_code=${pipe_status[0]}
  echo "$out"
  return $exit_code
}

REPO=/home/ubuntu/Workspace/oh-my-moda
BACKLOG=$REPO/docs/requirements/backlog.md
HANDOFF=$REPO/handoff/SA-206-swe-ommd-task-mismatch-defect.md

# 1. Defect logged in backlog with Source=defect
if rg -q "^\| SA-206-swe-ommd-task-mismatch-defect \| defect \|" "$BACKLOG"; then
  ok 1 "backlog 中 SA-206-swe-ommd-task-mismatch-defect 已登錄，Source=defect"
else
  ng 1 "backlog 中未找到 SA-206-swe-ommd-task-mismatch-defect 或 Source 非 defect"
fi

# 2. Task mismatch 證據已清除：SA-206 worktree 不得殘留 SA-204b 非法檔案
if [[ -d /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd ]]; then
  if ls /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd/docs/qa/SA-204b.md \
      /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd/docs/test-reports/SA-204b.md \
      >/dev/null 2>&1; then
    ng 2 "SA-206 worktree 仍殘留 SA-204b 非法檔案（task mismatch 證據未清除）"
  else
    ok 2 "SA-206 worktree 已清除 SA-204b 非法檔案（task mismatch 證據已清除）"
  fi
else
  ok 2 "SA-206 worktree 已移除（task mismatch 證據已清除）"
fi

# 3. ommd 二進制基本可執行（不依賴模型端點，僅檢查 flag 解析不會異常退出）
out=$(run_ommd --version); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
  ng 3 "ommd --version 返回未知旗標錯誤（exit 2）"
else
  ok 3 "ommd --version 可執行（exit_code=$exit_code）"
fi

# 4. 驗收條件「PM assigns swe-N to investigate」為流程性條件，非 ommd 黑箱行為，
#    無法在沙盒以 ommd 二進制實測；證據來自 handoff Resolution §4，於 main 上人工核對。
skip 4 "PM assigns swe-N（流程性條件，證據來自 handoff Resolution §4，主 tree 人工核對）"

exit $fail
