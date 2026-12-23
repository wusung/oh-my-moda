#!/usr/bin/env bash
# 驗收腳本 SA-064（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-064-auth-command.md，AC-064-01～05）。
# 用法：bash <本檔> <沙盒路徑，例 /home/ubuntu/Workspace/ommd-sandbox/<時間戳>> <執行檔名，例 ommd>
#       SA064_ONLY=5b-6 bash <本檔> <沙盒> <執行檔>   → 只跑 5b-6（預設 5 分鐘逾時，約 5 分鐘，請在背景單獨執行）；不設時跑其餘全部，5b-6 印 SKIP。
# 範圍：只驗 auth status／login／logout 與憑證檔；「登入後模型請求可用」屬 SA-221，不在本單。
# 安全：一律沙盒假 HOME（$SB/home）；開頭 unset OMMD_*/MODA_*/ANTHROPIC_* 憑證環境變數；
#       K＝每次執行隨機產生的測試金鑰（不讀任何真實金鑰）；OMMD_BASE_URL 指向 127.0.0.1 stub（只記錄請求數，用來證明 auth 指令不發網路請求）。
#       每個 ommd 呼叫：timeout 60 "$BIN" … </dev/null 2>&1 | head -200（login 以 printf 餵 stdin 取代 </dev/null）。
# 憑證檔路徑：2026-12-20 v0.9.0-rc.2 重驗起依 SA-221 Redo 改 $HOME/.ommd/.credentials.json（舊 $HOME/.moda/auth.json 只檢查不得產生）。
# 隔離 HOME：$SB/SA-064-home（INCIDENT-claude-json-purge）；unset 擴及 CLAUDE_CODE_*。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; fail=0; ONLY=${SA064_ONLY:-}
case "$ONLY" in ""|5b-6) ;; *) echo "SA064_ONLY 只接受 5b-6"; exit 2;; esac
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }

mkdir -p "$SB" || exit 2; SB=$(cd "$SB" && pwd -P)
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Z0-9_]*\)=.*/\1/p'); do unset "$v"; done
# 版本閘：印出受測執行檔完整路徑與版本；設 QA_EXPECT_VER（例 0.9.0-rc.5）時版本不符即停止
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
[ -z "${QA_EXPECT_VER:-}" ] || python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/ommd_version.py check "$QA_EXPECT_VER" <<<"$VER" || { echo "版本不符：預期 $QA_EXPECT_VER，停止"; exit 2; }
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
timeout 480 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/stub.log" & SP=$!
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

if [ -z "$ONLY" ]; then   # ---- #1～#5（SA064_ONLY=5b-6 時略過）----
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
  ok 5 "取消（空輸入／EOF）exit≠0（$C5A/$C5B）、錯誤訊息明確、無憑證檔殘留（逾時路徑見 5b-6）"
else ng 5 "rc 空行=$C5A EOF=$C5B；明確訊息 $CLEAR5/2；殘留 $F5A/$F5B；HOME 檔案：${LEFT:-無}"; fi

fi   # ---- #1～#5 結束 ----

# (5b) TTY 取消：每列一個全新的假 HOME（$ROOT/5b/<列>/home）。
#   PTY 為控制終端、直接執行執行檔（不包 timeout，避免 SIGINT 被轉送成兩次）；驅動器自己限時：^C（或 Enter）後 10 秒、5b-6 為 360 秒，超過即強制結束並記 FAIL。
#   ^C 之後不補送 Enter；5b-3 的文字與 Enter 是測試內容本身。
#   畫面判定範圍＝行程結束前的輸出。結束後才送達的文字由終端機（已還原回顯）自行回顯，與執行檔無關，只在明細註明。
cat > "$ROOT/tty5b.py" <<'PY2'
import fcntl, hashlib, json, os, pty, re, secrets, select, signal, stat, struct, subprocess, sys, termios, time
binp, root, cid = sys.argv[1], sys.argv[2], sys.argv[3]
CANCEL = "登入取消（Ctrl-C），未儲存任何憑證"
bad = False

