#!/usr/bin/env bash
# 驗收腳本 SA-074（--run：agentic loop 互動模式）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 依據 REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-016-run.md（AC-016-01、AC-016-02）
# rc.11 重驗（部署 cfb2fef21；交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/RC11-reverify-qa.md）。舊版只看 exit／--help 的判法不再沿用。
# 做法：127.0.0.1 stub（Anthropic Messages API，JSON／SSE 皆支援；回覆「STUB-ECHO[<最後 user 文字>]」，存每個請求 body）＋隨機假金鑰；
#       互動情境以 PTY 驅動（160x40、回應 \x1b[6n、ommd 以 timeout 包住、輸出上限 1MB）；HOME＝沙盒假 HOME。
# rc.15 重驗（v0.8.0 並行槽 ce675cd8a；交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/RC15-accept-qa.md）：FR-016-03 由 INFO 改為判定（PM rc.11 裁決併入 Redo）。
# 注意：`-r` 已屬 `--resume`，REQ 中的 `-r` 記為疑點不判（只 INFO）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
export OMMD_MODEL=moda   # D-064 後未設模型不送請求；stub /v1/models 回 moda
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }

ROOT="$SB/acc-sa074-$(date +%Y%m%d-%H%M%S)-$$"; mkdir -p "$ROOT/home/.ommd" "$ROOT/proj" "$ROOT/req" "$ROOT/tools" "$ROOT/out" || exit 2
export HOME="$ROOT/home"; cd "$ROOT/proj" || exit 2
echo '{}' > "$HOME/.ommd/settings.json"
export OMMD_API_KEY="sa074-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
OUT="$ROOT/out"

