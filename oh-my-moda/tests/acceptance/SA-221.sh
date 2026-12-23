#!/usr/bin/env bash
# 驗收腳本 SA-221（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-221-auth-methods.md，第一階段 M0/M1/M2）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# stub 版（lead 裁決 1）：K＝每次執行隨機產生的測試金鑰；127.0.0.1 stub 端點只接受 K（x-api-key 或 Bearer），
# 記錄每個請求的標頭比對結果（==K／!=K／none，不記值）；OMMD_BASE_URL 指向 stub。不需要也不讀取任何真實憑證。
# 2026-12-20 v0.9.0-rc.1 重驗：憑證庫改 ~/.ommd/.credentials.json（PM 裁決）；設 OMMD_MODEL（D-064）；
# AC-221-09 改以 python pty（160x40、回 CPR）實操 /login、/logout，不再 SKIP。
# 2026-12-23 改寫（v0.8.0-rc.18 補驗）；AC 斷言不變，修正三處腳本問題：
#   (1) #9 等不到 /login 的金鑰提示時不再把 K 打進主輸入列。原本會把 K 當一般訊息送出，K 因此回顯並寫入對話記錄，#7 誤報洩漏。
#   (2) #6、#7、#8 改看「實際的」憑證檔（REQ 路徑不存在時用舊路徑 ~/.moda/auth.json）；原本比對不存在的檔案，#8「已登入」情境形同沒測。路徑是否符合 REQ 仍由 #3 判定。
#   (3) #8 加正向對照：同樣的 TTY 流程改為輸入金鑰，必須登入成功且不回顯。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }

