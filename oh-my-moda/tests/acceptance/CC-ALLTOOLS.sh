#!/usr/bin/env bash
# 驗收腳本 CC-ALLTOOLS（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-250-cc-all-tools.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 /home/ubuntu/.cargo/bin/ommd>
set -u; SB=${1:?沙盒}; BIN=${2:?執行檔}; cd "$SB" || exit 2; fail=0
REQ=/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-250-cc-all-tools.md

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }

# 以輸出上限執行 ommd，並回傳 ommd 真實 exit code（不經命令替換吃掉 PIPESTATUS）。
run_ommd() {
  local tmp; tmp=$(mktemp)
  timeout 30 "$BIN" "$@" > "$tmp" 2>&1
  local ec=$?
  head -200 "$tmp"
  rm -f "$tmp"
  return $ec
}

echo "=== CC-ALLTOOLS qa 驗收（REQ-250，AC-250-R04 為行為要點）==="

# AC-250-R04 #1：--tools "" ＝無內建工具，空值拒絕 exit 2，訊息含 requires at least one tool name
out=$(run_ommd --tools ""); ec=$?
if [[ $ec -eq 2 && "$out" == *"requires at least one tool name"* ]]; then
  ok R04-1 "--tools '' exit 2，訊息含 requires at least one tool name"
else
  ng R04-1 "--tools '' 期望 exit 2 + requires at least one tool name，實際 exit=$ec"
fi

# AC-250-R04 #2：--tools "bogus" ＝stderr 列有效名稱、exit 2
out=$(run_ommd --tools "bogus"); ec=$?
if [[ $ec -eq 2 && "$out" == *Read* && "$out" == *Write* && "$out" == *Edit* ]]; then
  ok R04-2 '--tools "bogus" exit 2 且 stderr 列有效工具名'
else
  ng R04-2 '--tools "bogus" 期望 exit 2 且列有效工具名，實際 exit='$ec
fi

# AC-250-R01：總表列齊 9 種 Claude Code 內建工具
if rg -q 'Read.*Write.*Edit.*Bash.*Glob.*Grep.*WebFetch.*TodoWrite.*NotebookEdit' "$REQ" 2>/dev/null; then
  ok R01 "REQ-250 §2 總表列齊 9 種內建工具"
else
  ng R01 "REQ-250 §2 未列齊 9 種內建工具"
fi

# AC-250-R03：工具非預設啟用（預設僅 bash + 非重疊內建，不含 Read/Write/Edit/Glob/Grep/WebFetch）
if rg -q '非預設啟用|預設停用|--tools default' "$REQ" 2>/dev/null; then
  ok R03 "REQ-250 §4 工具非預設啟用"
else
  ng R03 "REQ-250 §4 未規定工具非預設啟用"
fi

echo "=== CC-ALLTOOLS qa 驗收結束 ==="
if [[ $fail -eq 0 ]]; then
  echo "QA-ACCEPTANCE OK"
else
  echo "QA-ACCEPTANCE FAIL"
fi
exit $fail