def report(cid, errs, good, detail):
    global bad
    print(f"    [{cid}] {detail}")
    print(f"PASS {cid} {good}" if not errs else f"FAIL {cid} " + "；".join(errs), flush=True)
    bad = bad or bool(errs)

class Case:
    def __init__(self, name):
        self.dir = os.path.join(root, "5b", name)
        self.home, self.proj, self.tmp = (os.path.join(self.dir, d) for d in ("home", "proj", "tmp"))
        for d in (self.home, self.proj, self.tmp): os.makedirs(d)
        self.env = dict(os.environ, HOME=self.home, TMPDIR=self.tmp)
        self.store = os.path.join(self.home, ".ommd/.credentials.json")
        self.legacy = os.path.join(self.home, ".moda/auth.json")
    def cred(self):
        return [p for p in (self.store, self.legacy) if os.path.lexists(p)]
    def snap(self):
        with open(self.store, "rb") as f: return hashlib.sha256(f.read()).hexdigest(), os.stat(self.store).st_mtime_ns, os.stat(self.store).st_mode
    def files_with(self, text):
        hit = []
        for d, _, fs in os.walk(self.dir):
            for f in fs:
                p = os.path.join(d, f)
                if stat.S_ISREG(os.lstat(p).st_mode) and text.encode() in open(p, "rb").read(): hit.append(os.path.relpath(p, self.dir))
        return hit
    def login(self, steps, limit=10):
        """steps：提示出現且回顯關閉後依序送出的 (間隔秒數, 位元組)。limit：送出第一個 ^C 或 Enter 後（無輸入時為提示後）的等待上限。"""
        m, s = pty.openpty(); fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
        echo = lambda: bool(termios.tcgetattr(s)[3] & termios.ECHO)
        def pre():
            for sg in (signal.SIGINT, signal.SIGQUIT, signal.SIGTERM, signal.SIGHUP): signal.signal(sg, signal.SIG_DFL)
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)
        r = dict(echo_before=echo(), prompt=False, echo_prompt=None, killed=False, late=[], ms=None, truncated=False)
        p = subprocess.Popen([binp, "auth", "login", "--provider", "moda"], stdin=s, stdout=s, stderr=s, start_new_session=True, preexec_fn=pre, env=self.env, cwd=self.proj)
        buf = b""
        def pump(wait):
            nonlocal buf
            if select.select([m], [], [], wait)[0]:
                d = os.read(m, 4096)
                if len(buf) < 1 << 18: buf += d
                else: r["truncated"] = True
                if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
                return True
            return False
        t = time.monotonic()
        while time.monotonic() - t < 10 and p.poll() is None:
            pump(0.05)
            if "Ctrl-C 取消".encode() in buf and not echo(): break
        r["prompt"] = "Ctrl-C 取消".encode() in buf
        q = time.monotonic() + 0.5
        while time.monotonic() < q: pump(0.05)
        r["echo_prompt"] = echo(); pos = len(buf)
        t0 = time.monotonic(); start = None if steps else t0
        due, todo, end = t0, list(steps), None
        if todo: due = t0 + todo[0][0]
        while True:
            busy = pump(0.01)
            now = time.monotonic()
            if end is None and p.poll() is not None:
                while pump(0.05): pass
                end = len(buf); r["ms"] = round((now - (start or t0)) * 1000); r["echo_after"] = echo()
            if todo and now >= due:
                data = todo.pop(0)[1]
                if end is not None: r["late"].append(len(data))
                os.write(m, data)
                if start is None and (b"\x03" in data or b"\n" in data or b"\r" in data): start = now
                if todo: due = now + todo[0][0]
                continue
            if end is not None and not todo and not busy: break
            if end is None and start is not None and not todo and now - start > limit:
                r["killed"] = True; p.kill(); p.wait()
        r["rc"] = p.returncode
        self.screen = buf[:end].decode("utf-8", "replace")
        self.after = " ".join(buf[pos:end].decode("utf-8", "replace").split())
        os.close(m); os.close(s)
        self.r = r
        return r

