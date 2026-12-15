#!/usr/bin/env bash
# 驗收腳本 CC-ALLTOOLS（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-250-cc-all-tools.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

run_tools() { timeout 60 "$BIN" --tools "$1" </dev/null 2>&1; }

# 1 AC-250-R04：--tools "" ＝無內建工具，空值拒絕 exit 2
out=$(run_tools ""); rc=$?
if [ "$rc" = "2" ] && printf '%s' "$out" | grep -q "invalid value" && printf '%s' "$out" | grep -q "requires at least one tool name"; then
  ok 1 "--tools '' exit 2，stderr：invalid value '' for '--tools <TOOLS>': --tools requires at least one tool name"
else
  ng 1 "--tools '' 行為不符（rc=$rc）"; echo "$out" | head -20
fi

# 2 AC-250-R04：--tools "bogus" ＝stderr 列有效名稱、exit 2
out=$(run_tools "bogus"); rc=$?
if [ "$rc" = "2" ] && printf '%s' "$out" | grep -qiE '\b(Read|Write|Edit|Bash|Glob|Grep|WebFetch|TodoWrite|NotebookEdit)\b'; then
  ok 2 "--tools bogus exit 2，stderr 列有效工具名"
else
  ng 2 "--tools bogus exit 2 但 stderr 未列有效工具名（現狀：ommd: no prompt given and stdin is not a terminal...；不符合 AC-250-R04）"
  echo "$out" | head -20
fi

# 3-7：文件／REQ 層檢查（詳見 docs/acceptance/CC-ALLTOOLS.md），此處以 skip 保留，不以黑箱斷言
skip 3 "AC-250-R01 總表列齊 9 種 Claude Code 內建工具（讀 REQ-250 §2，詳驗收檔）"
skip 4 "AC-250-R02 每缺口皆有對應 FR 與 AC（讀 REQ-250 §5，詳驗收檔）"
skip 5 "AC-250-R03 工具非預設啟用；stream-json init tools 反映實際註冊清單（需模型，詳驗收檔）"
skip 6 "AC-250-R05 互動模式與 -p 行為一致；停用工具被呼叫回報明確錯誤（需模型，詳驗收檔）"
skip 7 "AC-250-R06 swe 日常必需六件套行為對齊（需模型與 REQ-202，詳驗收檔）"

exit $fail
