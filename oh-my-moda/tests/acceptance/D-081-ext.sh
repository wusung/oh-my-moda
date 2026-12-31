#!/usr/bin/env bash
# 驗收腳本 D-081-ext（D-081 補測，PM 2026-12-24 後續擴充範圍；僅記錄，不判定）。
# REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-081-usage-command.md（FR-081-04、AC-081-03）；backlog D-081 2026-12-20 擴充範圍。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱驗法：
#   127.0.0.1 stub：POST 每次回 usage＝USAGEF「input output」（1500 300）；GET /usage 依 MODEF 回 200（five_hour 42%）或 429。
#   X1 statusLine stdin payload（PTY 互動、兩輪）：cost.total_cost_usd／cost.total_api_duration_ms 與 ommd usage 花費比對。
#   X2 -p --output-format stream-json（單次執行）：result.total_cost_usd 不乘 1.1，ommd usage 約為其 1.1 倍（REQ-034 FR-034-02）。
#   X3 快照時限記錄（只記錄實際行為，不作 FAIL 依據）：快照 25 分鐘前、無快照、快照 40 分鐘前。
#   本腳本的 ok／ng 反映「X1 與 ommd usage 一致、X2 符合 REQ-034」；X3 一律 INFO。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114
export HOME="$SB/D-081-ext-home"; mkdir -p "$HOME"
ROOT="$SB/acc-d081x-$(date +%H%M%S)-$$"; mkdir -p "$ROOT/proj" "$ROOT/sl" || exit 2
export OMMD_SESSIONS_DIR="$ROOT/sessions"; mkdir -p "$OMMD_SESSIONS_DIR"
export OMMD_API_KEY="d081x-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=claude-sonnet-4.5
MODEF="$ROOT/usage-mode"; echo 200 > "$MODEF"
USAGEF="$ROOT/endpoint-usage"; echo "1500 300" > "$USAGEF"
LOG="$ROOT/stub.log"; : > "$LOG"

cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG, MODEF, USAGEF = sys.argv[1:5]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj, code=200):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        with open(LOG, "a") as f: f.write("GET %s\n" % self.path)
        if self.path.startswith("/usage"):
            if open(MODEF).read().strip() == "429": return self._json({"error": {"type": "rate_limit_error", "message": "rate limited"}}, 429)
            return self._json({"five_hour": {"utilization": 42.0, "resets_at": "2026-12-20T23:00:00Z"}, "seven_day": {"utilization": 17.0, "resets_at": "2026-12-26T00:00:00Z"}})
        self._json({"data": [{"id": "claude-sonnet-4.5", "type": "model", "display_name": "claude-sonnet-4.5"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        req = json.loads(raw); model = req.get("model", "x")
        with open(LOG, "a") as f: f.write("POST %s\n" % self.path)
        inp, outp = (int(x) for x in open(USAGEF).read().split())
        blk = {"type": "text", "text": "D081X-REPLY " + ("answer text " * 200)}
        usage = {"input_tokens": inp, "output_tokens": outp}
        if not req.get("stream"):
            return self._json({"id": "msg_x", "type": "message", "role": "assistant", "model": model, "content": [blk], "stop_reason": "end_turn", "stop_sequence": None, "usage": usage})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_x", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": inp, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": blk["text"]}}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": outp}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

# PTY 驅動（同 SA-100.sh）：STEPS JSON；step: {"send":s} {"wait":regex,"t":秒} {"sleep":秒} {"mark":名}
cat > "$ROOT/pty.py" <<'PY'
import fcntl, json, os, pty, re, select, struct, subprocess, sys, termios, time
outp, tmo, argv = sys.argv[1], sys.argv[2], sys.argv[3:]
m, s = pty.openpty()
fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
env = dict(os.environ, TERM="xterm-256color", COLUMNS="160", LINES="40")
p = subprocess.Popen(["timeout", tmo] + argv, stdin=s, stdout=s, stderr=s, close_fds=True, env=env, start_new_session=True)
os.close(s); fcntl.fcntl(m, fcntl.F_SETFL, os.O_NONBLOCK)
out = bytearray(); CAP = 1 << 20; T0 = time.time()
def pump(dt):
    end = time.time() + dt
    while time.time() < end and len(out) < CAP:
        r, _, _ = select.select([m], [], [], 0.05)
        if r:
            try: d = os.read(m, 65536)
            except OSError: return False
            if not d: return False
            out.extend(d)
            if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
        if p.poll() is not None: return False
    return True
def clean(b): return re.sub(r"\x1b\[[0-9;?:<=>]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(\x07|\x1b\\)|\x1b[()][A-Z0-9]|\x1b[=>78]", "", b.decode("utf-8", "replace"))
def note(s): out.extend(("\n<<%s>>\n" % s).encode())
for st in json.loads(os.environ["STEPS"]):
    if "send" in st: os.write(m, st["send"].encode()); note("SEND %r t=%.2f" % (st["send"], time.time() - T0))
    elif "sleep" in st: pump(st["sleep"])
    elif "mark" in st: note("MARK %s t=%.2f" % (st["mark"], time.time() - T0))
    elif "wait" in st:
        start = len(out); end = time.time() + st.get("t", 10); hit = False
        while time.time() < end:
            if not pump(0.1): break
            if re.search(st["wait"], clean(bytes(out[start:]))): hit = True; break
        note("WAIT %r %s t=%.2f" % (st["wait"], "HIT" if hit else "MISS", time.time() - T0))
pump(1)
try: os.killpg(p.pid, 15); p.wait(timeout=5)
except Exception:
    try: os.killpg(p.pid, 9)
    except Exception: pass
note("RC %s" % p.returncode)
open(outp + ".txt", "w").write(clean(bytes(out[:CAP])))
PY

timeout 600 python3 -I "$ROOT/stub.py" "$ROOT/port" "$LOG" "$MODEF" "$USAGEF" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
PORT=$(cat "$ROOT/port"); export OMMD_BASE_URL="http://127.0.0.1:$PORT"
export OMMD_USAGE_ENDPOINT="http://127.0.0.1:$PORT/usage"
cd "$ROOT/proj" || exit 2
echo "  ROOT=$ROOT；stub=$OMMD_BASE_URL；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -1)"

usage() { timeout 30 "$BIN" "$@" </dev/null 2>&1 | head -200; }
cost_of() { sed -n 's/.*Estimated cost（預估花費）：\$\([0-9.]*\).*/\1/p' <<<"$1" | head -1; }
uuid() { python3 -I -c 'import uuid;print(uuid.uuid4())'; }
# 數值相等（至小數 6 位）
same() { awk -v a="$1" -v b="$2" 'BEGIN{d=a-b; if(d<0)d=-d; exit !(a!="" && b!="" && d<0.000001)}'; }

# ===== X1：statusLine stdin payload（PTY 互動、兩輪文字；usage 端點 1500／300 每次）=====
SLF="$ROOT/sl/payload.json"; rm -f "$SLF"
mkdir -p "$HOME/.ommd"; jq -n --arg c "cat > $SLF" '{statusLine:{type:"command",command:$c}}' > "$HOME/.ommd/settings.json"
U1=$(uuid)
STEPS='[{"wait":"[>❯] ","t":25},{"sleep":2},{"send":"d81x first turn"},{"sleep":0.3},{"send":"\r"},{"wait":"D081X-REPLY","t":30},{"sleep":2},{"send":"d81x second turn"},{"sleep":0.3},{"send":"\r"},{"wait":"D081X-REPLY","t":30},{"sleep":6}]'
STEPS="$STEPS" timeout 100 python3 -I "$ROOT/pty.py" "$ROOT/out-x1" 80 "$BIN" --session-id "$U1"
echo "  X1 互動 PTY 轉錄：$(grep -c 'D081X-REPLY' "$ROOT/out-x1.txt") 次回覆標記；stub POST $(grep -c '^POST' "$LOG") 筆"
if [ -s "$SLF" ]; then
  X1_COST=$(jq -r '.cost.total_cost_usd' "$SLF"); X1_DUR=$(jq -r '.cost.total_api_duration_ms' "$SLF")
  X1_SID=$(jq -r '.session_id' "$SLF"); X1_CTX=$(jq -r '.context_window.total_input_tokens' "$SLF")
else X1_COST=""; X1_DUR=""; X1_SID=""; X1_CTX=""; fi
U1OUT=$(OMMD_SESSION_ID=$U1 usage usage); U1C=$(cost_of "$U1OUT")
echo "  X1 payload：session_id=${X1_SID:-無}、cost.total_cost_usd=${X1_COST:-無}、cost.total_api_duration_ms=${X1_DUR:-無}、context_window.total_input_tokens=${X1_CTX:-無}"
echo "  X1 ommd usage（同會話）：Estimated cost \$${U1C:-無}；$(grep -E '總輸入|總輸出' <<<"$U1OUT" | tr '\n' '|' | cut -c1-160)"
if [ -n "$X1_COST" ] && [ "$X1_COST" != null ] && [ "${X1_COST%.*}" != "" ] && awk -v a="$X1_COST" 'BEGIN{exit !(a>0)}' && same "$X1_COST" "${U1C:-x}"; then
  ok X1 "statusLine payload cost.total_cost_usd=$X1_COST＝ommd usage 花費 \$$U1C（同會話）"
else
  ng X1 "statusLine payload cost.total_cost_usd=${X1_COST:-無}；ommd usage 花費 \$${U1C:-無}；不一致或為零"
fi
if [ "$X1_DUR" != null ] && [ -n "$X1_DUR" ] && [ "$X1_DUR" -gt 0 ] 2>/dev/null; then
  info X1-dur "cost.total_api_duration_ms=$X1_DUR（非零；未與 ommd 其他輸出比對，無對應指令）"
else
  ng X1-dur "cost.total_api_duration_ms=${X1_DUR:-無}，應為非零"
fi
rm -f "$HOME/.ommd/settings.json"

# ===== X2：-p --output-format stream-json 的 result.total_cost_usd（兩次請求的單次執行；同一組 usage）=====
# 單次執行只有一次請求（1500／300）。因此兩輪文字無法放在一次 -p 內；改用 usage 端點 1500／300，記錄單次執行的結果。
SJ=$(timeout 60 "$BIN" -p --output-format stream-json --verbose "d81x stream json" </dev/null 2>"$ROOT/sj.err" | jq -c 'select(.type=="result")' | tail -1)
X2_COST=$(jq -r '.total_cost_usd // empty' <<<"$SJ" 2>/dev/null); X2_SID=$(jq -r '.session_id // empty' <<<"$SJ" 2>/dev/null)
X2_IN=$(jq -r '.usage.input_tokens // empty' <<<"$SJ" 2>/dev/null); X2_OUT=$(jq -r '.usage.output_tokens // empty' <<<"$SJ" 2>/dev/null)
U2OUT=$(OMMD_SESSION_ID=$X2_SID usage usage); U2C=$(cost_of "$U2OUT")
echo "  X2 result：session_id=${X2_SID:-無}、total_cost_usd=${X2_COST:-無}、usage.input=${X2_IN:-無}、usage.output=${X2_OUT:-無}；stderr 末行：$(tail -1 "$ROOT/sj.err" 2>/dev/null | cut -c1-120)"
echo "  X2 ommd usage（同會話）：Estimated cost \$${U2C:-無}；$(grep -E '總輸入|總輸出' <<<"$U2OUT" | tr '\n' '|' | cut -c1-160)"
# REQ-034 FR-034-02：-p 的 total_cost_usd 不乘 1.1，/usage 照 REQ-081 乘 1.1（差 10% 是既定行為）。
# claude-sonnet-4.5 單價 3／15（每 1M），端點 1500／300 → -p 0.009；usage 約 0.0099（四位小數，含估算殘留，誤差 <0.00006）。
if [ -n "$X2_COST" ] && [ -n "$X2_SID" ] && [ -n "$U2C" ] && same "$X2_COST" 0.009 \
   && awk -v p="$X2_COST" -v u="$U2C" 'BEGIN{d=u-p*1.1; if(d<0)d=-d; exit !(d<0.00006 && u-p>0.0005)}'; then
  ok X2 "stream-json result.total_cost_usd=$X2_COST（不乘 1.1）；ommd usage \$$U2C 約 1.1 倍（REQ-034）"
else
  ng X2 "stream-json result.total_cost_usd=${X2_COST:-無}（預期 0.009）；ommd usage 花費 \$${U2C:-無}（預期約 1.1 倍）"
fi

# ===== X3：快照時限（只記錄實際行為；不作 FAIL 依據）=====
SNAP="$OMMD_SESSIONS_DIR/usage-snapshot.json"
echo 200 > "$MODEF"; usage usage >/dev/null   # 200 寫入快照
# 3a：快照 25 分鐘前
[ -s "$SNAP" ] && jq --argjson t "$(( $(date +%s) - 1500 ))" '.fetched_unix=$t' "$SNAP" > "$SNAP.tmp" && mv "$SNAP.tmp" "$SNAP"
echo 429 > "$MODEF"; X3A=$(usage usage)
info X3a "快照 25 分鐘前、端點 429：$(grep -m1 'Plan usage' <<<"$X3A" | cut -c1-160)"
# 3b：快照 40 分鐘前
echo 200 > "$MODEF"; usage usage >/dev/null
[ -s "$SNAP" ] && jq --argjson t "$(( $(date +%s) - 2400 ))" '.fetched_unix=$t' "$SNAP" > "$SNAP.tmp" && mv "$SNAP.tmp" "$SNAP"
echo 429 > "$MODEF"; X3B=$(usage usage)
info X3b "快照 40 分鐘前、端點 429：$(grep -m1 'Plan usage' <<<"$X3B" | cut -c1-160)；含 Showing last-known：$(grep -c 'Showing last-known' <<<"$X3B")"
# 3c：無快照
rm -f "$SNAP"; X3C=$(usage usage)
info X3c "無快照、端點 429：$(grep -m1 'Plan usage' <<<"$X3C" | cut -c1-160)"
echo 200 > "$MODEF"

echo "  （X3 僅記錄，不作本次 AC 的 FAIL 依據）"
exit $fail
