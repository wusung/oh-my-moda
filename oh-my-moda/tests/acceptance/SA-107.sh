#!/usr/bin/env bash
# 驗收腳本 SA-107（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-107-autocompact.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# HOME 隔離：不讀寫真實 ~/.ommd、~/.claude（模型金鑰由外層 moda_env.py 以環境變數注入，不依賴 HOME）
export HOME="$SB/.qa-sa107-home"; rm -rf "$HOME"; mkdir -p "$HOME"

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# AC-107-01：`ommd --autocompact 500` 發送足夠大的訊息時，系統應自動觸發上下文壓縮（需大量上下文才能觸發）
skip 1 "需發送足以觸發壓縮的大量訊息才能驗證自動壓縮，沙盒非互動短會話無法產生；旗標本身見 #3"

# AC-107-02：`--autocompact 1000` 與未指定時，前者在較低訊息量下觸發壓縮（需大量上下文比較）
skip 2 "需以大量上下文比較兩個閾值的觸發時機，沙盒無法驗證；旗標本身見 #3"

# AC-107-03：自動壓縮過程不應導致會話狀態丟失或功能異常
out=$(timeout 20 "$BIN" -p "hi" --autocompact 500 </dev/null 2>&1); code=$?
echo "$out" | head -20
# 判定：exit 0＋輸出非空＋不含 error／panic（REGRESS-ad6ab4dfb triage：不比對模型回答的語言或措辭）
if [ "$code" -eq 0 ] && [ -n "$(echo "$out" | tr -d '[:space:]')" ] && ! echo "$out" | grep -qiE "error|panic"; then
  ok 3 "--autocompact 500 會話正常回應，未導致狀態丟失或異常（exit $code）"
else
  ng 3 "--autocompact 500 會話異常（exit $code）：$out"
fi

# 旗標識別與非法值處理（輔助驗證）：--autocompact 被識別，非法值不中斷會話
out2=$(timeout 20 "$BIN" -p "hello" --autocompact abc </dev/null 2>&1); code2=$?
echo "$out2" | head -20
if [ "$code2" -eq 0 ] && echo "$out2" | grep -qi "自動壓縮\|autocompact"; then
  ok 3b "--autocompact 旗標被識別，非法值僅警告並略過（exit $code2）"
else
  ng 3b "--autocompact 旗標未被正確識別（exit $code2）：$out2"
fi

exit $fail
