#!/usr/bin/env bash
# 驗收腳本 D-008（REQ：缺陷，無 REQ；依 handoff /home/ubuntu/Workspace/oh-my-moda/handoff/D-008-swe-20261864.md Acceptance Criteria）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export HOME="$SB/qa-home"; mkdir -p "$HOME"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 --print 跑一輪後 `ommd session list` 可見該 session 並取得 id
out=$(timeout 60 "$BIN" --print "ping" </dev/null 2>&1); rcp=$?
S=$(ls -t "$HOME/.moda/sessions/"*.json 2>/dev/null | head -1)
ID=$(jq -r .id "$S" 2>/dev/null || echo "")
list=$(timeout 60 "$BIN" session list </dev/null 2>&1); rcl=$?
if [ -n "$ID" ] && [ $rcl -eq 0 ] && printf '%s\n' "$list" | grep -q "$ID"; then
  ok 1 "--print 後 session list 可見該 session，id=$ID"
else
  ng 1 "session list 未列出剛建立的 session（id=${ID:-（未取得）}，session list rc=$rcl）"; printf '%s\n' "$list" | head -20
fi

# 2 `ommd --resume <id>` 非互動續接成功
if [ -n "$ID" ]; then
  rout=$(timeout 60 "$BIN" --resume "$ID" </dev/null 2>&1); rrc=$?
  if [ $rrc -eq 0 ]; then
    ok 2 "--resume $ID 非互動續接成功"
  else
    ng 2 "--resume $ID 非互動續接失敗 rc=$rrc"; printf '%s\n' "$rout" | head -20
  fi
else
  ng 2 "未取得 session id，--resume 無法執行"
fi

exit $fail
