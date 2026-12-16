#!/usr/bin/env bash
# 驗收腳本 SA-073（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-015-max-tokens.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 AC-015-01：執行 `ommd --max-tokens 50 --print "test"` 時，回應的 token 數量不超過 50，退出碼 0。
out=$(timeout 20 "$BIN" --max-tokens 50 --print "test" </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -q 'unexpected argument .--max-tokens.'; then
  ng 1 "--max-tokens 為未知選項（實際：exit $code，unexpected argument --max-tokens）；未實作 --max-tokens"
else
  ng 1 "--max-tokens 50 未取得預期輸出（實際 exit $code）：$out"
fi

# 2 AC-015-02：執行 `ommd --max-tokens -5 --print "test"` 時，系統回報 `Error: invalid max-tokens value`，退出碼非 0。
out=$(timeout 20 "$BIN" --max-tokens -5 --print "test" </dev/null 2>&1); code=$?
echo "$out" | head -20
if [ "$code" -ne 0 ] && echo "$out" | grep -q 'Error: invalid max-tokens value'; then
  ok 2 "--max-tokens -5 回報 Error: invalid max-tokens value 且退出碼非零（實際 exit $code）"
else
  ng 2 "--max-tokens -5 未回報預期錯誤（實際 exit $code）：$out"
fi

exit $fail
