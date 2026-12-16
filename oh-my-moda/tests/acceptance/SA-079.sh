#!/usr/bin/env bash
# 驗收腳本 SA-079（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-022-config.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 AC-022-01：執行 `ommd --config ./config.json --print "test"`，config.json 正確時系統應輸出 `test` 並退出碼 0。
printf '%s\n' '{"model":"test-model","maxTokens":100}' > config.json
out=$(timeout 20 "$BIN" --config ./config.json --print "test" </dev/null 2>&1); code=$?
echo "$out" | head -20
if [ "$code" -eq 0 ] && echo "$out" | grep -q '^test$'; then
  ok 1 "AC-022-01 ommd --config ./config.json --print 'test' 輸出 test 且退出碼 0（實際 exit $code）"
else
  ng 1 "AC-022-01 未取得預期輸出（實際 exit $code）"
fi

# 2 AC-022-02：執行 `ommd --config ./invalid.yaml --print "test"`，系統應回報 `Error: invalid config file`，退出碼非 0。
printf '%s\n' 'not: valid: yaml: [' > invalid.yaml
out=$(timeout 20 "$BIN" --config ./invalid.yaml --print "test" </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -q 'Error: invalid config file' && [ "$code" -ne 0 ]; then
  ok 2 "AC-022-02 ommd --config ./invalid.yaml --print 'test' 回報 Error: invalid config file 且退出碼非 0（實際 exit $code）"
else
  ng 2 "AC-022-02 未取得預期錯誤（實際 exit $code）"
fi

exit $fail
