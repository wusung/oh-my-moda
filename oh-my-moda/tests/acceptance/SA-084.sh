#!/usr/bin/env bash
# 驗收腳本 SA-084（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-064-auth-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 AC-064-01：執行 `ommd auth status` 於未登入狀態時，輸出 JSON 含 "loggedIn": false 類似欄位，退出碼 0。
out=$(timeout 20 "$BIN" auth status </dev/null 2>&1); code=$?
echo "$out" | head -20
if [ "$code" -eq 0 ] && echo "$out" | grep -q '"loggedIn": *false'; then
  ok 1 "auth status 未登入輸出 JSON 含 loggedIn:false 且退出碼 0（實際 exit $code）"
else
  ng 1 "auth status 未輸出 JSON 含 loggedIn:false（實際 exit $code；子命令可能不存在，落入互動模式）：$out"
fi

# 2 AC-064-02：完成一次 login 後，`ommd auth status --json` 顯示已登入及帳號識別；`ommd auth logout` 後再次 `status` 顯示未登入。
out=$(timeout 20 "$BIN" auth login </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -q 'unexpected argument .auth.' || echo "$out" | grep -qi 'unknown command\|not found\|no such command'; then
  ng 2 "auth login 子命令不存在（實際：$out）；無法完成 login→status→logout 鏈"
else
  ng 2 "auth login 未產生預期登入流程（實際 exit $code）：$out"
fi

# 3 AC-064-03：`ommd auth logout` 在未登入狀態執行，不報錯（冪等），退出碼 0。
out=$(timeout 20 "$BIN" auth logout </dev/null 2>&1); code=$?
echo "$out" | head -20
if [ "$code" -eq 0 ] && ! echo "$out" | grep -qi 'error\|panic\|traceback'; then
  ok 3 "auth logout 未登入時不報錯且退出碼 0（實際 exit $code）"
else
  ng 3 "auth logout 未登入時非預期行為（實際 exit $code）：$out"
fi

# 4 AC-064-04：寫入的憑證檔權限為 0600（`stat -c %a` 驗證）；`grep` 該檔案不得在任何日誌中完整出現。
if [ -f ~/.moda/auth.json ]; then
  perms=$(stat -c %a ~/.moda/auth.json 2>/dev/null || echo "n/a")
  if [ "$perms" = "600" ]; then
    ok 4 "憑證檔 ~/.moda/auth.json 權限為 0600"
  else
    ng 4 "憑證檔 ~/.moda/auth.json 權限非 0600（實際 $perms）"
  fi
else
  ng 4 "未產生憑證檔 ~/.moda/auth.json（auth 子命令未實作，無登入寫入）"
fi

# 5 AC-064-05：`ommd auth login` 逾時或使用者取消時，輸出明確錯誤訊息且不殘留半完成憑證檔。
out=$(timeout 20 "$BIN" auth login --email user@example.com </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -qi 'timeout\|cancel\|取消\|逾時' && [ "$code" -ne 0 ]; then
  ok 5 "auth login 逾時/取消輸出明確錯誤且退出碼非零（實際 exit $code）"
else
  ng 5 "auth login 未產生預期逾時/取消錯誤（實際 exit $code；子命令可能不存在）：$out"
fi

exit $fail
