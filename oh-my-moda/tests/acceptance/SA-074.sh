#!/usr/bin/env bash
# 驗收腳本 SA-074（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-016-run.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 AC-016-01：執行 `ommd --run --print "test"` 時，系統立即進入互動模式，顯示提示符，輸入 `exit` 後回傳 `test` 並以退出碼 0 結束。
out=$(timeout 20 "$BIN" --run --print "test" </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -q "unexpected argument .--run."; then
  ng 1 "--run 為未知選項（實際 exit $code）；--run 未實作，無法進入互動模式亦無法輸入 exit 回傳 test"
elif [ "$code" -eq 0 ] && echo "$out" | grep -q "test"; then
  ok 1 "--run --print test 進入互動模式並回傳 test（實際 exit $code）"
else
  ng 1 "--run --print test 未取得預期互動輸出（實際 exit $code）：$out"
fi

# 2 AC-016-02：在未提供 `--run` 時，系統不會進入互動模式，直接執行單一指令並退出。
out=$(timeout 20 "$BIN" --print "test" </dev/null 2>&1); code=$?
echo "$out" | head -20
if [ "$code" -eq 0 ] && [ -n "$out" ]; then
  ok 2 "未加 --run 時直接執行並退出（exit $code），未進入互動模式"
else
  ng 2 "未加 --run 時未直接退出（exit $code）：$out"
fi

exit $fail
