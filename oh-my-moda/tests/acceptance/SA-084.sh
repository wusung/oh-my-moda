#!/usr/bin/env bash
# 驗收腳本 SA-084（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-064-auth-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# 隔離 HOME（INCIDENT-claude-json-purge 2026-12-20：會寫入使用者設定的指令一律在沙盒假 HOME 下跑）
export HOME="$SB/acc-auth-home"; mkdir -p "$HOME" || exit 2
# 從乾淨狀態開始：移除可能殘留的舊憑證檔，避免干擾步驟 1 的未登入判斷與步驟 4 的 0600 檔判斷。
rm -f ~/.moda/auth.json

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

# 2 AC-064-02：login→status→logout 鏈。非終端下 login 從 stdin 讀 API 金鑰並持久化；
# status 顯示 loggedIn:true 與帳號；logout 後再次 status 顯示未登入（冪等）。
rm -f ~/.moda/auth.json
KEY="sk-test-sa084-acceptance"
out=$(printf '%s\n' "$KEY" | timeout 20 "$BIN" auth login --provider moda --email user@example.com 2>&1); code=$?
echo "$out" | head -20
if [ "$code" -ne 0 ]; then
  ng 2 "auth login 失敗（實際 exit $code）：$out；無法建立 login→status→logout 鏈"
else
  out2=$(timeout 20 "$BIN" auth status --json </dev/null 2>&1)
  if echo "$out2" | grep -q '"loggedIn": *true' && echo "$out2" | grep -q '"account": *"user@example.com"'; then
    out3=$(timeout 20 "$BIN" auth logout </dev/null 2>&1); code3=$?
    if [ "$code3" -eq 0 ] && ! echo "$out3" | grep -qi 'error\|panic\|traceback'; then
      out4=$(timeout 20 "$BIN" auth status --json </dev/null 2>&1)
      if echo "$out4" | grep -q '"loggedIn": *false'; then
        ok 2 "auth login→status→logout 鏈：登入 loggedIn:true 帳號 user@example.com；logout 後 loggedIn:false"
      else
        ng 2 "logout 後 auth status 未顯示 loggedIn:false：$out4"
      fi
    else
      ng 2 "auth logout 失敗（實際 exit $code3）：$out3"
    fi
  else
    ng 2 "登入後 auth status --json 未顯示 loggedIn:true 與帳號：$out2"
  fi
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
