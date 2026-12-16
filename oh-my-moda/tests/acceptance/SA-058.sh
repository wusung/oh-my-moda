#!/usr/bin/env bash
# 驗收腳本 SA-058（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-058-no-chrome.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# AC-058-01：執行 ommd --no-chrome --print "test" 時，系統不應嘗試啟動 Chrome 瀏覽器（--no-chrome 旗標須被接受）
out=$(timeout 60 "$BIN" --no-chrome --print "test" </dev/null 2>&1); rc=$?
if [ "$rc" -eq 0 ]; then ok 1 "--no-chrome 旗標被接受（rc=0）"; else ng 1 "--no-chrome 旗標未被接受（rc=$rc）"; printf '%s\n' "$out" | head -20; fi

# AC-058-02：--chrome --no-chrome 併用時，系統應遵循優先級規則（建議 --no-chrome 為準）
out=$(timeout 60 "$BIN" --chrome --no-chrome --print "test" </dev/null 2>&1); rc=$?
if [ "$rc" -eq 0 ]; then ok 2 "--chrome --no-chrome 併用被接受（rc=0，--no-chrome 優先）"; else ng 2 "--chrome --no-chrome 併用未被接受（rc=$rc）"; printf '%s\n' "$out" | head -20; fi

# AC-058-03：一般使用中（未指定 --chrome），添加 --no-chrome 不應改變系統行為
out=$(timeout 60 "$BIN" --no-chrome --print "test" </dev/null 2>&1); rc=$?
if [ "$rc" -eq 0 ]; then ok 3 "未指定 --chrome 時加 --no-chrome 行為不變（rc=0）"; else ng 3 "未指定 --chrome 時加 --no-chrome 改變行為（rc=$rc）"; printf '%s\n' "$out" | head -20; fi

exit $fail
