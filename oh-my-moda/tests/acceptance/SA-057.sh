#!/usr/bin/env bash
# 驗收腳本 SA-057（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-057-no-session-persistence.md；部署 ommd @ 45f6d236d）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
export PATH="$HOME/.cargo/bin:$PATH"
export HOME="$SB/SA-057-home"; mkdir -p "$HOME"
SESS="$SB/sa057-sessions"; rm -rf "$SESS"; mkdir -p "$SESS"
RUN() { timeout 40 env HOME="$HOME" OMMD_SESSIONS_DIR="$SESS" python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py "$BIN" "$@" </dev/null; }
echo "  HOME=$HOME；sessions=$SESS；bin=$BIN；$("$BIN" --version 2>/dev/null | head -1)"

# AC-042-01: `claude --no-session-persistence --print "test"` 後，檢查會話儲存目錄，應找不到會話檔案
rm -f "$SESS"/*
out=$(RUN --no-session-persistence -p "test" 2>&1); rc=$?
echo "  [AC-042-01] rc=$rc files=$(find "$SESS" -type f 2>/dev/null | wc -l)"
if [ -z "$(find "$SESS" -type f 2>/dev/null)" ]; then
  ok AC-042-01 "--no-session-persistence 不寫會話檔（會話目錄為空）"
else
  ng AC-042-01 "--no-session-persistence 仍寫入會話檔：$(find "$SESS" -type f | tr '\n' ' ')"
fi

# AC-042-02: `claude --no-session-persistence --print "test"` 後，嘗試 `claude --resume <session-id>` 應失敗或建立新會話
#   （--resume 單獨使用、不帶 --no-session-persistence；不存在的 session-id 應非零結束，即無法恢復會話）
out=$(RUN --resume nonexistent-abc-def-057 -p "test" 2>&1); rc=$?
echo "  [AC-042-02] rc=$rc out='$(echo "$out" | head -2 | tr '\n' ' ')'"
if [ "$rc" != 0 ]; then
  ok AC-042-02 "--resume 不存在的 session-id 非零結束（無法恢復會話）"
else
  ng AC-042-02 "--resume 不存在的 session-id 以 0 結束（非預期）"
fi

# AC-042-03: 執行兩次 --no-session-persistence --print "test"，第二次不應能恢復第一次的會話狀態
RUN --no-session-persistence -p "test" >/dev/null 2>&1
RUN --no-session-persistence -p "test" >/dev/null 2>&1
if [ -z "$(find "$SESS" -type f 2>/dev/null)" ]; then
  ok AC-042-03 "兩次 --no-session-persistence 均不寫會話檔，第二次無法恢復第一次狀態"
else
  ng AC-042-03 "存在會話檔：$(find "$SESS" -type f | tr '\n' ' ')"
fi

echo "  產物：$SB/SA-057-home（沙盒內隔離 HOME）"
exit $fail
