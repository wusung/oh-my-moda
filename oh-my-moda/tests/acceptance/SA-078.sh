#!/usr/bin/env bash
# 驗收腳本 SA-078（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-021-startup-download.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 獨立 HOME（每次重建）：啟動檔下載寫入 $HOME/.ommd/startup/，不得動到真實使用者層。
export HOME="$SB/.home"; rm -rf "$HOME"; mkdir -p "$HOME"

STARTUP_FILE="$HOME/.ommd/startup/rust-logo-512x512.png"
EXPECTED_SHA256="38c08733444d8673b66e1e9e67420b462dd0e5567bea18d84da7b11d1c8cf118"

# 1 AC-021-01：執行 `ommd --startup-download --print "test"`，資源不存在時系統下載並輸出 `Startup files downloaded`，返回碼 0。
rm -f "$STARTUP_FILE"
out=$(timeout 20 "$BIN" --startup-download --print "test" </dev/null 2>&1); code=$?
echo "$out" | head -20
if [ "$code" -eq 0 ] && echo "$out" | grep -q 'Startup files downloaded'; then
  ok 1 "AC-021-01 ommd --startup-download --print 'test' 輸出 Startup files downloaded 且退出碼 0（實際 exit $code）"
else
  ng 1 "AC-021-01 未取得預期輸出（實際 exit $code）"
fi

# 2 AC-021-04：下載後檔案寫入 $HOME/.ommd/startup/，SHA256 與預期值相符；不相符時系統報錯並不使用該檔案（startup.rs:131-142，原始碼證據見驗收檔）。
actual=$(sha256sum "$STARTUP_FILE" 2>/dev/null | awk '{print $1}')
if [ -f "$STARTUP_FILE" ] && [ "$actual" = "$EXPECTED_SHA256" ]; then
  ok 4 "AC-021-04 啟動檔案已寫入 $STARTUP_FILE，sha256=$actual 與原始碼預期常數相符（startup.rs:11）"
else
  ng 4 "AC-021-04 檔案未寫入或 sha256 不符（實際 ${actual:-（無檔案）}，預期 $EXPECTED_SHA256）"
fi

# 3 AC-021-02：下載失敗時系統回報 `Error: failed to download startup files`，返回碼非 0。
#    黑箱無法觸發：下載 URL 為編譯時常數（startup.rs:10），沙盒無外網故障注入權限（unshare: Operation not permitted，非 root），亦無覆寫端點的環境變數。
#    原始碼證據寫在驗收檔，不放入本腳本：run_startup_download 於任何 Err 時 eprintln 該訊息並 exit 1（startup.rs:149-160）。
skip 2 "AC-021-02 原始碼證據，未黑箱：失敗分支（startup.rs:149-160）無黑箱觸發點"

# 4 AC-021-03：模擬網路下載失敗時重試 3 次後回報錯誤並以非零退出碼結束。
#    黑箱無法觸發，且重試次數對外部不可见；原始碼證據寫在驗收檔：download_startup_file 最多重試 3 次（startup.rs:118），失敗後 exit 1（startup.rs:144-146）。
skip 4 "AC-021-03 原始碼證據，未黑箱：重試 3 次（startup.rs:118）與失敗路徑（startup.rs:144-146）無黑箱觸發點"

exit $fail
