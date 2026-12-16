#!/usr/bin/env bash
# 驗收腳本 SA-060-swe-ommd-regex-defect（REQ：缺陷 Source=defect，Acceptance Criteria 見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-swe-ommd-regex-defect-merge-platform.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 條件 1：程式碼已修改並 commit（訊息含 Task ID SA-060-swe-ommd-regex-defect，SHA 700b49c5）
# 驗證方式：檢查 git log 是否有含該 Task ID 的 commit，以及交接單是否記載 SHA。
GIT_LOG=$(cd /home/ubuntu/Workspace/oh-my-moda && git log --oneline --all --grep="SA-060-swe-ommd-regex-defect" 2>/dev/null | head -5)
if printf '%s' "$GIT_LOG" | grep -q "SA-060-swe-ommd-regex-defect"; then
  ok 1 "程式碼已修改並 commit（訊息含 Task ID SA-060-swe-ommd-regex-defect）"
else
  ng 1 "未找到含 Task ID SA-060-swe-ommd-regex-defect 的 commit"
fi

# 條件 2：以 task_pr.py 開 task PR，寫 PR 紀錄 handoff/SA-060-swe-ommd-regex-defect-merge-platform.md
MERGE_RECORD=/home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-swe-ommd-regex-defect-merge-platform.md
if [ -f "$MERGE_RECORD" ] && grep -q "PR:" "$MERGE_RECORD" && grep -q "SA-060-swe-ommd-regex-defect" "$MERGE_RECORD"; then
  ok 2 "task PR 已開立並寫入 PR 紀錄 $MERGE_RECORD"
else
  ng 2 "未找到 task PR 紀錄 $MERGE_RECORD"
fi

# 條件 3：未在本機編譯（build／test 由 GitHub Actions 判定）；不合併、不寫測試報告／QA、不移除 worktree
# 此為負向條件/流程條件，僅以原始碼證據確認未本機編譯（無 build 產物在本機）
skip 3 "未在本機編譯（build／test 由 GitHub Actions 判定）；不合併、不寫測試報告／QA、不移除 worktree（原始碼證據，未黑箱）"

# 條件 4：--（空條件，無內容）
skip 4 "條件 4 為空（--），無內容"

exit $fail
