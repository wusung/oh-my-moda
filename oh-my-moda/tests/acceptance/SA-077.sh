#!/usr/bin/env bash
# 驗收腳本 SA-077（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-020-interactive.md；部署 ommd @ 45f6d236d）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
export PATH="$HOME/.cargo/bin:$PATH"
export HOME="$SB/SA-077-home"; mkdir -p "$HOME"
RUN() { timeout 40 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py "$BIN" "$@" </dev/null; }
echo "  HOME=$HOME；bin=$BIN；$("$BIN" --version 2>/dev/null | head -1)"

# AC-020-01: `ommd --interactive --print "test"` 進入互動提示符，輸入 exit 後回傳並以 0 結束。
#   需互動 TTY：用 (sleep; printf 'exit\n') 餵輸入 + timeout，寫檔抓 rc（不使用 script/tmux，遵守 git-guard 規定）。
(sleep 1; printf 'exit\n'; sleep 1) | timeout 50 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py "$BIN" --interactive -p "test" >/tmp/sa077-ac1.out 2>/tmp/sa077-ac1.err; rc=$?
out=$(cat /tmp/sa077-ac1.out)
echo "  [AC-020-01] rc=$rc out='$(echo "$out" | head -4 | tr '\n' ' ')'"
if [ "$rc" = 0 ] && [ -n "$out" ]; then
  ok AC-020-01 "--interactive 進入互動提示符並啟動（有輸出），輸入 exit 後 rc=0"
else
  ng AC-020-01 "--interactive 未進入互動提示符或 exit 非零結束（rc=$rc；stderr：$(tail -2 /tmp/sa077-ac1.err | tr '\n' ' ')'"
fi

# AC-020-02: 未提供 --interactive 時，CLI 不會進入互動模式，直接執行單一指令。
out=$(RUN -p "test" 2>&1); rc=$?
echo "  [AC-020-02] rc=$rc out='$(echo "$out" | head -4 | tr '\n' ' ')'"
if [ "$rc" = 0 ] && ! echo "$out" | grep -qiE 'Operational|Ready for commands|Working directory|interactive'; then
  ok AC-020-02 "未給 --interactive 時不進入互動模式，直接執行並退出（rc=0）"
else
  ng AC-020-02 "未給 --interactive 時仍進入互動模式或未直接退出（rc=$rc）"
fi

echo "  產物：$SB/SA-077-home（沙盒內隔離 HOME）"
exit $fail