for v in $(compgen -e | grep -E '^(OMMD_|MODA_|ANTHROPIC_|CLAUDE_CODE_)'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
ROOT="$SB/acc-sa221"; mkdir -p "$ROOT/proj" "$ROOT/out" "$ROOT/tools" || exit 2
export HOME="$SB/SA-221-home"; mkdir -p "$HOME"; cd "$ROOT/proj" || exit 2
K="sa221-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
BAD="sa221-invalid-$(head -c6 /dev/urandom | od -An -tx1 | tr -d ' \n')"
STORE="$HOME/.ommd/.credentials.json"      # AC-221-03 原文路徑（PM 裁決）
LEGACY="$HOME/.moda/auth.json"
cred() { [ -e "$STORE" ] || [ ! -e "$LEGACY" ] && echo "$STORE" || echo "$LEGACY"; }   # 實際使用的憑證檔
nmoda() { jq '[.credentials[]?|select(.provider=="moda")]|length' "$(cred)" 2>/dev/null || echo 0; }
case "$(realpath -m "$HOME")/" in "$(realpath "$SB")"/*) ;; *) echo "HOME 不在沙盒內"; exit 2;; esac
MODEL="sa221-model"                         # 非 "moda" 的模型 id，檢查 activeProvider 是 provider id
OUT="$ROOT/out"; n=0
mask() { sed -e "s/$K/<K>/g" -e "s/$BAD/<BAD>/g"; }

# ---- stub 端點 ----
cat > "$ROOT/tools/stub.py" <<'PY'
import json, os, sys, http.server
K = os.environ["STUB_VALID_KEY"]; PORTF, LOG = sys.argv[1], sys.argv[2]
def cls(v):
    if v is None: return "none"
    if v.lower().startswith("bearer "): v = v[7:]
    return "==K" if v == K else "!=K"
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _rec(self):
        xa, au = self.headers.get("x-api-key"), self.headers.get("authorization")
        ok = "==K" in (cls(xa), cls(au))
        with open(LOG, "a") as f:
            f.write(f"{self.command} {self.path} x-api-key={cls(xa)} authorization={cls(au)} -> {'200' if ok else '401'}\n")
        return ok
    def _send(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def _deny(self):
        self._send(401, {"type": "error", "error": {"type": "authentication_error", "message": "stub: invalid x-api-key"}})
    def do_GET(self):
        if not self._rec(): return self._deny()
        self._send(200, {"data": [{"id": "sa221-model", "type": "model", "display_name": "sa221-model"}, {"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        if not self._rec(): return self._deny()
        try: req = json.loads(body or b"{}")
        except Exception: req = {}
        model = req.get("model", "moda")
        if req.get("stream"):
            self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
            ev = [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                  ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                  ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "STUB-OK"}}),
                  ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                  ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                  ("message_stop", {"type": "message_stop"})]
            for e, d in ev:
                self.wfile.write(f"event: {e}\ndata: {json.dumps(d)}\n\n".encode()); self.wfile.flush()
            self.close_connection = True
        else:
            self._send(200, {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [{"type": "text", "text": "STUB-OK"}], "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
# ---- PTY 驅動（範本 SA-203.sh）：STEPS JSON（send／wait／sleep／mark／log），160x40，回 CPR；輸出去 ANSI ----
cat > "$ROOT/tools/pty.py" <<'PY'
import fcntl, json, os, pty, re, select, struct, subprocess, sys, termios, time
tmo, argv = sys.argv[1], sys.argv[2:]; LOG = os.environ.get("STUBLOG")
m, s = pty.openpty()
fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
env = dict(os.environ, TERM="xterm-256color", COLUMNS="160", LINES="40")
p = subprocess.Popen(["timeout", tmo] + argv, stdin=s, stdout=s, stderr=s, close_fds=True, env=env, start_new_session=True)
os.close(s); fcntl.fcntl(m, fcntl.F_SETFL, os.O_NONBLOCK)
out = bytearray(); CAP = 1 << 20
def pump(dt):
    end = time.time() + dt
    while time.time() < end and len(out) < CAP:
        r, _, _ = select.select([m], [], [], 0.1)
        if r:
            try: d = os.read(m, 65536)
            except OSError: return False
            if not d: return False
            out.extend(d)
            if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
        if p.poll() is not None: return False
    return True
def clean(b): return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b\][^\x07]*\x07|\x1b[()][A-Z0-9]|\x1b[=>78]", "", b.decode("utf-8", "replace"))
skip = False      # 標了 need 的 wait 沒等到時，略過到下一個 mark（不把金鑰打進不是金鑰提示的地方）
for st in json.loads(os.environ["STEPS"]):
    if skip and "mark" not in st: continue
    skip = False
    if "send" in st:
        os.write(m, st["send"].encode())
        shown = "<secret>" if st.get("secret") else st["send"]
        out.extend(("\n<<SEND %r>>\n" % shown).encode())
    elif "sleep" in st: pump(st["sleep"])
    elif "mark" in st:
        out.extend(("\n<<MARK %s>>\n" % st["mark"]).encode())
        if LOG: open(LOG, "a").write("MARK %s\n" % st["mark"])
    elif "wait" in st:
        start = len(out); end = time.time() + st.get("t", 10); hit = False
        while time.time() < end:
            if not pump(0.3): break
            if re.search(st["wait"], clean(bytes(out[start:]))): hit = True; break
        out.extend(("\n<<WAIT %r %s>>\n" % (st["wait"], "HIT" if hit else "MISS")).encode())
        skip = bool(st.get("need")) and not hit
pump(1)
try: os.killpg(p.pid, 15); p.wait(timeout=5)
except Exception:
    try: os.killpg(p.pid, 9)
    except Exception: pass
sys.stdout.write(clean(bytes(out[:CAP]))); print("\n<<RC %s>>" % p.returncode)
PY
: > "$ROOT/port"
STUB_VALID_KEY="$K" timeout 280 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$ROOT/stub.log" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")" OMMD_MODEL="$MODEL"
echo "  stub=$OMMD_BASE_URL；假 HOME=$HOME；OMMD_MODEL=$MODEL；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)"

send() { n=$((n+1)); : > "$ROOT/stub.log"
  timeout 60 "$BIN" -p "reply OK" </dev/null >"$OUT/p$n.txt" 2>&1; local rc=$?
  STUBLINE=$(tr '\n' ';' < "$ROOT/stub.log"); SENDOUT=$(grep -v 'note: --print' "$OUT/p$n.txt" | head -3 | mask | tr '\n' ' ')
  echo "    [-p #$n] rc=$rc stub:{${STUBLINE:-無請求}} 輸出：$SENDOUT"; return $rc; }
st() { n=$((n+1)); timeout 30 "$BIN" auth status "$@" </dev/null >"$OUT/s$n.txt" 2>&1; local rc=$?
  STATUS=$(head -c 600 "$OUT/s$n.txt"); echo "    [status #$n] rc=$rc $(mask <<<"$STATUS")"; return $rc; }
jv() { jq -r "$1" <<<"$STATUS" 2>/dev/null; }
login() { n=$((n+1)); printf '%s\n' "$1" | timeout 30 "$BIN" auth login --provider moda >"$OUT/l$n.txt" 2>&1; local rc=$?
  echo "    [login #$n] rc=$rc $(mask <"$OUT/l$n.txt" | head -2 | tr '\n' ' ')"; return $rc; }

# 1 AC-221-01（不退化）
echo "# AC-221-01"
export OMMD_API_KEY="$K"; st; R1=$?; send; P1=$?; S1=$STUBLINE; unset OMMD_API_KEY
if [ $R1 -eq 0 ] && [ "$(jv .loggedIn)" = true ] && [ "$(jv .activeProvider)" = moda ] && [ "$(jv .method)" = api-key ] \
   && [ "$(jv .source)" = env:OMMD_API_KEY ] && [ $P1 -eq 0 ] && grep -q 'x-api-key===K' <<<"$S1" && [ ! -e "$STORE" ]; then
  ok 1 "env K：-p 成功（stub x-api-key==K），status 四欄位相符（OMMD_MODEL=$MODEL 時 activeProvider=moda）"; else ng 1 "env K：-p rc=$P1（stub:$S1）、status rc=$R1 loggedIn=$(jv .loggedIn) activeProvider=$(jv .activeProvider)（應為 moda）method=$(jv .method) source=$(jv .source)"; fi

export OMMD_API_KEY="$K"; OMMD_MODEL=moda st; unset OMMD_API_KEY
info 1 "模型名剛好等於 provider id（OMMD_MODEL=moda）時 activeProvider=$(jv .activeProvider)；OMMD_MODEL=$MODEL 時=$(jq -r .activeProvider "$OUT/s1.txt")（FR-221-06 要求 provider id）"

# 2 AC-221-02（未登入）
echo "# AC-221-02"
st; R2=$?; send; P2=$?
HINT=no; grep -q 'ommd auth login' "$OUT/p$n.txt" && HINT=yes; echo "    -p 錯誤訊息含 'ommd auth login'：$HINT"
if [ $R2 -eq 0 ] && [ "$(jv .loggedIn)" = false ] && [ "$(jv .source)" = none ] && [ $P2 -ne 0 ] && [ $HINT = yes ]; then
  ok 2 "未登入：status 正確，-p 失敗並提示 ommd auth login"; else ng 2 "未登入：status rc=$R2 loggedIn=$(jv .loggedIn) source=$(jv .source)；-p rc=$P2；提示 auth login=$HINT"; fi

# 3 AC-221-03（登入生效）
echo "# AC-221-03"
login "$K"; L3=$?
echo "    $STORE：$(stat -c '%a' "$STORE" 2>/dev/null || echo 不存在)，目錄 $(stat -c '%a' "$(dirname "$STORE")" 2>/dev/null || echo 無)；舊路徑 $LEGACY：$([ -e "$LEGACY" ] && echo 存在 || echo 不存在)"
st; send; P3=$?; S3=$STUBLINE
if [ $L3 -eq 0 ] && [ "$(stat -c %a "$STORE" 2>/dev/null)" = 600 ] && [ "$(stat -c %a "$(dirname "$STORE")" 2>/dev/null)" = 700 ] \
   && [ "$(jv .source)" = credential-store ] && [ $P3 -eq 0 ] && grep -q '==K' <<<"$S3"; then
  ok 3 "登入後憑證庫生效，-p 以 K 成功"; else ng 3 "登入 rc=$L3、source=$(jv .source)、-p rc=$P3（stub:${S3:-無請求}）"; fi

OMMD_MODEL=moda st; OMMD_MODEL=moda send; P3M=$?
info 3 "同上但 OMMD_MODEL=moda：status source=$(jv .source)、-p rc=$P3M、stub:{${STUBLINE:-無請求}}"

# 4 AC-221-04（優先順序）
echo "# AC-221-04"
export OMMD_API_KEY="$BAD"; st; SRC4A=$(jv .source); send; P4A=$?; S4A=$STUBLINE; unset OMMD_API_KEY
A4=no; [ $P4A -eq 0 ] && grep -q '==K' <<<"$S4A" && [ "$SRC4A" = credential-store ] && A4=yes
mkdir -p .claude; printf '{"providers":{"moda":{"apiKey":"%s"}}}\n' "$BAD" > .claude/settings.json
st; SRC4B=$(jv .source); send; P4B=$?; S4B=$STUBLINE
B4=no; [ $P4B -ne 0 ] && [[ "$SRC4B" == config:* ]] && grep -q '!=K' <<<"$S4B" && B4=yes
printf '{"model":{"name":"%s","endpoint":"%s","api_key":"%s"}}\n' "$MODEL" "$OMMD_BASE_URL" "$BAD" > .claude/settings.json
echo "    輔助（不計分）：settings 相容鍵 model.api_key=invalid"; st; send; rm -f .claude/settings.json
echo "    (a) source=$SRC4A、-p rc=$P4A stub:{$S4A} → 憑證庫優先=$A4；(b) source=$SRC4B、-p rc=$P4B stub:{$S4B} → 設定檔優先=$B4"
if [ $A4 = yes ] && [ $B4 = yes ]; then ok 4 "憑證庫 > env、設定檔 providers.moda.apiKey > 憑證庫，status source 與實送一致"; else ng 4 "(a)=$A4 (b)=$B4"; fi

# 5 AC-221-05（更新）
echo "# AC-221-05"
login "$BAD"; send; P5A=$?; S5A=$STUBLINE
login "$K"; send; P5B=$?; S5B=$STUBLINE
if [ $P5A -ne 0 ] && grep -q '!=K' <<<"$S5A" && [ $P5B -eq 0 ] && grep -q '==K' <<<"$S5B"; then ok 5 "覆寫生效（無效金鑰送出 → 401；K 再登入 → 200）"; else ng 5 "無效金鑰後 -p rc=$P5A stub:{${S5A:-無請求}}；K 再登入後 -p rc=$P5B stub:{${S5B:-無請求}}"; fi

# 6 AC-221-06（登出失效）
echo "# AC-221-06"; PRE6=$(nmoda)
n=$((n+1)); timeout 30 "$BIN" auth logout </dev/null >"$OUT/o$n.txt" 2>&1; O1=$?; echo "    [logout] rc=$O1 $(mask <"$OUT/o$n.txt" | head -2)"
HASMODA=$(nmoda); echo "    憑證檔 $(cred) moda 筆數：登出前=$PRE6、登出後=$HASMODA（檔案$([ -e "$(cred)" ] && echo 存在 || echo 不存在)）"
st; send; P6=$?
n=$((n+1)); timeout 30 "$BIN" auth logout </dev/null >"$OUT/o$n.txt" 2>&1; O2=$?; echo "    [logout 再次] rc=$O2 $(mask <"$OUT/o$n.txt" | head -2)"
if [ $O1 -eq 0 ] && [ "$PRE6" = 1 ] && [ "$HASMODA" = 0 ] && [ "$(jv .loggedIn)" = false ] && [ $P6 -ne 0 ] && [ $O2 -eq 0 ]; then
  ok 6 "登出後憑證清除且冪等；登入期間 -p 是否可用=$([ $P5B -eq 0 ] && echo 是 || echo "否（-p 本來就失敗，無法證明是登出使它失效）")"; else ng 6 "logout rc=$O1、moda 筆數=$HASMODA、loggedIn=$(jv .loggedIn)、-p rc=$P6、再 logout rc=$O2"; fi

# 8 AC-221-08（取消不殘留）：先在已登入、再在無憑證兩種起始狀態下，TTY 提示時送 Ctrl-C
echo "# AC-221-08"
c8() { local H0 H1 T RC; H0=$(sha256sum "$(cred)" 2>/dev/null | cut -c1-16); H0=${H0:-無檔}
  T=$({ sleep 3; printf '\003'; sleep 3; } | timeout 20 script -qec "timeout --foreground 15 $BIN auth login --provider moda; echo EXIT=\$?" /dev/null 2>&1 | head -20 | tr -d '\r')
  H1=$(sha256sum "$(cred)" 2>/dev/null | cut -c1-16); H1=${H1:-無檔}; RC=$(grep -o 'EXIT=[0-9]*' <<<"$T" | head -1)
  echo "    [$1] TTY 畫面：$(mask <<<"$T" | tr '\n' ' ' | head -c 300)；$RC；憑證檔 前=$H0 後=$H1"
  [ -n "$RC" ] && [ "$RC" != EXIT=0 ] && [ "$H0" = "$H1" ]; }
login "$K" >/dev/null; c8 已登入; C8A=$?
timeout 30 "$BIN" auth logout </dev/null >/dev/null 2>&1; rm -f "$STORE" "$LEGACY"; c8 無憑證; C8B=$?
n=$((n+1)); { sleep 3; printf '%s\r' "$K"; sleep 3; } | timeout 20 script -qec "timeout --foreground 15 $BIN auth login --provider moda; echo EXIT=\$?" /dev/null >"$OUT/t$n.txt" 2>&1
C8C=1; grep -q 'EXIT=0' "$OUT/t$n.txt" && [ "$(nmoda)" = 1 ] && ! grep -qF -- "$K" "$OUT/t$n.txt" && C8C=0
echo "    [對照：同流程改輸入 K] 畫面：$(mask < "$OUT/t$n.txt" | tr -d '\r' | tr '\n' ' ' | head -c 300)；moda 筆數=$(nmoda)；K 回顯次數=$(grep -cF -- "$K" "$OUT/t$n.txt")"
if [ $C8A -eq 0 ] && [ $C8B -eq 0 ] && [ $C8C -eq 0 ]; then ok 8 "Ctrl-C 取消：exit≠0、憑證檔不變／不存在；對照輸入 K 則登入成功且不回顯"; else ng 8 "Ctrl-C 取消不符（0＝符合：已登入=$C8A 無憑證=$C8B 對照=$C8C）"; fi

# 9 AC-221-09（斜線命令）：PTY 互動 ommd；/login 選 moda（Enter＝預設）、貼 K → 同 session 送出成功；/logout → 送出失敗並提示登入
echo "# AC-221-09"
rm -f "$STORE" "$LEGACY"; : > "$ROOT/stub.log"
STEPS=$(jq -nc --arg k "$K" '[{"wait":"[>❯] ","t":25},{"sleep":2},
 {"mark":"LOGIN"},{"send":"/login"},{"sleep":0.5},{"send":"\r"},{"wait":"選擇提供者|provider","t":10,"need":true},{"sleep":0.5},{"send":"\r"},
 {"wait":"API 金鑰","t":10,"need":true},{"sleep":0.5},{"send":$k,"secret":true},{"sleep":0.3},{"send":"\r"},{"wait":"已登入|登入失敗|登入取消","t":10},{"sleep":1},
 {"mark":"SEND1"},{"send":"reply OK"},{"sleep":0.5},{"send":"\r"},{"wait":"STUB-OK|ommd:|error|Error","t":30},{"sleep":2},
 {"mark":"LOGOUT"},{"send":"/logout"},{"sleep":0.5},{"send":"\r"},{"wait":"登出","t":10},{"sleep":1},
 {"mark":"SEND2"},{"send":"reply again"},{"sleep":0.5},{"send":"\r"},{"wait":"auth login|/login|ommd:|error|Error|STUB-OK","t":30},{"sleep":2},
 {"mark":"END"},{"send":"/exit"},{"sleep":0.5},{"send":"\r"},{"sleep":2}]')
STOREAFTERLOGIN="$ROOT/store-after-login"; : > "$STOREAFTERLOGIN"
STEPS="$STEPS" STUBLOG="$ROOT/stub.log" timeout 200 python3 -I "$ROOT/tools/pty.py" 150 "$BIN" > "$OUT/pty9.txt" 2>&1
SCR=$(mask < "$OUT/pty9.txt")
seg() { awk -v a="<<MARK $1>>" -v b="<<MARK $2>>" 'index($0,a){f=1} index($0,b){f=0} f' <<<"$SCR"; }
slog() { awk -v a="MARK $1" -v b="MARK $2" '$0==a{f=1;next} $0==b{f=0} f' "$ROOT/stub.log" | grep -v '^MARK' | tr '\n' ';'; }
LOGIN_SEG=$(seg LOGIN SEND1); SEND1_SEG=$(seg SEND1 LOGOUT); LOGOUT_SEG=$(seg LOGOUT SEND2); SEND2_SEG=$(seg SEND2 END)
ST1=$(slog SEND1 LOGOUT); ST2=$(slog SEND2 END)
echo "    --- /login 段 ---"; grep -v '^\s*$' <<<"$LOGIN_SEG" | grep -E '提供者|金鑰|登入|SEND|WAIT|moda|Unknown' | head -12 | sed 's/^/      /'
echo "    --- 送出 1 段 --- stub:{${ST1:-無請求}}"; grep -E 'STUB-OK|ommd:|WAIT' <<<"$SEND1_SEG" | head -4 | sed 's/^/      /'
echo "    --- /logout 段 ---"; grep -E '登出|SEND|WAIT|Unknown' <<<"$LOGOUT_SEG" | head -6 | sed 's/^/      /'
echo "    --- 送出 2 段 --- stub:{${ST2:-無請求}}"; grep -E 'STUB-OK|ommd:|login|登入|WAIT' <<<"$SEND2_SEG" | head -6 | sed 's/^/      /'
echo "    畫面含明文 K 次數=$(grep -cF -- "$K" "$OUT/pty9.txt")；結束後憑證檔$([ -e "$STORE" ] && echo "存在（moda 筆數 $(jq '[.credentials[]?|select(.provider=="moda")]|length' "$STORE")）" || echo 不存在)"
L9=no; grep -v '^<<' <<<"$LOGIN_SEG" | grep -q "已登入提供者 'moda'" && L9=yes
S9=no; grep -v '^<<' <<<"$SEND1_SEG" | grep -q 'STUB-OK' && grep -q '==K' <<<"$ST1" && S9=yes
O9=no; grep -v '^<<' <<<"$LOGOUT_SEG" | grep -q '已登出' && O9=yes
SEND2_TXT=$(grep -v '^<<' <<<"$SEND2_SEG")   # 去掉驅動器標記行（WAIT 標記本身含 regex 字樣）
F9=no; ! grep -q 'STUB-OK' <<<"$SEND2_TXT" && ! grep -q '==K' <<<"$ST2" && grep -qE 'auth login|/login' <<<"$SEND2_TXT" && F9=yes
E9=$(grep -cF -- "$K" "$OUT/pty9.txt")
if [ $L9 = yes ] && [ $S9 = yes ] && [ $O9 = yes ] && [ $F9 = yes ] && [ "$E9" -eq 0 ]; then ok 9 "/login 後同 session 送出成功（stub ==K）；/logout 後送出失敗並提示登入；K 未回顯"
else ng 9 "/login 成功=$L9、送出成功=$S9、/logout=$O9、登出後失敗且提示登入=$F9、K 回顯次數=$E9"; fi

# 7 AC-221-07（不洩漏）：跑完 AC-01～06（及 08、09）後掃描；登入期間 ps
echo "# AC-221-07"
mkfifo "$ROOT/fifo"
( timeout 30 "$BIN" auth login --provider moda <"$ROOT/fifo" >"$OUT/l-ps.txt" 2>&1 ) & LP=$!
exec 7>"$ROOT/fifo"; sleep 1.5; ps -eo args > "$ROOT/ps.txt"; printf '%s\n' "$K" >&7; exec 7>&-; wait $LP
PSN=$(grep -c 'auth login' "$ROOT/ps.txt"); PSK=$(grep -cF -- "$K" "$ROOT/ps.txt")
export OMMD_API_KEY="$K"; timeout 30 "$BIN" auth status --text </dev/null >"$OUT/status-text.txt" 2>&1; unset OMMD_API_KEY
timeout 30 "$BIN" auth status --text </dev/null >>"$OUT/status-text.txt" 2>&1
HKF=$(rg -l -uuu -F -- "$K" "$HOME" 2>/dev/null | grep -vxF "$(cred)"); HK=$(grep -c . <<<"$HKF")
CK=$(grep -cF -- "$K" "$(cred)" 2>/dev/null)   # 對照：掃描方式找得到 K（憑證檔內必有）
OK7=$(rg -l -uuu -F -- "$K" "$OUT" 2>/dev/null | wc -l)
SK=$(grep -cF -- "$K" "$ROOT/stub.log")
echo "    ps 擷取含 'auth login' 行數=$PSN、含 K=$PSK；HOME（除憑證檔 $(cred)）含 K 檔數=$HK ${HKF:-}；對照：憑證檔含 K 行數=${CK:-0}；輸出擷取檔含 K 檔數=$OK7（共 $(ls "$OUT" | wc -l) 檔，含 status --text、PTY 畫面）；stub log 含 K=$SK"
echo "    status --text：$(mask < "$OUT/status-text.txt" | tr '\n' ' ' | head -c 300)"
if [ "$PSN" -ge 1 ] && [ "${CK:-0}" -ge 1 ] && [ "$PSK" -eq 0 ] && [ "$HK" -eq 0 ] && [ "$OK7" -eq 0 ]; then ok 7 "K 未出現在 ps、HOME（除憑證檔）、輸出、status --text"; else ng 7 "K 洩漏、ps 未擷取到登入行程、或憑證檔對照不成立"; fi

# 輔助（不計分；PM Redo 第 2 項）：舊 ~/.moda/auth.json 相容遷移
echo "# 輔助：舊憑證庫遷移"
timeout 30 "$BIN" auth logout </dev/null >/dev/null 2>&1; login "$K" >/dev/null
mkdir -p "$HOME/.moda"; chmod 700 "$HOME/.moda"; [ -e "$STORE" ] && mv "$STORE" "$LEGACY"
st; send; PM2=$?
info M "舊檔遷移：auth status source=$(jv .source)、-p rc=$PM2；遷移後新檔 $(stat -c %a "$STORE" 2>/dev/null || echo 不存在)、舊檔$([ -e "$LEGACY" ] && echo 仍在 || echo 已移除)"
timeout 30 "$BIN" auth logout </dev/null >/dev/null 2>&1; rm -f "$STORE" "$LEGACY"
exit $fail