def show(c):
    r = c.r
    late = f"；行程結束後才送達的輸入 {r['late']} 位元組" if r["late"] else ""
    return f"rc={r['rc']} 耗時={r['ms']}ms 強制結束={r['killed']} 回顯 前={r['echo_before']} 提示時={r['echo_prompt']} 後={r['echo_after']} 送出後輸出：{c.after or '（無）'}；憑證檔={len(c.cred())}{late}"

def common(c):
    r, e = c.r, []
    if not r["prompt"]: e.append("沒有出現金鑰輸入提示")
    if not r["echo_before"]: e.append("起始狀態回顯未開啟（測試環境異常）")
    if r["echo_prompt"] is not False: e.append("輸入金鑰時回顯未關閉")
    if r["killed"]: e.append("時限內沒有結束，由驅動器強制結束")
    if r["echo_after"] is not True: e.append("結束後回顯未還原")
    if r["truncated"]: e.append("輸出超過 256 KiB")
    return e

def cancelled(c, texts=(), before=None):
    e = common(c)
    if c.r["rc"] != 130: e.append(f"結束碼 {c.r['rc']}（預期 130）")
    if CANCEL not in c.after: e.append("^C 後沒有取消訊息")
    if before is None:
        if c.cred(): e.append("留下憑證檔")
    elif c.cred() != [c.store] or c.snap() != before: e.append("原憑證檔有變動")
    for x in texts:
        if x in c.screen: e.append("輸入的文字出現在畫面")
        h = c.files_with(x)
        if h: e.append("輸入的文字寫入檔案：" + "、".join(h))
    return e

word = lambda tag: f"sa064{tag}{secrets.token_hex(12)}"
OKMSG = "一次 ^C 即結束：rc=130、有取消訊息、回顯已還原、沒有新憑證"

if cid == "5b-6":
    c = Case("5b-6"); c.login([], limit=360); e = common(c)
    if c.r["rc"] == 0 or c.r["rc"] < 0: e.append(f"結束碼 {c.r['rc']}（預期非 0 且自行結束）")
    if not 290_000 <= c.r["ms"] <= 330_000: e.append(f"耗時 {c.r['ms']}ms（預期約 5 分鐘，290～330 秒）")
    if "逾時" not in c.after: e.append("沒有逾時訊息")
    if c.cred(): e.append("留下憑證檔")
    report("5b-6", e, f"不輸入：{c.r['ms'] / 1000:.1f} 秒後逾時結束，rc={c.r['rc']}、有逾時訊息、回顯已還原、無憑證檔", show(c))

elif cid == "5b-1":
    c = Case("5b-1"); c.login([(0, b"\x03")])
    report("5b-1", cancelled(c), "只送 ^C：" + OKMSG, show(c))

elif cid == "5b-2":
    c = Case("5b-2"); w = word("part"); c.login([(0, w.encode()), (0.5, b"\x03")])
    report("5b-2", cancelled(c, [w]), "先輸入部分文字再送 ^C：" + OKMSG + "，文字未出現在畫面或檔案", show(c))

elif cid == "5b-3":
    errs, det = [], []
    for label, name in (("同一次寫入", "5b-3-same"), ("間隔 0.2 秒", "5b-3-gap")):
        c = Case(name); w = word("late"); tail = w.encode() + b"\r"
        c.login([(0, b"\x03" + tail)] if name.endswith("same") else [(0, b"\x03"), (0.2, tail)])
        errs += [f"{label}：{x}" for x in cancelled(c, [w])]; det.append(f"{label}：{show(c)}")
    report("5b-3", errs, "^C 後再送文字與 Enter（同一次寫入、間隔 0.2 秒）：" + OKMSG + "，文字未存成憑證", " ｜ ".join(det))

