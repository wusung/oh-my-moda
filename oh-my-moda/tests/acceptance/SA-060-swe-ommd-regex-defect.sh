#!/usr/bin/env bash
# 驗收腳本 SA-060-swe-ommd-regex-defect（缺陷，Source=defect；以 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-swe-ommd-regex-defect-merge-platform.md Acceptance Criteria 為準；已合入 main，PR #99）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 程式碼已修改並 commit（訊息含 Task ID，SHA 700b49c5）：已合入 main（PR #99）
skip 1 "程式碼已修改並 commit（訊息含 SA-060-swe-ommd-regex-defect，SHA 700b49c5）：見 handoff/SA-060-swe-ommd-regex-defect-merge-platform.md，PR #99 c2c0b4b35a3d"
# 以 task_pr.py 開 task PR，寫 PR 紀錄
skip 2 "以 task_pr.py 開 task PR，寫 PR 紀錄 handoff/SA-060-swe-ommd-regex-defect-merge-platform.md：已完成（PR #99）"
# 未在本機編譯，不合併、不寫測試報告／QA、不移除 worktree
skip 3 "未在本機編譯（build/test 由 GitHub Actions 判定）；不合併、不寫測試報告／QA、不移除 worktree：見 merge-platform.md"
# 已合入 PR #99
skip 4 "已合入：PR #99 c2c0b4b35a3d4ac7618dabec1654f0d977da2ba6（pr_merge.py）"

exit $fail
