#!/usr/bin/env bash
# 驗收腳本 D-089-moda-ui（D-089 #6 補測，不判定）：moda（OpenAI 相容 /chat/completions）路徑的 reasoning_content 是否有使用者可見的輸出出口。
# REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-323-*.md（thinking 列：讀取 reasoning_content 或 reasoning 並照常顯示；不回送）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱驗法：
#   127.0.0.1 stub：GET /v1/models 回 moda；POST /chat/completions 在 messages 含 D089MODA 時回 reasoning_content=moda-reason-d089 與文字 ok-d089（串流與非串流皆有）。
#   每個請求 body 存檔，判定以請求存檔與輸出為準。
#   U1 互動（PTY 160x40，同 SA-100 驅動）：送出 D089MODA 一則，等待回覆，擷取畫面，grep moda-reason-d089。
#   U2 -p 文字模式：stdout／stderr grep moda-reason-d089。
#   U3／U3c 自訂供應商 acme/m1（/chat/completions）：stream-json 含 thinking block（REQ-323 FR-323-19、20）；對照無 reasoning_content 時不得有。
#   U1、U2、U4、U5 為 moda 顯示出口觀察（不在 D-089 範圍，backlog D-089 裁決 (5)），只印 INFO。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
unset MAX_THINKING_TOKENS
export OMMD_TRUST_WORKSPACE=1   # D-114
export OMMD_MODEL=moda          # 未設模型不送請求；值＝stub /v1/models 回的 id
export HOME="$SB/D-089-ui-home"; mkdir -p "$HOME/.ommd"
ROOT="$SB/acc-d089ui-$(date +%H%M%S)-$$"; mkdir -p "$ROOT/proj" "$ROOT/req" || exit 2
export OMMD_SESSIONS_DIR="$ROOT/sessions"; mkdir -p "$OMMD_SESSIONS_DIR"
export OMMD_API_KEY="d089ui-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
REQD="$ROOT/req"

cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server, itertools
PORTF, REQD = sys.argv[1], sys.argv[2]
cnt = itertools.count(1)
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
        open(os.path.join(REQD, "%03d.json" % n), "wb").write(body)
        open(os.path.join(REQD, "%03d.path" % n), "w").write(self.path)
        try: req = json.loads(body or b"{}")
        except Exception: req = {}
        if self.path.endswith("/v1/messages"):
            # Anthropic 協定（預設 -p／互動 TUI 路徑）：回純文字，不含 reasoning
            if req.get("stream"):
                ev = [("message_start", {"type": "message_start", "message": {"id": "msg_a", "type": "message", "role": "assistant", "model": req.get("model", "moda"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1500, "output_tokens": 0}}}),
                      ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                      ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "ok-d089-anthropic"}}),
                      ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                      ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 300}}),
                      ("message_stop", {"type": "message_stop"})]
                self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
                for e, d in ev: self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
                self.close_connection = True
                return
            return self._json(200, {"id": "msg_a", "type": "message", "role": "assistant", "model": req.get("model", "moda"), "content": [{"type": "text", "text": "ok-d089-anthropic"}], "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1500, "output_tokens": 300}})
        if not self.path.endswith("/chat/completions"):
            return self._json(404, {"error": "unknown path"})
        marker = "D089MODA" in json.dumps(req.get("messages", []))
        rc = "moda-reason-d089" if marker else None
        text = "ok-d089" if marker else "ok-plain"
        if req.get("stream"):
            ev = []
            if rc: ev.append({"choices": [{"index": 0, "delta": {"reasoning_content": rc}, "finish_reason": None}]})
            ev.append({"choices": [{"index": 0, "delta": {"content": text}, "finish_reason": None}]})
            ev.append({"choices": [{"index": 0, "delta": {}, "finish_reason": "stop"}], "usage": {"prompt_tokens": 1500, "completion_tokens": 300, "total_tokens": 1800}})
            self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
            for d in ev: self.wfile.write(("data: %s\n\n" % json.dumps(d)).encode()); self.wfile.flush()
            self.wfile.write(b"data: [DONE]\n\n"); self.wfile.flush()
            self.close_connection = True
            return
        msg = {"role": "assistant", "content": text}
        if rc: msg["reasoning_content"] = rc
        return self._json(200, {"id": "cmpl_stub", "object": "chat.completion", "model": req.get("model", "moda"),
                                "choices": [{"index": 0, "message": msg, "finish_reason": "stop"}],
                                "usage": {"prompt_tokens": 1500, "completion_tokens": 300, "total_tokens": 1800}})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

# PTY 驅動（同 SA-100.sh）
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

timeout 900 python3 -I "$ROOT/stub.py" "$ROOT/port" "$REQD" >"$ROOT/stub.log" 2>&1 & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
cd "$ROOT/proj" || exit 2
echo "  ROOT=$ROOT；stub=$OMMD_BASE_URL；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -1)"
reqs_clear() { rm -f "$REQD"/*.json "$REQD"/*.path; }
reqs_moda() { grep -l '/chat/completions' "$REQD"/*.path 2>/dev/null | wc -l; }

# 路徑計數：依 stub 收到的請求路徑分類（/v1/messages＝Anthropic 協定；/chat/completions＝moda 協定）
paths() { local a b; a=$(grep -l '/v1/messages' "$REQD"/*.path 2>/dev/null | wc -l); b=$(grep -l '/chat/completions' "$REQD"/*.path 2>/dev/null | wc -l); echo "v1/messages=$a chat/completions=$b"; }

# ===== U2：-p 文字（預設路徑）=====
reqs_clear
P2OUT=$(timeout 90 "$BIN" -p "D089MODA hi" </dev/null 2>"$ROOT/u2.err"); RC2=$?
echo "  U2 -p 文字（預設）：rc=$RC2；請求路徑 $(paths)；stdout：$(head -c 200 <<<"$P2OUT" | tr '\n' '|')"
echo "  U2 moda-reason 出現：stdout $(grep -c 'moda-reason-d089' <<<"$P2OUT")、stderr $(grep -c 'moda-reason-d089' "$ROOT/u2.err")"
info U2 "-p 文字（預設路徑走 /v1/messages）含 moda-reason-d089：$(grep -c 'moda-reason-d089' <<<"$P2OUT$(cat "$ROOT/u2.err")")（moda 顯示出口不在 D-089 範圍，backlog D-089 裁決 (5)；只記錄）"

# ===== U3：OpenAI 相容供應商（/chat/completions）的 reasoning_content 出現在 stream-json =====
# 依據：REQ-323 FR-323-20 thinking 列（讀取 reasoning_content 照常顯示）、FR-323-19（轉成 Anthropic 格式事件，stream-json 不分供應商）。
# 主對話的 moda 走 /v1/messages（REQ-323「現況」），因此以自訂供應商 acme/m1 走 /chat/completions。
# 對照 U3c：同一設定、stub 不回 reasoning_content → 不得有 thinking block。
jq -n --arg u "$OMMD_BASE_URL/v1" '{providers:{acme:{baseURL:$u,models:{m1:{}}}}}' > "$HOME/.ommd/settings.json"
thinking_of() { jq -r 'select(.type=="assistant") | .message.content[]? | select(.type=="thinking") | .thinking' <<<"$1" 2>/dev/null; }
reqs_clear
P3OUT=$(timeout 60 "$BIN" -p --model acme/m1 --output-format stream-json --verbose "D089MODA hi" </dev/null 2>"$ROOT/u3.err"); RC3=$?
N3=$(reqs_moda); T3=$(thinking_of "$P3OUT")
if [ "$RC3" = 0 ] && [ "$N3" -ge 1 ] && [ "$T3" = moda-reason-d089 ]; then ok U3 "acme/m1 stream-json 含 thinking block moda-reason-d089（REQ-323 FR-323-20）；$(paths)"; else ng U3 "acme/m1 stream-json：rc=$RC3；$(paths)；thinking=${T3:-無}；stderr：$(tail -2 "$ROOT/u3.err" | tr '\n' '|' | cut -c1-200)"; fi
reqs_clear
P3C=$(timeout 60 "$BIN" -p --model acme/m1 --output-format stream-json --verbose "D089CTRL hi" </dev/null 2>"$ROOT/u3c.err"); RC3C=$?
N3C=$(reqs_moda); T3C=$(thinking_of "$P3C")
if [ "$RC3C" = 0 ] && [ "$N3C" -ge 1 ] && grep -q 'ok-plain' <<<"$P3C" && [ -z "$T3C" ]; then ok U3c "對照：無 reasoning_content → 回覆 ok-plain、無 thinking block"; else ng U3c "對照：rc=$RC3C；$(paths)；thinking=${T3C:-無}"; fi
rm -f "$HOME/.ommd/settings.json"

# ===== U4：agent-prompt（moda 協定、非互動）=====
reqs_clear
P4OUT=$(timeout 90 "$BIN" agent-prompt claude "D089MODA hi" </dev/null 2>"$ROOT/u4.err"); RC4=$?
echo "  U4 agent-prompt（moda 協定）：rc=$RC4；請求路徑 $(paths)；stdout：$(head -c 200 <<<"$P4OUT" | tr '\n' '|')"
echo "  U4 moda-reason 出現：stdout $(grep -c 'moda-reason-d089' <<<"$P4OUT")、stderr $(grep -c 'moda-reason-d089' "$ROOT/u4.err")"
info U4 "agent-prompt（moda 協定）含 moda-reason-d089：$(grep -c 'moda-reason-d089' <<<"$P4OUT$(cat "$ROOT/u4.err")")；最終文字 ok-d089 出現 $(grep -c 'ok-d089' <<<"$P4OUT") 次（不在 D-089 範圍，裁決 (5)；只記錄）"

# ===== U1：互動 TUI（PTY）：送一則 D089MODA，等待回覆，擷取畫面 =====
reqs_clear
U1=$(python3 -I -c 'import uuid;print(uuid.uuid4())')
STEPS='[{"wait":"[>❯] ","t":25},{"sleep":2},{"send":"D089MODA hi"},{"sleep":0.3},{"send":"\r"},{"wait":"ok-d089","t":40},{"sleep":5},{"mark":"END"}]'
STEPS="$STEPS" timeout 100 python3 -I "$ROOT/pty.py" "$ROOT/out-u1" 80 "$BIN" --session-id "$U1"
SCR="$ROOT/out-u1.txt"
echo "  U1 互動 TUI：請求路徑 $(paths)；畫面含 ok-d089-anthropic：$(grep -c 'ok-d089-anthropic' "$SCR")；含 moda-reason-d089：$(grep -c 'moda-reason-d089' "$SCR")；含 thinking 字樣：$(grep -ci 'thinking' "$SCR")"
echo "  U1 畫面（末 25 行，去空行）："
grep -v '^\s*$' "$SCR" | grep -v '^<<' | tail -25 | sed 's/^/    | /' | cut -c1-200
info U1 "互動 TUI 畫面含 moda-reason-d089：$(grep -c 'moda-reason-d089' "$SCR")（互動畫面不在 D-089 範圍，裁決 (5)；只記錄）"

# ===== U5：subagent（moda 協定）create → send → status：觀察是否有模型請求與任何 thinking 出口（記錄）=====
reqs_clear
SA=$(timeout 60 "$BIN" subagent create --agent default </dev/null 2>&1 | head -200); SAID=$(grep -oE '[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}' <<<"$SA" | head -1)
SEND=$(timeout 60 "$BIN" subagent send "${SAID:-none}" "D089MODA hi" </dev/null 2>&1 | head -5)
sleep 5
ST=$(timeout 30 "$BIN" subagent status "${SAID:-none}" </dev/null 2>&1 | head -10)
echo "  U5 subagent create 輸出（非警告行）：$(grep -vE '^warning:' <<<"$SA" | head -3 | tr '\n' '|' | cut -c1-200)；id=${SAID:-無}"
echo "  U5 send（非警告行）：$(grep -vE '^warning:' <<<"$SEND" | head -1)；請求路徑 $(paths)；status（非警告行）：$(grep -vE '^warning:' <<<"$ST" | head -3 | tr '\n' '|' | cut -c1-200)"
echo "  U5 moda-reason 出現於輸出：$(grep -c 'moda-reason-d089' <<<"$SA$SEND$ST")"
info U5 "subagent 路徑：send 後請求路徑 $(paths)；status 不列出對話內容，無 thinking 出口可觀察（記錄，不判定）"

# 請求摘要：moda 協定請求的 body 與 reasoning 回送檢查
for f in "$REQD"/*.path; do
  n=${f%.path}; [ -f "$n.json" ] || continue
  if grep -q chat/completions "$f"; then echo "  moda 請求 $(basename "$n"): model=$(jq -r '.model' "$n.json") stream=$(jq -r '.stream' "$n.json") roles=$(jq -c '[.messages[].role]' "$n.json")"; fi
done
echo "  （判定交 PM；本腳本只記錄是否出現 moda-reason-d089）"
exit $fail