elif cid == "5b-4":
    c = Case("5b-4"); old = word("old")
    p = subprocess.run([binp, "auth", "login", "--provider", "moda", "--email", "old@example.invalid"], input=old + "\n", text=True, capture_output=True, timeout=60, env=c.env, cwd=c.proj)
    if p.returncode or not os.path.exists(c.store) or old not in open(c.store).read():
        report("5b-4", [f"前置登入失敗（rc={p.returncode}），無法測試"], "", "前置登入")
    else:
        before = c.snap(); c.login([(0, b"\x03")])
        e = cancelled(c, before=before)
        if old in c.screen: e.append("原金鑰出現在畫面")
        report("5b-4", e, "已有憑證時重新登入再送 ^C：rc=130、有取消訊息、回顯已還原，原憑證檔雜湊／修改時間／權限不變", show(c) + f"；原憑證檔 sha256 前={before[0][:12]} 後={c.snap()[0][:12] if os.path.exists(c.store) else '無檔'}")

elif cid == "5b-5":
    c = Case("5b-5"); w = word("key"); c.login([(0, w.encode() + b"\r")]); e = common(c)
    mode = oct(stat.S_IMODE(os.stat(c.store).st_mode))[2:] if os.path.exists(c.store) else "無檔"
    if c.r["rc"] != 0: e.append(f"結束碼 {c.r['rc']}（預期 0）")
    if mode != "600": e.append(f"憑證檔權限 {mode}（預期 600）")
    if w in c.screen: e.append("金鑰出現在畫面")
    if c.files_with(w) != ["home/.ommd/.credentials.json"]: e.append(f"含金鑰的檔案不是只有憑證檔：{c.files_with(w)}")
    q = subprocess.run([binp, "auth", "status", "--json"], stdin=subprocess.DEVNULL, text=True, capture_output=True, timeout=60, env=c.env, cwd=c.proj)
    try: logged = json.loads(q.stdout).get("loggedIn")
    except ValueError: logged = "非 JSON"
    if logged is not True: e.append(f"登入後 status loggedIn={logged}")
    report("5b-5", e, "對照：輸入假金鑰與 Enter → rc=0、憑證檔 600、loggedIn=true、金鑰未出現在畫面", show(c) + f"；權限={mode} loggedIn={logged}")
sys.exit(bad)
PY2
echo "# AC-064-05（TTY）5b"
# 各列互不相依，同時執行（xargs -P，不用 &：背景工作會繼承「忽略 SIGINT」）；輸出各存一檔，再依序印出。
if [ -n "$ONLY" ]; then LIM=400; IDS=5b-6; else LIM=60; IDS="5b-1 5b-2 5b-3 5b-4 5b-5"; echo "SKIP 5b-6 逾時約 5 分鐘，另以 SA064_ONLY=5b-6 單獨執行"; fi
printf '%s\n' $IDS | xargs -P 5 -I{} sh -c 'timeout "$1" python3 -I "$2/tty5b.py" "$3" "$2" "$4" >"$2/$4.txt" 2>"$2/$4.err"' _ "$LIM" "$ROOT" "$(command -v "$BIN")" {}
for id in $IDS; do
  cat "$ROOT/$id.txt"
  if grep -q "^FAIL $id " "$ROOT/$id.txt"; then fail=1
  elif ! grep -q "^PASS $id " "$ROOT/$id.txt"; then ng "$id" "驅動器異常，沒有判定結果：$(tail -3 "$ROOT/$id.err" | tr '\n' ' ')"; fi
done

# ===== NFR-064-01 附帶：auth 指令全程無網路請求 =====
REQS=$(wc -l <"$ROOT/stub.log"); echo "# 附帶：stub 收到請求數=$REQS（auth status/login/logout 全程）"

clear_store
exit $fail
