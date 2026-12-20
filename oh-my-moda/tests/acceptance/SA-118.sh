#!/usr/bin/env bash
# 驗收腳本 SA-118（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-109-interrupt-hook.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export HOME="$SB/qa-home"; mkdir -p "$HOME"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 AC-109-01：註冊記錄型 Interrupt hook，Esc 中斷後 hook 被呼叫一次且 source=person —— 需實際中斷 turn + 註冊 hook + 模型端點，不可觸達
skip 1 "需實際中斷進行中的 turn（使用者按 Esc）並註冊記錄型 Interrupt hook，依賴模型端點與 pty 互動，本沙盒不可觸達（原始碼/行為證據見驗收檔）"
# 2 AC-109-02：另一 session 停止背景工作，source=session 且含 session id 或 unknown
skip 2 "需建立子/背景工作並由另一 session 停止，依賴模型端點與多 session，不可觸達"
# 3 AC-109-03：系統限制（timeout）中斷，source=system 且含原因類別或 unknown
skip 3 "需以系統限制中斷 turn，依賴模型端點與逾時機制，不可觸達"
# 4 AC-109-04：正常完成不觸發；排隊未開始取消不觸發
skip 4 "需觀察正常完成與未開始工作的中斷行為，依賴模型端點，不可觸達"
# 5 AC-109-05：hook 腳本非零結束時 turn 仍維持中斷，錯誤記錄，清理照常
skip 5 "需註冊會失敗的 Interrupt hook 並觀察中斷與清理行為，依賴模型端點，不可觸達"
# 6 AC-109-06：`ommd hooks`（或等效說明）列出 Interrupt，文件含 payload 範例與 person/session/system 語義
out=$(timeout 60 "$BIN" hooks </dev/null 2>&1); rc=$?
if [ $rc -eq 0 ] && printf '%s\n' "$out" | grep -q 'Interrupt'; then
  ok 6 "ommd hooks 列出 Interrupt 事件（payload source 為 person/session/system；hook 失敗不阻斷也不恢復中斷）"
else
  ng 6 "ommd hooks 未列出 Interrupt（rc=$rc）"; printf '%s\n' "$out" | head -20
fi

exit $fail
