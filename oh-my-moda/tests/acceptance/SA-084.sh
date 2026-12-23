#!/usr/bin/env bash
# 驗收腳本 SA-084（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-064-auth-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# 隔離 HOME（INCIDENT-claude-json-purge 2026-12-20：會寫入使用者設定的指令一律在沙盒假 HOME 下跑）
export HOME="$SB/acc-auth-home"; mkdir -p "$HOME" || exit 2
# 清掉會影響認證判斷的環境變數（OMMD_*／MODA_*／ANTHROPIC_*）
for v in $(env | cut -d= -f1 | grep -E '^(OMMD_|MODA_|ANTHROPIC_)'); do unset "$v"; done
# 憑證檔位置依版本：v0.8.x 以前寫 ~/.moda/auth.json，v0.9.0 起寫 ~/.ommd/.credentials.json（REGRESS-f6c832a19 triage，2026-12-23）。
# 以版號選擇，不看哪個檔存在：否則新版寫回舊位置也會 PASS。
VER=$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)
case "$VER" in "oh-my-moda-cli 0."[1-8].*) AF="$HOME/.moda/auth.json" ;; *) AF="$HOME/.ommd/.credentials.json" ;; esac
echo "INFO 0 版本「$VER」，預期憑證檔 ${AF/#$HOME/\~}"
# 從乾淨狀態開始：移除可能殘留的舊憑證檔，避免干擾步驟 1 的未登入判斷與步驟 4 的 0600 檔判斷。
rm -f "$AF"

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
rm -f "$AF"
# 每次執行產生隨機假金鑰（不讀真實金鑰檔）
KEY="sk-fake-sa084-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
perm_login="n/a"; ncred_login=0; leak=""
out=$(printf '%s\n' "$KEY" | timeout 20 "$BIN" auth login --provider moda --email user@example.com 2>&1); code=$?
echo "$out" | head -20
if [ "$code" -ne 0 ]; then
  ng 2 "auth login 失敗（實際 exit $code）：$out；無法建立 login→status→logout 鏈"
else
  # AC-064-04 取證：login 後立即檢查憑證檔（logout 會把憑證庫清空，不能等到 logout 後才看）
  if [ -f "$AF" ]; then
    perm_login=$(stat -c %a "$AF")
    ncred_login=$(grep -o '"provider"' "$AF" | wc -l)
  fi
  out2=$(timeout 20 "$BIN" auth status --json </dev/null 2>&1)
  if echo "$out2" | grep -q '"loggedIn": *true' && echo "$out2" | grep -q '"account": *"user@example.com"'; then
    out3=$(timeout 20 "$BIN" auth logout </dev/null 2>&1); code3=$?
    if [ "$code3" -eq 0 ] && ! echo "$out3" | grep -qi 'error\|panic\|traceback'; then
      out4=$(timeout 20 "$BIN" auth status --json </dev/null 2>&1)
      # 日誌（login/status/logout 輸出）不得出現完整金鑰
      printf '%s\n%s\n%s\n%s\n' "$out" "$out2" "$out3" "$out4" | grep -qF "$KEY" && leak="輸出含完整金鑰"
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

# 4 AC-064-04：login 寫入的憑證檔權限為 0600（於步驟 2 login 後立即取證）；日誌不得完整出現金鑰。
if [ "$perm_login" = "600" ] && [ "$ncred_login" -ge 1 ] && [ -z "$leak" ]; then
  ok 4 "login 後 ${AF/#$HOME/\~} 存在、權限 0600、含 $ncred_login 筆憑證；login/status/logout 輸出不含完整金鑰"
else
  ng 4 "login 後憑證檔 ${AF/#$HOME/\~} 不符（權限 $perm_login、憑證筆數 $ncred_login）${leak:+；$leak}"
fi

# 5 AC-064-05：auth login 逾時/使用者取消時，輸出明確錯誤且不殘留半完成憑證檔。
# 非終端 stdin 直接 EOF＝使用者未輸入金鑰即取消；--email 為 REQ 支援旗標，不再以 unexpected argument 充數。
# 5 分鐘逾時（NFR-064-02）不在本腳本範圍。
rm -f "$AF"
out=$(timeout 20 "$BIN" auth login --email user@example.com </dev/null 2>&1); code=$?
echo "$out" | head -20
residual=0; [ -f "$AF" ] && residual=$(grep -o '"provider"' "$AF" | wc -l)
if echo "$out" | grep -qi 'timeout\|cancel\|取消\|逾時' && [ "$code" -ne 0 ] && [ "$residual" -eq 0 ]; then
  ok 5 "auth login 取消輸出明確錯誤、退出碼非零（實際 exit $code），未殘留憑證"
else
  ng 5 "auth login 取消行為不符（實際 exit $code、殘留憑證 $residual 筆）：$out"
fi

exit $fail
