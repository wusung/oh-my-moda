#!/usr/bin/env bash
# 驗收腳本 SA-064（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-064-auth-command.md，AC-064-01～05）。
# 用法：bash <本檔> <沙盒路徑，例 /home/ubuntu/Workspace/ommd-sandbox/<時間戳>> <執行檔名，例 ommd>
# 範圍：只驗 auth status／login／logout 與憑證檔；「登入後模型請求可用」屬 SA-221，不在本單。
# 安全：一律沙盒假 HOME（$SB/home）；開頭 unset OMMD_*/MODA_*/ANTHROPIC_* 憑證環境變數；
#       K＝每次執行隨機產生的測試金鑰（不讀任何真實金鑰）；OMMD_BASE_URL 指向 127.0.0.1 stub（只記錄請求數，用來證明 auth 指令不發網路請求）。
#       每個 ommd 呼叫：timeout 60 "$BIN" … </dev/null 2>&1 | head -200（login 以 printf 餵 stdin 取代 </dev/null）。
# 憑證檔路徑：2026-12-20 v0.9.0-rc.2 重驗起依 SA-221 Redo 改 $HOME/.ommd/.credentials.json（舊 $HOME/.moda/auth.json 只檢查不得產生）。
# 隔離 HOME：$SB/SA-064-home（INCIDENT-claude-json-purge）；unset 擴及 CLAUDE_CODE_*。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }

