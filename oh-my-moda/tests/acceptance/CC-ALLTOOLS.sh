#!/usr/bin/env bash
# 驗收腳本 CC-ALLTOOLS（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-250-cc-all-tools.md；SA 交付 REQ-250，PR #105 已合入 main）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# AC-250-R04（--tools ""）：需至少一個工具名，空值拒絕，exit 2
out=$(timeout 60 "$BIN" --tools "" </dev/null 2>&1); rc=$?
if [ "$rc" -eq 2 ] && printf '%s\n' "$out" | grep -qi -- 'requires at least one tool name'; then
  ok 4 '--tools "" 拒絕空值（exit 2，錯誤訊息要求至少一個工具名）'
else
  ng 4 '--tools "" 未正確拒絕空值（rc='$rc'）'
  printf '%s\n' "$out" | head -10
fi

# AC-250-R04（--tools "bogus"）：應列有效名稱、exit 2。實際：exit 2 但不列有效名稱（REQ-016 --tools 旗標尚未實作，見 REQ-250 §3.1）
out=$(timeout 60 "$BIN" --tools "bogus" </dev/null 2>&1); rc=$?
if [ "$rc" -eq 2 ] && printf '%s\n' "$out" | grep -qi -- 'bogus\|invalid\|unknown\|valid.*name'; then
  ok 4b '--tools bogus 回報無效工具名（exit 2）'
else
  ng 4b '--tools bogus exit 2 但未列有效工具名（rc='$rc'；REQ-016 --tools 旗標尚未實作）'
  printf '%s\n' "$out" | head -10
fi

# 文件/規格條件（原始碼證據，非 ommd 黑箱行為；見 REQ-250）
skip 1 "AC-250-R01 總表列齊 9 種 Claude Code 內建工具：見 REQ-250 §2 總表"
skip 2 "AC-250-R02 每缺口皆有 FR/AC：見 REQ-250 §5 各缺口 FR/AC"
skip 3 "AC-250-R03 工具非預設啟用：見 REQ-250 §4 REQ-204 裁決"
skip 5 "AC-250-R05 互動/-p 行為一致；停用工具回報明確錯誤：見 REQ-250 §6 R05（依賴 REQ-016 --tools 實作）"
skip 6 "AC-250-R06 六件套行為對齊：見 REQ-250 §5 FR-250-01～06"

exit $fail
