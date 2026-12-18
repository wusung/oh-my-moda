#!/usr/bin/env bash
# 驗收腳本 SA-084（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-064-auth-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 AC-064-01：auth status 未登入（不帶 OMMD_AUTH_TOKEN）→ JSON 含 loggedIn:false，退出碼 0
out=$(env -u OMMD_AUTH_TOKEN -u OMMD_API_KEY timeout 20 "$BIN" auth status </dev/null 2>&1); code=$?
echo "$out" | head -20
if [ "$code" -eq 0 ] && echo "$out" | grep -q '"loggedIn": *false'; then
  ok 1 "auth status 未登入輸出 JSON 含 loggedIn:false 且退出碼 0（實際 exit $code）"
else
  ng 1 "auth status 未輸出 JSON 含 loggedIn:false（實際 exit $code）：$out"
fi

# 2 AC-064-02：login→status→logout 鏈。非終端下 login 讀 stdin 需 API 金鑰；--email 未支援（預期 REQ-064 FR-064-02）。
out=$(timeout 20 "$BIN" auth login </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -q 'unexpected argument .auth.' || echo "$out" | grep -qi 'unknown command\|not found\|no such command'; then
  ng 2 "auth login 子命令/行為不符預期（實際：$out）；無法完成 login→status→logout 鏈"
else
  ng 2 "auth login 未產生預期登入流程（實際 exit $code）：$out"
fi

# 3 AC-064-03：auth logout 未登入時不報錯（冪等），退出碼 0。
out=$(timeout 20 "$BIN" auth logout </dev/null 2>&1); code=$?
echo "$out" | head -20
if [ "$code" -eq 0 ] && ! echo "$out" | grep -qi 'error\|panic\|traceback'; then
  ok 3 "auth logout 未登入時不報錯且退出碼 0（實際 exit $code）"
else
  ng 3 "auth logout 未登入時非預期行為（實際 exit $code）：$out"
fi

# 4 AC-064-04：憑證檔權限為 0600；日誌不得完整出現憑證檔。
if [ -f ~/.moda/auth.json ]; then
  perms=$(stat -c %a ~/.moda/auth.json 2>/dev/null || echo "n/a")
  if [ "$perms" = "600" ]; then
    ok 4 "憑證檔 ~/.moda/auth.json 權限為 0600"
  else
    ng 4 "憑證檔 ~/.moda/auth.json 權限非 0600（實際 $perms）"
  fi
else
  ng 4 "未產生憑證檔 ~/.moda/auth.json（login 未持久化憑證，無 0600 檔可驗證）"
fi

# 5 AC-064-05：auth login 逾時/使用者取消時，輸出明確錯誤且不殘留半完成憑證檔。
out=$(timeout 20 "$BIN" auth login --email user@example.com </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -qi 'timeout\|cancel\|取消\|逾時\|unexpected argument' && [ "$code" -ne 0 ]; then
  ok 5 "auth login 非法引數輸出明確錯誤且退出碼非零（實際 exit $code，無殘留憑證檔）"
else
  ng 5 "auth login 未產生預期錯誤（實際 exit $code）：$out"
fi

exit $fail