cat > "$ROOT/tools/stub.py" <<'PY'
import json, os, sys, http.server, itertools
PORTF, REQD = sys.argv[1], sys.argv[2]
cnt = itertools.count(1)
def last_user_text(req):
    for m in reversed(req.get("messages") or []):
        if m.get("role") != "user": continue
        c = m.get("content")
        if isinstance(c, str): return c
        if isinstance(c, list):
            t = "".join(b.get("text", "") for b in c if isinstance(b, dict) and b.get("type") == "text")
            if t: return t
    return ""
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self._json(200, {"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        n = next(cnt)
        with open(os.path.join(REQD, "%03d.json" % n), "wb") as f: f.write(body)
        try: req = json.loads(body or b"{}")
        except Exception: req = {}
        model = req.get("model", "moda")
        txt = "STUB-ECHO[%s]" % last_user_text(req).strip()[-80:]
        if not req.get("stream"):
            return self._json(200, {"id": "msg_stub", "type": "message", "role": "assistant", "model": model,
                                    "content": [{"type": "text", "text": txt}], "stop_reason": "end_turn", "stop_sequence": None,
                                    "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        ev = [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
              ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
              ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": txt}}),
              ("content_block_stop", {"type": "content_block_stop", "index": 0}),
              ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
              ("message_stop", {"type": "message_stop"})]
        for e, d in ev:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

# PTY 驅動（rc.15 起設控制終端，Ctrl+C 走真 SIGINT）：STEPS JSON（send／wait regex／sleep／mark），終端 160x40，回應 CPR 查詢；輸出去 ANSI；末行 <<RC n>>（n=None 表示被驅動器結束）
cat > "$ROOT/tools/pty.py" <<'PY'
import fcntl, json, os, pty, re, select, struct, subprocess, sys, termios, time
tmo, argv = sys.argv[1], sys.argv[2:]
m, s = pty.openpty()
fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
env = dict(os.environ, TERM="xterm-256color", COLUMNS="160", LINES="40")
# PTY 設為子程序的控制終端（TIOCSCTTY），^C 才會由終端產生 SIGINT；不經 timeout 包裝（timeout 會再轉送 SIGINT），改由本驅動器逾時結束
def ctty(): fcntl.ioctl(0, termios.TIOCSCTTY, 0)
p = subprocess.Popen(argv, stdin=s, stdout=s, stderr=s, close_fds=True, env=env, start_new_session=True, preexec_fn=ctty)
DEADLINE = time.time() + float(tmo)
os.close(s); fcntl.fcntl(m, fcntl.F_SETFL, os.O_NONBLOCK)
out = bytearray(); CAP = 1 << 20; t0 = time.time()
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
        if time.time() > DEADLINE:
            try: os.killpg(p.pid, 9)
            except Exception: pass
            return False
    return True
def clean(b): return re.sub(r"\x1b\[[0-9;?<>=]*[A-Za-z~]|\x1b\][^\x07\x1b]*(\x07|\x1b\\)|\x1b[()][A-Z0-9]|\x1b[=>78]", "", b.decode("utf-8", "replace"))
for st in json.loads(os.environ["STEPS"]):
    if "send" in st:
        try: os.write(m, st["send"].encode())
        except OSError: pass
        out.extend(("\n<<SEND %r>>\n" % st["send"]).encode())
    elif "sleep" in st: pump(st["sleep"])
    elif "mark" in st: out.extend(("\n<<MARK %s alive=%s>>\n" % (st["mark"], p.poll() is None)).encode())
    elif "waitexit" in st:
        end = time.time() + st["waitexit"]
        while time.time() < end and p.poll() is None: pump(0.3)
        out.extend(("\n<<EXITED %s t=%.1fs>>\n" % (p.poll() is not None, time.time() - t0)).encode())
    elif "wait" in st:
        start = len(out); end = time.time() + st.get("t", 10); hit = False
        while time.time() < end:
            alive = pump(0.3)
            if re.search(st["wait"], clean(bytes(out[start:]))): hit = True; break
            if not alive: break
        out.extend(("\n<<WAIT %r %s t=%.1fs>>\n" % (st["wait"], "HIT" if hit else "MISS", time.time() - t0)).encode())
pump(1)
rc = p.poll()
if rc is None:
    try: os.killpg(p.pid, 15); p.wait(timeout=5)
    except Exception:
        try: os.killpg(p.pid, 9)
        except Exception: pass
sys.stdout.write(clean(bytes(out[:CAP]))); print("\n<<RC %s>>" % rc)
PY

timeout 600 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$ROOT/req" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；假 HOME=$HOME；cwd=$PWD；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"
echo "  --help 中 --run 說明：$(timeout 60 "$BIN" --help </dev/null 2>&1 | head -200 | grep -A1 -- '^ *--run$' | tail -1 | sed 's/^ *//')"

# pty <tag> <steps JSON> [ommd 參數…]：cwd=$ROOT/proj，畫面存 $OUT/<tag>.txt
pty() { local tag=$1 st=$2; shift 2; rm -f "$ROOT/req"/*.json
  STEPS="$st" timeout 150 python3 -I "$ROOT/tools/pty.py" 90 "$BIN" "$@" | head -c 1000000 > "$OUT/$tag.txt"
  PRC=$(sed -n 's/^<<RC \(.*\)>>$/\1/p' "$OUT/$tag.txt" | tail -1); NREQ=$(ls "$ROOT/req" | wc -l)
  FIRST_USER=$( [ "$NREQ" -gt 0 ] && jq -r '[.messages[]|select(.role=="user")|.content|if type=="string" then . else ([.[]?|(.text? // empty)]|join("")) end]|first' "$(ls "$ROOT/req"/*.json | head -1)" 2>/dev/null | tail -c 80 | tr '\n' ' ')
  echo "    [$tag] RC=$PRC 請求數=$NREQ 第 1 請求首則 user 文字尾段=「$FIRST_USER」"; }
seg() { awk -v a="$2" -v b="$3" 'index($0,a){f=1;next} index($0,b){f=0} f' "$OUT/$1.txt"; }   # 取 mark a 與 b 之間的畫面
tailtxt() { grep -v '^\s*$' "$OUT/$1.txt" | grep -v '^<<' | tail -"$2" | cut -c1-160 | sed 's/^/      | /'; }

# ---------- AC-016-01 ----------
# 執行 `ommd --run --print "test"`：系統立即進入互動模式、顯示提示符；輸入 exit 後回傳 test、退出碼 0。
# 「回傳 test」判法：以 stub 驗行為——初始 prompt「test」須被執行（stub 收到 user 文字 test，畫面出現 STUB-ECHO[test]），
# 或輸入 exit 後的輸出段含 test。畫面上僅「> test」這行輸入回顯不算回傳。
# 對照組 1c：同一 stub 下不帶 --run 的互動 `ommd "test"`，證明互動路徑會把初始 prompt 送模型。
STEPS1='[{"wait":"[>❯] ","t":30},{"sleep":8},{"mark":"A"},{"send":"exit"},{"sleep":0.5},{"send":"\r"},{"mark":"B"},{"waitexit":20},{"mark":"C"}]'
pty ac1 "$STEPS1" --run --print "test"; RC1=$PRC; NREQ1=$NREQ; FU1=$FIRST_USER
WAIT1=$(grep -o "<<WAIT '[^']*> *[^']*' [A-Z]* t=[0-9.]*s>>" "$OUT/ac1.txt" | head -1)
EXITED1=$(grep -o '<<EXITED [A-Za-z]* t=[0-9.]*s>>' "$OUT/ac1.txt" | head -1)
echo "    [ac1] 提示符：$WAIT1；exit 後：$EXITED1"
echo "    [ac1] 畫面末 10 行（已去框線）："; grep -v '^\s*$' "$OUT/ac1.txt" | grep -v '^<<' | grep -v '[─│╭╰]' | tail -10 | cut -c1-160 | sed 's/^/      | /'
PROMPT_OK=0; grep -q "<<WAIT '[^']*>[^']*' HIT" "$OUT/ac1.txt" && PROMPT_OK=1
ALIVE_AT_A=0; grep -q '<<MARK A alive=True>>' "$OUT/ac1.txt" && ALIVE_AT_A=1
AFTER_EXIT=$(seg ac1 '<<MARK B' '<<MARK C' | grep -v '^\s*$' | grep -v '^<<' | head -20)
TEST_AFTER=0; grep -q 'test' <<<"$AFTER_EXIT" && TEST_AFTER=1
ECHO1=0; grep -q 'STUB-ECHO\[test\]' "$OUT/ac1.txt" && ECHO1=1
info 1a "互動模式：提示符出現=$([ $PROMPT_OK = 1 ] && echo 是 || echo 否)（$WAIT1）；送 exit 前（等 8 秒）程序仍存活=$([ $ALIVE_AT_A = 1 ] && echo 是 || echo 否)；輸入 exit 後 $EXITED1 退出碼=$RC1"
info 1b "回傳 test：stub 收到請求數=$NREQ1（首則 user 文字「$FU1」）；畫面含 STUB-ECHO[test]=$([ $ECHO1 = 1 ] && echo 是 || echo 否)；exit 後輸出段含 test=$([ $TEST_AFTER = 1 ] && echo 是 || echo 否)；exit 後輸出段原文：「$(tr '\n' ' ' <<<"$AFTER_EXIT" | cut -c1-160)」"
pty ac1c '[{"wait":"[>❯] ","t":30},{"sleep":8},{"send":"/exit"},{"sleep":0.5},{"send":"\r"},{"waitexit":20}]' "test"
info 1c "對照（非 AC）：互動 \`ommd \"test\"\`（無 --run）stub 請求數=$NREQ 首則 user「$FIRST_USER」畫面含 STUB-ECHO[test]=$(grep -q 'STUB-ECHO\[test\]' "$OUT/ac1c.txt" && echo 是 || echo 否) RC=$PRC"
if [ $PROMPT_OK = 1 ] && [ $ALIVE_AT_A = 1 ] && [ "$RC1" = 0 ] && { [ $ECHO1 = 1 ] || [ $TEST_AFTER = 1 ]; }; then
  ok 1 "AC-016-01：--run --print test 進入互動模式並顯示提示符，輸入 exit 後回傳 test（STUB-ECHO[test]=$ECHO1／exit 後含 test=$TEST_AFTER），退出碼 $RC1"
else
  ng 1 "AC-016-01：提示符=$PROMPT_OK 存活=$ALIVE_AT_A 退出碼=$RC1 符合；但未回傳 test——初始 prompt 未送模型（stub 請求數 $NREQ1、無 STUB-ECHO[test]），exit 後輸出段不含 test"
fi

# ---------- AC-016-02 ----------
# 未提供 --run：不進入互動模式，直接執行單一指令並退出。
# 2a 非 TTY（stdin=/dev/null）
timeout 60 "$BIN" --print "test" </dev/null 2>&1 | head -200 > "$OUT/ac2a.txt"; RC2A=${PIPESTATUS[0]}
echo "    [ac2a] rc=$RC2A 輸出：$(head -3 "$OUT/ac2a.txt" | cut -c1-160 | tr '\n' ' ')"
# 2b TTY（PTY；不送任何輸入，只等程序自行結束）—— 驗證即使 stdin 為終端也不進入互動模式
pty ac2b '[{"waitexit":30}]' --print "test"
EXITED2=$(grep -o '<<EXITED [A-Za-z]* t=[0-9.]*s>>' "$OUT/ac2b.txt" | head -1)
echo "    [ac2b] $EXITED2；互動橫幅（Type /help）出現：$(grep -q 'Type /help' "$OUT/ac2b.txt" && echo 是 || echo 否)；畫面末 5 行："; tailtxt ac2b 5
if [ "$RC2A" = 0 ] && grep -q 'STUB-ECHO\[test\]' "$OUT/ac2a.txt" && grep -q '<<EXITED True' "$OUT/ac2b.txt" && [ "$PRC" = 0 ] && ! grep -q 'Type /help' "$OUT/ac2b.txt" \
   && grep -v '^<<' "$OUT/ac2b.txt" | grep -q 'STUB-ECHO\[test\]'; then
  ok 2 "AC-016-02：無 --run 時 -p 直接執行並退出（非 TTY rc=$RC2A；PTY 下未送輸入即自行結束 $EXITED2 RC=$PRC；輸出 STUB-ECHO[test]）"
else
  ng 2 "AC-016-02：非 TTY rc=$RC2A；PTY $EXITED2 RC=$PRC；輸出未見 STUB-ECHO[test] 或未自行退出"
fi

# ---------- INFO（非 AC，不影響判定）----------
# I1：`-r` 已屬 --resume（REQ 寫 `-r, --run`，記疑點不判）
timeout 30 "$BIN" -r --print "test" </dev/null 2>&1 | head -200 > "$OUT/i1.txt"; RCI1=${PIPESTATUS[0]}
info 3 "疑點：\`ommd -r --print test\`（-r=--resume）rc=$RCI1 輸出：$(head -2 "$OUT/i1.txt" | cut -c1-160 | tr '\n' ' ')"
# ---------- 4 FR-016-03（PM rc.11 裁決併入 Redo）----------
# 互動中 Ctrl+C 不退出、回到提示列（第一次提示；之後輸入仍送模型）；第二次 Ctrl+C 正常結束 rc 0。
pty fr3 '[{"wait":"[>❯] ","t":30},{"sleep":2},{"send":"\u0003"},{"sleep":3},{"mark":"A"},{"send":"afterctrlc"},{"sleep":0.5},{"send":"\r"},{"wait":"STUB-ECHO\\[afterctrlc\\]","t":20},{"sleep":2},{"mark":"B"},{"send":"\u0003"},{"wait":"again","t":5},{"send":"\u0003"},{"waitexit":15}]' --run
FIRST=$(awk 'index($0,"<<MARK A"){exit} f; index($0,"<<SEND"){f=1}' "$OUT/fr3.txt" | grep -v '^<<' | grep -v '^\s*$' | grep -v '[─│╭╰]' | tail -3 | cut -c1-120 | tr '\n' '|')
ALIVE_A=0; grep -q '<<MARK A alive=True>>' "$OUT/fr3.txt" && ALIVE_A=1
ECHO4=0; grep -q 'STUB-ECHO\[afterctrlc\]' "$OUT/fr3.txt" && ECHO4=1
ALIVE_B=0; grep -q '<<MARK B alive=True>>' "$OUT/fr3.txt" && ALIVE_B=1
EXIT4=$(grep -o '<<EXITED [A-Za-z]* t=[0-9.]*s>>' "$OUT/fr3.txt" | tail -1)
echo "    [fr3] 第一次 Ctrl+C 後畫面：「$FIRST」；3 秒後存活=$ALIVE_A；之後輸入 afterctrlc 送模型（STUB-ECHO[afterctrlc]）=$ECHO4；第二輪 Ctrl+C 前存活=$ALIVE_B；再按兩次 Ctrl+C：$EXIT4 RC=$PRC"
if [ $ALIVE_A = 1 ] && [ $ECHO4 = 1 ] && [ $ALIVE_B = 1 ] && grep -q '<<EXITED True' <<<"$EXIT4" && [ "$PRC" = 0 ]; then
  ok 4 "FR-016-03：--run 提示列 Ctrl+C 不退出、回到提示列（後續輸入 afterctrlc 照常送模型），連按第二次 Ctrl+C 正常結束 rc 0"
else ng 4 "FR-016-03：第一次 Ctrl+C 後存活=$ALIVE_A、回提示列後輸入送模型=$ECHO4；結束 $EXIT4 RC=$PRC"; tailtxt fr3 15; fi
# I3：--run 且 stdin 非 TTY（EOF）
rm -f "$ROOT/req"/*.json; timeout 30 "$BIN" --run --print "test" </dev/null 2>&1 | head -200 > "$OUT/i3.txt"; RCI3=${PIPESTATUS[0]}
info 5 "--run --print test 且 stdin=/dev/null：rc=$RCI3 stub 請求數=$(ls "$ROOT/req" | wc -l) 輸出：$(head -3 "$OUT/i3.txt" | cut -c1-160 | tr '\n' ' ')"

echo "  產物：$ROOT"
exit $fail