mkdir -p "$SB" || exit 2; SB=$(cd "$SB" && pwd -P)
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Z0-9_]*\)=.*/\1/p'); do unset "$v"; done
# 版本閘：印出受測執行檔完整路徑與版本；設 QA_EXPECT_VER（例 0.9.0-rc.5）時版本不符即停止
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
[ -z "${QA_EXPECT_VER:-}" ] || [ "${VER##* }" = "$QA_EXPECT_VER" ] || { echo "版本不符：預期 $QA_EXPECT_VER，停止"; exit 2; }
ROOT="$SB/acc-sa064-$$"; mkdir -p "$ROOT/proj" "$ROOT/out" || exit 2
export HOME="$SB/SA-064-home"; [ -e "$HOME" ] && HOME="$SB/SA-064-home-$$"; mkdir -p "$HOME" || exit 2; cd "$ROOT/proj" || exit 2
case "$HOME" in /home/ubuntu/Workspace/ommd-sandbox/*) ;; *) echo "HOME 不在沙盒：$HOME"; exit 2;; esac
K="sa064-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
STORE="$HOME/.ommd/.credentials.json"
LEGACY="$HOME/.moda/auth.json"
clear_store() { rm -f "$STORE" "$LEGACY"; }
OUT="$ROOT/out"; n=0
mask() { sed -e "s/$K/<K>/g"; }

# ---- 127.0.0.1 stub（任何請求都記一行，不記標頭值）----
cat > "$ROOT/stub.py" <<'PY'
import sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _any(self):
        open(LOG, "a").write(f"{self.command} {self.path}\n")
        self.send_response(401); self.send_header("content-length", "0"); self.end_headers()
    do_GET = do_POST = do_HEAD = _any
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
: > "$ROOT/stub.log"
timeout 300 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/stub.log" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in 1 2 3 4 5 6 7 8 9 10; do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  沙盒 HOME=$HOME；cwd=$ROOT/proj；stub=$OMMD_BASE_URL"
echo "  $(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# status：輸出存 $OUT/sN.txt，STATUS＝內容，回傳 ommd 退出碼
st() { n=$((n+1)); timeout 60 "$BIN" auth status "$@" </dev/null 2>&1 | head -200 >"$OUT/s$n.txt"; local rc=${PIPESTATUS[0]}
  STATUS=$(cat "$OUT/s$n.txt"); echo "    [status $* #$n] rc=$rc $(mask <<<"$STATUS" | head -c 500 | tr '\n' ' ')"; return $rc; }
jv() { jq -r "$1" <<<"$STATUS" 2>/dev/null; }
# login：金鑰經 stdin（非 argv）
login() { local key=$1; shift; n=$((n+1)); printf '%s\n' "$key" | timeout 60 "$BIN" auth login "$@" 2>&1 | head -200 >"$OUT/l$n.txt"; local rc=${PIPESTATUS[1]}
  echo "    [login $* #$n] rc=$rc $(mask <"$OUT/l$n.txt" | head -3 | tr '\n' ' ')"; return $rc; }
logout() { n=$((n+1)); timeout 60 "$BIN" auth logout "$@" </dev/null 2>&1 | head -200 >"$OUT/o$n.txt"; local rc=${PIPESTATUS[0]}
  echo "    [logout $* #$n] rc=$rc $(mask <"$OUT/o$n.txt" | head -3 | tr '\n' ' ')"; return $rc; }

# ===== AC-064-01：未登入 status → JSON 含 "loggedIn": false，exit 0 =====
echo "# AC-064-01"
t0=$(date +%s%N); st; R1=$?; ms=$(( ($(date +%s%N) - t0) / 1000000 )); S1=$STATUS
st --text; R1T=$?; T1=$STATUS
echo "    status 耗時 ${ms}ms（NFR-064-01 參考值 ≤100ms，含行程啟動）"
if [ $R1 -eq 0 ] && jq -e . >/dev/null 2>&1 <<<"$S1" && [ "$(jq -r .loggedIn <<<"$S1")" = false ] && [ $R1T -eq 0 ]; then
  ok 1 "未登入：預設輸出合法 JSON，loggedIn=false，exit 0；--text exit 0"
else ng 1 "未登入：rc=$R1 輸出=$(head -c 200 <<<"$S1")；--text rc=$R1T"; fi

# ===== AC-064-02：login 後 status --json 顯示已登入＋帳號識別；logout 後 status 未登入 =====
echo "# AC-064-02"
EMAIL="sa064@example.invalid"
login "$K" --provider moda --email "$EMAIL"; L2=$?
st --json; R2=$?; S2=$STATUS
st --text; T2=$STATUS
ACCT=$(jq -r '[.credentials[]?|select(.provider=="moda")|.account // empty]|first // empty' <<<"$S2")
PROV=$(jq -r '.activeProvider // empty' <<<"$S2"); METH=$(jq -r '.method // empty' <<<"$S2"); SRC=$(jq -r '.source // empty' <<<"$S2")
echo "    JSON 欄位：$(jq -c 'keys' <<<"$S2" 2>/dev/null)；credentials[0] 欄位：$(jq -c '.credentials[0]|keys? // []' <<<"$S2" 2>/dev/null)"
echo "    activeProvider=$PROV method=$METH source=$SRC account(email)=${ACCT:-無}"
logout; O2=$?
st; R2B=$?; S2B=$STATUS
if [ $L2 -eq 0 ] && [ $R2 -eq 0 ] && [ "$(jq -r .loggedIn <<<"$S2")" = true ] && [ -n "$PROV" ] && [ -n "$METH" ] && [ "$METH" != none ] \
   && [ -n "$SRC" ] && [ "$SRC" != none ] && [ "$ACCT" = "$EMAIL" ] && [ $O2 -eq 0 ] && [ $R2B -eq 0 ] && [ "$(jq -r .loggedIn <<<"$S2B")" = false ]; then
  ok 2 "login→loggedIn=true，識別欄位 provider=$PROV/method=$METH/source=$SRC/account=$ACCT；logout→loggedIn=false"
else ng 2 "login rc=$L2；status rc=$R2 loggedIn=$(jq -r .loggedIn <<<"$S2" 2>/dev/null) provider=$PROV method=$METH source=$SRC account=${ACCT:-無}；logout rc=$O2；之後 loggedIn=$(jq -r .loggedIn <<<"$S2B" 2>/dev/null)"; fi

# ===== AC-064-03：未登入時 logout 不報錯（冪等），exit 0 =====
echo "# AC-064-03"
clear_store
logout; O3A=$?; E3A=$(grep -ciE 'error|錯誤|panic' "$OUT/o$n.txt")
logout; O3B=$?; E3B=$(grep -ciE 'error|錯誤|panic' "$OUT/o$n.txt")
st; S3=$STATUS
if [ $O3A -eq 0 ] && [ $O3B -eq 0 ] && [ "$E3A" = 0 ] && [ "$E3B" = 0 ] && [ "$(jq -r .loggedIn <<<"$S3")" = false ]; then
  ok 3 "未登入下連續 logout 兩次皆 exit 0、無錯誤字樣，status 仍 loggedIn=false"
else ng 3 "logout rc=$O3A/$O3B、錯誤字樣行數=$E3A/$E3B、loggedIn=$(jq -r .loggedIn <<<"$S3" 2>/dev/null)"; fi

# ===== AC-064-04：憑證檔 0600；金鑰不在任何日誌/輸出中完整出現 =====
echo "# AC-064-04"
login "$K" --provider moda; L4=$?
MODE=$(stat -c %a "$STORE" 2>/dev/null || echo 無檔); DMODE=$(stat -c %a "$(dirname "$STORE")" 2>/dev/null || echo 無); LEG4=$([ -e "$LEGACY" ] && echo 有 || echo 無)
INSTORE=$(grep -cF -- "$K" "$STORE" 2>/dev/null || echo 0)
st; st --text
PROJK=$(rg -l -uuu -F -- "$K" "$ROOT/proj" 2>/dev/null | wc -l)
HK=$(rg -l -uuu -F -- "$K" "$HOME" 2>/dev/null | grep -vxF "$STORE" | wc -l)
OK4=$(rg -l -uuu -F -- "$K" "$OUT" 2>/dev/null | wc -l)
NOUT=$(ls "$OUT" | wc -l)
echo "    憑證檔=$STORE 權限=$MODE（目錄 $DMODE）；舊路徑 $LEGACY：$LEG4；憑證檔含 K 行數=$INSTORE（只計數不印）"
echo "    K 出現於：專案目錄 $PROJK 檔、HOME（除憑證檔）$HK 檔、ommd 全部輸出擷取 $OK4/$NOUT 檔"
if [ $L4 -eq 0 ] && [ "$MODE" = 600 ] && [ "$LEG4" = 無 ] && [ "$PROJK" -eq 0 ] && [ "$HK" -eq 0 ] && [ "$OK4" -eq 0 ]; then
  ok 4 "憑證檔 $STORE 權限 600；K 未出現在任何日誌/輸出/專案目錄"
else ng 4 "login rc=$L4、權限=$MODE、舊路徑=$LEG4、K 洩漏：proj=$PROJK HOME=$HK 輸出=$OK4"; fi

# ===== AC-064-05：取消（非 TTY 空輸入/EOF；TTY Ctrl-C）→ 明確錯誤、exit≠0、不殘留憑證檔 =====
echo "# AC-064-05"
logout >/dev/null; clear_store
# (a) 非 TTY 空行
login "" --provider moda; C5A=$?; M5A=$(head -1 "$OUT/l$n.txt"); F5A=$([ -e "$STORE" ] || [ -e "$LEGACY" ] && echo 有 || echo 無)
# (b) 非 TTY 立即 EOF
n=$((n+1)); timeout 60 "$BIN" auth login --provider moda </dev/null 2>&1 | head -200 >"$OUT/l$n.txt"; C5B=${PIPESTATUS[0]}
M5B=$(head -1 "$OUT/l$n.txt"); F5B=$([ -e "$STORE" ] || [ -e "$LEGACY" ] && echo 有 || echo 無)
echo "    [login </dev/null #$n] rc=$C5B $M5B"
LEFT=$(find "$HOME" -type f 2>/dev/null | sed "s|$HOME/||" | tr '\n' ' ')
echo "    憑證檔殘留：空行=$F5A EOF=$F5B；HOME 內檔案：${LEFT:-無}"
CLEAR5=0; for m in "$M5A" "$M5B"; do grep -qE '取消|逾時|cancel|timeout' <<<"$m" && CLEAR5=$((CLEAR5+1)); done
if [ $C5A -ne 0 ] && [ $C5B -ne 0 ] && [ "$CLEAR5" = 2 ] && [ "$F5A$F5B" = 無無 ] && [ -z "$LEFT" ]; then
  ok 5 "取消（空輸入／EOF）exit≠0（$C5A/$C5B）、錯誤訊息明確、無憑證檔殘留（5 分鐘逾時路徑超出 60s 上限，未黑箱實測）"
else ng 5 "rc 空行=$C5A EOF=$C5B；明確訊息 $CLEAR5/2；殘留 $F5A/$F5B；HOME 檔案：${LEFT:-無}"; fi

# (5b) TTY 下 Ctrl-C 取消：PTY 為控制終端、直接執行執行檔（不包 timeout，避免 SIGINT 被轉送成兩次；由驅動器 30 秒逾時強制結束）。
#   驅動器保留 slave 端，量測：提示出現後回顯是否關閉、結束後回顯是否還原。
cat > "$ROOT/pty.py" <<'PY2'
import os, pty, sys, time, select, struct, fcntl, termios, signal, subprocess, json
binp, outf = sys.argv[1], sys.argv[2]
m, s = pty.openpty(); fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
echo = lambda: bool(termios.tcgetattr(s)[3] & termios.ECHO)
def pre():
    for sg in (signal.SIGINT, signal.SIGQUIT, signal.SIGTERM, signal.SIGHUP): signal.signal(sg, signal.SIG_DFL)
    fcntl.ioctl(0, termios.TIOCSCTTY, 0)
e0 = echo()
p = subprocess.Popen([binp, "auth", "login", "--provider", "moda"], stdin=s, stdout=s, stderr=s, start_new_session=True, preexec_fn=pre)
buf = b""; t = time.time(); sent = None; e1 = None; killed = False
while True:
    r, _, _ = select.select([m], [], [], 0.2)
    if r:
        d = os.read(m, 4096); buf += d
        if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
        continue
    if p.poll() is not None: break
    if sent is None and (b"Ctrl-C" in buf or time.time() - t > 10):
        time.sleep(0.5); e1 = echo(); sent = len(buf); os.write(m, b"\x03")
    if time.time() - t > 30: killed = True; p.kill(); p.wait(); break
open(outf, "wb").write(buf)
print(json.dumps({"rc": p.returncode, "pos": sent if sent is not None else -1, "echo_before": e0, "echo_prompt": e1, "echo_after": echo(), "killed": killed}))
PY2
n=$((n+1)); timeout 60 python3 -I "$ROOT/pty.py" "$BIN" "$OUT/p$n.txt" >"$ROOT/pty.json" 2>"$ROOT/pty.err"
pj() { jq -r ".$1" "$ROOT/pty.json" 2>/dev/null; }
C5C=$(pj rc); POS5C=$(pj pos); C5C=${C5C:-999}; POS5C=${POS5C:-0}
PROMPT5C=$(grep -c 'Ctrl-C 取消' "$OUT/p$n.txt"); AFTER5C=$(tail -c +$((POS5C+1)) "$OUT/p$n.txt" | tr -d '\r' | sed '/^[[:space:]]*$/d')
F5C=$([ -e "$STORE" ] || [ -e "$LEGACY" ] && echo 有 || echo 無)
echo "    [PTY login ^C #$n] $(cat "$ROOT/pty.json" "$ROOT/pty.err" | tr '\n' ' ')；^C 之後輸出：${AFTER5C:-（無）}；憑證檔殘留=$F5C"
if [ "$PROMPT5C" -ge 1 ] && [ "$C5C" = 130 ] && [ "$F5C" = 無 ] && grep -qE '取消' <<<"$AFTER5C" && grep -q '未儲存任何憑證' <<<"$AFTER5C" \
   && [ "$(pj echo_prompt)" = false ] && [ "$(pj echo_after)" = true ]; then
  ok 5b "TTY Ctrl-C：exit=130、訊息「${AFTER5C}」、回顯 提示時=關／結束後=開、無憑證檔殘留"
else ng 5b "TTY Ctrl-C：exit=$C5C（預期 130）、^C 後輸出=${AFTER5C:-（無）}、回顯 提示時=$(pj echo_prompt) 結束後=$(pj echo_after)、殘留=$F5C"; fi

# ===== NFR-064-01 附帶：auth 指令全程無網路請求 =====
REQS=$(wc -l <"$ROOT/stub.log"); echo "# 附帶：stub 收到請求數=$REQS（auth status/login/logout 全程）"

clear_store
exit $fail
