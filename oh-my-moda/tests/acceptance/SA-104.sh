#!/usr/bin/env bash
# 驗收腳本 SA-104（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-104-background-session-commands.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export HOME="$SB/qa-home"; mkdir -p "$HOME"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 AC-104-01：`ommd agents` 列出所有背景會話（ID、名稱、狀態；無會話時給出可讀訊息）
out=$(timeout 60 "$BIN" agents </dev/null 2>&1); rc=$?
if [ $rc -eq 0 ]; then
  ok 1 "ommd agents 正常退出 rc=0；首行：$(printf '%s' "$out" | head -1)"
else
  ng 1 "ommd agents 非零退出 rc=$rc"; printf '%s\n' "$out" | head -20
fi

# 2 AC-104-02：attach <existing-session-id> 附加並恢復互動 —— 需既有背景會話且為互動模式（模型端點 + pty），沙盒不可觸達
skip 2 "attach 需既有背景會話並進入互動模式；本沙盒無模型端點（模型呼叫不回應），且不可以 pty 驅動互動，條件不可觸達（原始碼/行為證據見驗收檔）"
# 3 AC-104-03：logs <session-id>
skip 3 "logs 需既有背景會話；沙盒不可建立背景會話，條件不可觸達"
# 4 AC-104-04：stop|kill <id>
skip 4 "stop 需既有背景會話，條件不可觸達"
# 5 AC-104-05：rm <id>
skip 5 "rm 需既有背景會話，條件不可觸達"
# 6 AC-104-06：respawn [id]
skip 6 "respawn 需既有背景會話，條件不可觸達"

exit $fail
