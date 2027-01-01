#!/usr/bin/env bash
# 驗收腳本 D-106（預設重試，未設 CLAUDE_CODE_RETRY_WATCHDOG）。REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-168-unattended-retry-watchdog.md（AC-168-01、AC-168-18～AC-168-31）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 本機 stub 記錄每個請求的時間與模型；HOME、stub、憑證皆在沙盒內；不讀不印任何金鑰（隨機產生的 stub 金鑰除外）。
# 長等待案例（18 預設、18 =20、26、31 的 18 預設與 26）平行執行；整支耗時約 6～7 分鐘，超過 5 分鐘需 regress_timeout.py 例外（見驗收檔）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done

export HOME="$SB/D-106-home"; mkdir -p "$HOME" || exit 2
ROOT="$SB/acc-D-106"; rm -rf "$ROOT"; mkdir -p "$ROOT" || exit 2
KEY="d106-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
printf '%s\n' '{"permissions":{"defaultMode":"bypassPermissions"}}' > "$ROOT/bypass.json"
openssl req -x509 -newkey rsa:2048 -nodes -keyout "$ROOT/key.pem" -out "$ROOT/cert.pem" -days 1 \
  -subj "/CN=127.0.0.1" -addext "subjectAltName=IP:127.0.0.1" >/dev/null 2>&1 || { echo "FAIL setup 無法產生自簽憑證"; exit 2; }

cat > "$ROOT/stub.py" <<'PY'
import json, os, ssl, sys, threading, time, http.server
PORTF, SCEN, REQD, BASEF, MODE, CERT, KEY = sys.argv[1:8]
T0 = time.time(); LOCK = threading.Lock()
SC = json.load(open(SCEN)); MARK = SC.get("mark", "/dev/null")
DEF_TYPE = {400: "invalid_request_error", 401: "authentication_error", 402: "billing_error", 403: "permission_error",
            404: "not_found_error", 429: "rate_limit_error", 529: "overloaded_error"}
def sse_events(parts, model):
    out = []
    for p in parts:
        if p == "msg":
            out.append(("message_start", {"type": "message_start", "message": {"id": "msg_d106", "type": "message", "role": "assistant",
                        "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}))
        elif p == "think":
            out.append(("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "thinking", "thinking": "", "signature": ""}}))
            out.append(("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "thinking_delta", "thinking": "THINK-PART-D106"}}))
        elif p in ("text", "text_done"):
            out.append(("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}))
            out.append(("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "PARTIAL-D106" if p == "text" else "STUB-OK"}}))
            if p == "text_done": out.append(("content_block_stop", {"type": "content_block_stop", "index": 0}))
        elif p == "tool_done":
            out.append(("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "tool_use", "id": "tu_d106", "name": "bash", "input": {}}}))
            out.append(("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "input_json_delta", "partial_json": json.dumps({"command": "echo run >> " + MARK})}}))
            out.append(("content_block_stop", {"type": "content_block_stop", "index": 0}))
        elif p.startswith("err:"):
            out.append(("error", {"type": "error", "error": {"type": p[4:], "message": "D106 stream error"}}))
        elif p == "stop":
            out.append(("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}))
            out.append(("message_stop", {"type": "message_stop"}))
    return out
class H(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def log_message(self, *a): pass
    def _send(self, code, headers, raw):
        self.send_response(code)
        for k, v in headers.items(): self.send_header(k, v)
        self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(raw)))
        self.send_header("connection", "close"); self.end_headers(); self.wfile.write(raw); self.wfile.flush(); self.close_connection = True
    def sse(self, events):
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.send_header("connection", "close"); self.end_headers()
        for name, data in events:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (name, json.dumps(data))).encode()); self.wfile.flush()
        self.close_connection = True
    def do_GET(self):
        self._send(200, {}, json.dumps({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False}).encode())
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        try: req = json.loads(body or b"{}")
        except Exception: req = {}
        with LOCK:
            n = len([f for f in os.listdir(REQD) if f.endswith(".json")]) + 1
            tr = any(isinstance(c, dict) and c.get("type") == "tool_result" for m in req.get("messages", []) if isinstance(m.get("content"), list) for c in m["content"])
            with open(os.path.join(REQD, "%03d.json" % n), "w") as f:
                f.write(json.dumps({"n": n, "t": time.time(), "path": self.path, "model": req.get("model"), "stream": bool(req.get("stream")), "tool_result": tr}))
        model = req.get("model", "moda"); moda = self.path.endswith("/chat/completions")
        if model in SC.get("models", {}): a = SC["models"][model]
        elif n - 1 < len(SC.get("seq", [])): a = SC["seq"][n - 1]
        else: a = SC["last"]
        if a["k"] == "time": a = a["before"] if time.time() - T0 < a["until_s"] else a["after"]
        k = a["k"]
        if k == "ok":
            if moda or not req.get("stream"):
                if moda:
                    return self._send(200, {}, json.dumps({"id": "c1", "object": "chat.completion", "created": 0, "model": model,
                        "choices": [{"index": 0, "message": {"role": "assistant", "content": "STUB-OK"}, "finish_reason": "stop"}],
                        "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}}).encode())
                return self._send(200, {}, json.dumps({"id": "msg_d106", "type": "message", "role": "assistant", "model": model,
                    "content": [{"type": "text", "text": "STUB-OK"}], "stop_reason": "end_turn", "stop_sequence": None,
                    "usage": {"input_tokens": 1, "output_tokens": 1}}).encode())
            return self.sse(sse_events(["msg", "text_done", "stop"], model))
        if k == "http":
            st = a["status"]
            bd = a.get("body") or {"type": "error", "error": {"type": DEF_TYPE.get(st, "api_error"), "message": "D106 stub %d msg" % st}}
            return self._send(st, a.get("h", {}), json.dumps(bd).encode())
        if k == "drop": return                      # 無任何回應即關閉連線
        if k == "hang": time.sleep(a.get("s", 30)); return
        if k == "sse":
            if moda: return self._send(200, {}, b'{"choices":[{"message":{"role":"assistant","content":"PARTIAL-D106"}}]}')
            return self.sse(sse_events(a["parts"], model))
        return self._send(500, {}, b'{"type":"error","error":{"type":"api_error","message":"bad scenario"}}')
srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
if MODE == "tls":
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); ctx.load_cert_chain(CERT, KEY)
    srv.socket = ctx.wrap_socket(srv.socket, server_side=True)
open(BASEF, "w").write("%s://127.0.0.1:%d" % ("https" if MODE == "tls" else "http", srv.server_address[1]))
open(PORTF, "w").write(str(srv.server_address[1]))
srv.serve_forever()
PY

cat > "$ROOT/pty.py" <<'PY'
import os, pty, sys, time, select, re, fcntl, termios, struct
MODE, LOG = sys.argv[1], sys.argv[2]; ARGS = sys.argv[3:]
pid, fd = pty.fork()
if pid == 0:
    os.chdir(os.environ["D106_CWD"]); os.execvpe(ARGS[0], ARGS, os.environ)
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
buf = bytearray()
def pump(sec):
    end = time.time() + sec
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], 0.1)
        if not r: continue
        try: d = os.read(fd, 65536)
        except OSError: return
        if not d: return
        buf.extend(d)
        if b"\x1b[6n" in d: os.write(fd, b"\x1b[1;1R")
def plain(): return re.sub(rb"\x1b\[[0-9;?]*[A-Za-z]", b"", bytes(buf))
def alive():
    w, _ = os.waitpid(pid, os.WNOHANG); return w == 0
pump(5)
if b"Trust this folder" in plain():          # 首次啟動的信任對話框：游標下移到 Yes 後確認
    os.write(fd, b"\x1b[B"); pump(0.5); os.write(fd, b"\r"); pump(5)
os.write(fd, b"hi\r")
seen = False
for _ in range(150):
    pump(0.2)
    if b"retrying in" in plain(): seen = True; break
with open(LOG, "w") as f:
    f.write("SEEN=%d\n" % seen)
    if MODE == "ctrlc":
        pre = len(buf); os.write(fd, b"\x03"); pump(1.0)
        f.write("CTRLC_OUT_BYTES_1S=%d\n" % (len(buf) - pre)); f.write("ALIVE_1S=%d\n" % alive())
        pump(3.0); f.write("ALIVE_4S=%d\n" % alive())
    f.write("TAIL=" + plain()[-1200:].decode("utf8", "replace").replace("\n", " | ") + "\n")
try: os.kill(pid, 9)
except OSError: pass
PY

STUBS=()
trap 'for s in "${STUBS[@]}"; do kill "$s" 2>/dev/null; done' EXIT
# start_stub <tag> <scenario-json> <settings-json> [plain|tls]
start_stub() {
  local T="$ROOT/$1"; rm -rf "$T"; mkdir -p "$T/req" "$T/home" "$T/proj" || return 1
  printf '%s\n' "$2" > "$T/scen.json"; printf '%s\n' "$3" > "$T/settings.json"
  python3 -I "$ROOT/stub.py" "$T/port" "$T/scen.json" "$T/req" "$T/base" "${4:-plain}" "$ROOT/cert.pem" "$ROOT/key.pem" >"$T/stub.log" 2>&1 &
  STUBS+=($!)
  for _ in $(seq 1 100); do [ -s "$T/port" ] && break; sleep 0.1; done
}
# run <tag> [ENV=VAL ...] -- <ommd 引數>：同步執行，寫 out／err／rc
run() {
  local T="$ROOT/$1"; shift; local -a E=()
  while [ "$1" != -- ]; do E+=("$1"); shift; done; shift
  [ -n "${QA_OMMD_TMP:-}" ] && E+=("OMMD_TMPDIR=$QA_OMMD_TMP")
  ( cd "$T/proj" && env -i PATH="$PATH" HOME="$T/home" LANG=C.UTF-8 OMMD_BASE_URL="$(cat "$T/base")" OMMD_API_KEY="$KEY" \
      OMMD_MODEL=moda OMMD_SETTINGS_FILE="$T/settings.json" "${E[@]}" timeout 480 "$BIN" "$@" </dev/null >"$T/out" 2>"$T/err"; echo $? >"$T/rc" )
}
nreq()   { ls "$ROOT/$1/req" 2>/dev/null | wc -l; }
rcof()   { cat "$ROOT/$1/rc" 2>/dev/null; }
outall() { cat "$ROOT/$1/out" "$ROOT/$1/err" 2>/dev/null; }
mcount() { python3 -I -c 'import glob,json,sys
print(sum(1 for f in glob.glob(sys.argv[1]+"/*.json") if json.load(open(f)).get("model")==sys.argv[2]))' "$ROOT/$1/req" "$2"; }
gaps()   { python3 -I -c 'import glob,json,sys
t=[json.load(open(f))["t"] for f in sorted(glob.glob(sys.argv[1]+"/*.json"))]
print(",".join("%.3f"%(t[i]-t[i-1]) for i in range(1,len(t))))' "$ROOT/$1/req"; }
in_range() { python3 -I -c 'import sys; g,lo,hi=map(float,sys.argv[1:4]); sys.exit(0 if lo<=g<=hi else 1)' "$1" "$2" "$3"; }
backoff_ok() { python3 -I -c 'import sys
g=[float(x) for x in sys.argv[1].split(",") if x]; base=[0.5,1,2,4,8,16,32,32,32,32]
sys.exit(0 if len(g)==10 and all(b<=x<=b*1.25+0.3 for x,b in zip(g,base)) and sum(g)>=159.5 else 1)' "$1"; }
PAD300=$(printf 'a%.0s' $(seq 300))

# ── 長等待案例：先平行啟動 ─────────────────────────────────────────
start_stub 18a '{"last":{"k":"http","status":429},"models":{"ok-b":{"k":"ok"}}}' '{"fallbackModel":["ok-b"]}'
run 18a -- -p "d106 18a" & P18A=$!
start_stub 18c '{"last":{"k":"http","status":429}}' '{}'
run 18c CLAUDE_CODE_MAX_RETRIES=20 -- -p "d106 18c" & P18C=$!
start_stub 26a '{"last":{"k":"http","status":503}}' '{}'
run 26a -- -p "d106 26a" & P26A=$!
start_stub 26b '{"last":{"k":"http","status":503}}' '{}'
run 26b -- -p "d106 26b" & P26B=$!
start_stub 31-18 '{"last":{"k":"http","status":429}}' '{}'
run 31-18 -- agent-prompt general-purpose "d106 31-18" & P31_18=$!
start_stub 31-26 '{"last":{"k":"http","status":503}}' '{}'
run 31-26 -- agent-prompt general-purpose "d106 31-26" & P31_26=$!

# ── AC-168-01 ────────────────────────────────────────────────────
start_stub 01 '{"seq":[{"k":"http","status":429}],"last":{"k":"ok"}}' '{}'
run 01 -- -p "d106 01"
[ "$(rcof 01)" = 0 ] && [ "$(nreq 01)" = 2 ] && grep -q STUB-OK "$ROOT/01/out" \
  && ok AC-168-01 "watchdog 未設＋首次 429（無 Retry-After）、第二次 200：請求 2、rc 0、回合完成" \
  || ng AC-168-01 "rc=$(rcof 01) 請求=$(nreq 01) 輸出=$(head -c 200 "$ROOT/01/out")"

# ── AC-168-18 次數 ───────────────────────────────────────────────
start_stub 18b '{"last":{"k":"http","status":429}}' '{}'
run 18b CLAUDE_CODE_MAX_RETRIES=3 -- -p "d106 18b"
[ "$(nreq 18b)" = 4 ] && [ "$(rcof 18b)" != 0 ] && ok AC-168-18b "CLAUDE_CODE_MAX_RETRIES=3 → 請求 4 個後失敗" || ng AC-168-18b "請求=$(nreq 18b) rc=$(rcof 18b)"

# ── AC-168-19 Retry-After ────────────────────────────────────────
start_stub 19a '{"seq":[{"k":"http","status":429,"h":{"Retry-After":"30"}}],"last":{"k":"ok"}}' '{}'
run 19a -- -p "d106 19a"
G=$(gaps 19a)
[ "$(nreq 19a)" = 2 ] && [ "$(rcof 19a)" = 0 ] && in_range "${G:-0}" 30 37.5 \
  && ok AC-168-19a "Retry-After: 30 → 第二次請求在 ${G}s 後（30～37.5）" || ng AC-168-19a "請求=$(nreq 19a) rc=$(rcof 19a) 間隔=${G:-無}"
start_stub 19b '{"seq":[{"k":"http","status":429,"h":{"Retry-After":"61"}}],"last":{"k":"ok"}}' '{}'
run 19b -- -p "d106 19b"
[ "$(nreq 19b)" = 1 ] && [ "$(rcof 19b)" != 0 ] && outall 19b | grep -q 61 \
  && ok AC-168-19b "Retry-After: 61 → 請求 1、立即失敗、訊息含 61" || ng AC-168-19b "請求=$(nreq 19b) rc=$(rcof 19b)"
start_stub 19c '{"seq":[{"k":"http","status":429,"h":{"Retry-After":"Wed, 21 Oct 2015 07:28:00 GMT"}}],"last":{"k":"ok"}}' '{}'
run 19c -- -p "d106 19c"
G=$(gaps 19c)
[ "$(nreq 19c)" = 2 ] && [ "$(rcof 19c)" = 0 ] && in_range "${G:-9}" 0 3 \
  && ok AC-168-19c "Retry-After 為 HTTP date → 忽略，依一般退避於 ${G}s 後重試" || ng AC-168-19c "請求=$(nreq 19c) rc=$(rcof 19c) 間隔=${G:-無}"

# ── AC-168-20 5xx 與連線錯誤 ─────────────────────────────────────
for X in 500 502 504 drop; do
  if [ "$X" = drop ]; then A='{"k":"drop"}'; else A="{\"k\":\"http\",\"status\":$X}"; fi
  start_stub "20-$X" "{\"seq\":[$A],\"last\":{\"k\":\"ok\"}}" '{}'
  run "20-$X" -- -p "d106 20"
  [ "$(nreq 20-$X)" = 2 ] && [ "$(rcof 20-$X)" = 0 ] && grep -q STUB-OK "$ROOT/20-$X/out" \
    && ok "AC-168-20-$X" "$X（連線重置）首次、第二次 200：回合正常完成" || ng "AC-168-20-$X" "請求=$(nreq 20-$X) rc=$(rcof 20-$X)"
done

# ── AC-168-21 read timeout ───────────────────────────────────────
start_stub 21a '{"seq":[{"k":"hang","s":20}],"last":{"k":"ok"}}' '{}'
run 21a OMMD_MODEL_READ_TIMEOUT_SECS=2 -- -p "d106 21a"
[ "$(nreq 21a)" = 2 ] && [ "$(rcof 21a)" = 0 ] && ok AC-168-21a "首次 read timeout、第二次 200：正常完成（請求 2）" || ng AC-168-21a "請求=$(nreq 21a) rc=$(rcof 21a)"
start_stub 21b '{"last":{"k":"hang","s":20}}' '{}'
run 21b OMMD_MODEL_READ_TIMEOUT_SECS=2 -- -p "d106 21b"
[ "$(nreq 21b)" = 2 ] && [ "$(rcof 21b)" != 0 ] && ok AC-168-21b "連續 2 次 read timeout：請求 2 後失敗" || ng AC-168-21b "請求=$(nreq 21b) rc=$(rcof 21b)"

# ── AC-168-22 已輸出後的處理（FR-168-18、27、28）────────────────
# 22a＝AC-168-22(a)：只收到部分文字（無區塊完成）後斷線 → 重送；-p text 的 stdout 不得含被放棄的文字（FR-168-27）。
start_stub 22a '{"seq":[{"k":"sse","parts":["msg","text"]}],"last":{"k":"ok"}}' '{}'
run 22a -- -p "d106 22a"
[ "$(nreq 22a)" = 2 ] && [ "$(rcof 22a)" = 0 ] && grep -q STUB-OK "$ROOT/22a/out" && ! grep -q PARTIAL-D106 "$ROOT/22a/out" \
  && ok AC-168-22a "部分文字後斷線、第二次 200：請求 2、rc 0、stdout 只有第二次的文字" || ng AC-168-22a "請求=$(nreq 22a) rc=$(rcof 22a) stdout=$(head -c 200 "$ROOT/22a/out")"
# 22c＝AC-168-22(b)：22a 的同一時點改為 overloaded_error → 只送 1 個請求並失敗（對照：斷線才重送）。
start_stub 22c '{"seq":[{"k":"sse","parts":["msg","text","err:overloaded_error"]}],"last":{"k":"ok"}}' '{}'
run 22c -- -p "d106 22c"
[ "$(nreq 22c)" = 1 ] && [ "$(rcof 22c)" != 0 ] && [ "$(outall 22c | grep -o PARTIAL-D106 | wc -l)" -le 1 ] \
  && ok AC-168-22c "部分文字後 overloaded_error：請求 1、失敗、文字不重複" || ng AC-168-22c "請求=$(nreq 22c) rc=$(rcof 22c)"
# 22b＝AC-168-22(c)：完成一個 tool_use 後 overloaded_error → 不重送原請求，工具恰執行 1 次，帶工具結果送下一個請求。
start_stub 22b "{\"mark\":\"$ROOT/22b/mark\",\"seq\":[{\"k\":\"sse\",\"parts\":[\"msg\",\"tool_done\",\"err:overloaded_error\"]}],\"last\":{\"k\":\"ok\"}}" '{}'
run 22b -- --settings "$ROOT/bypass.json" -p "d106 22b"
M22=$(cat "$ROOT/22b/mark" 2>/dev/null | wc -l)
TR22=$(jq -r '.tool_result' "$ROOT/22b/req/001.json" "$ROOT/22b/req/002.json" 2>/dev/null | tr '\n' ,)
[ "$(nreq 22b)" = 2 ] && [ "$M22" = 1 ] && [ "$TR22" = "false,true," ] && [ "$(rcof 22b)" = 0 ] \
  && ok AC-168-22b "完成的 tool_use 後 overloaded_error：工具執行 1 次；第 2 個請求帶 tool_result、rc 0" || ng AC-168-22b "請求=$(nreq 22b) 工具執行=$M22 tool_result=$TR22 rc=$(rcof 22b)"

# ── AC-168-23 只有 thinking ──────────────────────────────────────
start_stub 23a '{"seq":[{"k":"sse","parts":["msg","think"]}],"last":{"k":"ok"}}' '{}'
run 23a -- -p "d106 23a"
[ "$(nreq 23a)" = 2 ] && [ "$(rcof 23a)" = 0 ] && grep -q STUB-OK "$ROOT/23a/out" && [ "$(outall 23a | grep -o THINK-PART-D106 | wc -l)" -le 1 ] \
  && ok AC-168-23a "只收到 thinking 後斷線、第二次 200：正常完成，thinking 不重複" || ng AC-168-23a "請求=$(nreq 23a) rc=$(rcof 23a)"
start_stub 23b '{"last":{"k":"sse","parts":["msg","think"]}}' '{}'
run 23b -- -p "d106 23b"
[ "$(nreq 23b)" = 3 ] && [ "$(rcof 23b)" != 0 ] && ok AC-168-23b "持續只有 thinking：請求 3 後失敗" || ng AC-168-23b "請求=$(nreq 23b) rc=$(rcof 23b)"

# ── AC-168-24 不重試 ─────────────────────────────────────────────
for X in 400 401 402 403 404; do
  start_stub "24-$X" "{\"seq\":[{\"k\":\"http\",\"status\":$X}],\"last\":{\"k\":\"ok\"}}" '{}'
  run "24-$X" -- -p "d106 24"
  [ "$(nreq 24-$X)" = 1 ] && [ "$(rcof 24-$X)" != 0 ] && ok "AC-168-24-$X" "$X：請求 1、首次即回報" || ng "AC-168-24-$X" "請求=$(nreq 24-$X) rc=$(rcof 24-$X)"
done
start_stub 24-xsr429 '{"seq":[{"k":"http","status":429,"h":{"x-should-retry":"false"}}],"last":{"k":"ok"}}' '{}'
run 24-xsr429 -- -p "d106 24"
[ "$(nreq 24-xsr429)" = 1 ] && [ "$(rcof 24-xsr429)" != 0 ] && ok AC-168-24-xsr429 "429 + x-should-retry: false：請求 1" || ng AC-168-24-xsr429 "請求=$(nreq 24-xsr429)"
start_stub 24-xsr503 '{"seq":[{"k":"http","status":503,"h":{"x-should-retry":"false"}}],"last":{"k":"ok"}}' '{}'
run 24-xsr503 -- -p "d106 24"
[ "$(nreq 24-xsr503)" = 1 ] && [ "$(rcof 24-xsr503)" != 0 ] && ok AC-168-24-xsr503 "503 + x-should-retry: false：請求 1" || ng AC-168-24-xsr503 "請求=$(nreq 24-xsr503)"
start_stub 24-tls '{"last":{"k":"ok"}}' '{}' tls
run 24-tls -- -p "d106 24"
if [ "$(nreq 24-tls)" = 0 ] && [ "$(rcof 24-tls)" != 0 ] && outall 24-tls | grep -qiE 'certificate|tls|ssl' && ! outall 24-tls | grep -q 'retrying in'; then
  ok AC-168-24-tls "TLS 憑證驗證失敗：未送達 stub（請求 0；握手即失敗）、無重試提示、rc≠0。注意：TLS 失敗發生在 HTTP 之前，stub 計數為 0，非 1"
else ng AC-168-24-tls "請求=$(nreq 24-tls) rc=$(rcof 24-tls) 輸出=$(outall 24-tls | head -c 200)"; fi

# ── AC-168-25 額度用盡 ───────────────────────────────────────────
ECODE='{"k":"http","status":429,"body":{"type":"error","error":{"type":"rate_limit_error","details":{"error_code":"enforced_spend_limit_reached"},"message":"d106 spend"}}}'
EITYPE='{"k":"http","status":429,"body":{"type":"error","error":{"type":"insufficient_quota","message":"d106 quota"}}}'
EBUDGET='{"k":"http","status":429,"body":{"type":"error","error":{"type":"budget_exceeded","message":"d106 budget"}}}'
ELATE="{\"k\":\"http\",\"status\":429,\"body\":{\"type\":\"error\",\"error\":{\"message\":\"$PAD300\",\"type\":\"insufficient_quota\"}}}"
EMSG='{"k":"http","status":429,"body":{"type":"error","error":{"type":"rate_limit_error","message":"quota exceeded, retry later"}}}'
for pair in "25a:$ECODE" "25b:$EITYPE" "25c:$EBUDGET" "25d:$ELATE"; do
  t=${pair%%:*}; a=${pair#*:}
  start_stub "$t" "{\"seq\":[$a],\"last\":{\"k\":\"ok\"}}" '{}'
  run "$t" -- -p "d106 25"
  [ "$(nreq $t)" = 1 ] && [ "$(rcof $t)" != 0 ] && ok "AC-168-$t" "額度用盡欄位：請求 1、不重試" || ng "AC-168-$t" "請求=$(nreq $t) rc=$(rcof $t)"
done
start_stub 25e "{\"seq\":[$EMSG],\"last\":{\"k\":\"ok\"}}" '{}'
run 25e -- -p "d106 25e"
[ "$(nreq 25e)" = 2 ] && [ "$(rcof 25e)" = 0 ] && ok AC-168-25e "429 本文只有 message 提到額度：視為暫時性，請求 2、成功" || ng AC-168-25e "請求=$(nreq 25e) rc=$(rcof 25e)"

# ── AC-168-27 30 秒冷卻 ─────────────────────────────────────────
start_stub 27 '{"last":{"k":"time","until_s":30,"before":{"k":"http","status":429},"after":{"k":"ok"}}}' '{}'
run 27 -- -p "d106 27"
D27=$(gaps 27 | python3 -I -c 'import sys; g=[float(x) for x in sys.stdin.read().split(",") if x]; print("%.3f" % sum(g))')
[ "$(rcof 27)" = 0 ] && grep -q STUB-OK "$ROOT/27/out" && python3 -I -c 'import sys; sys.exit(0 if float(sys.argv[1])>=29.5 else 1)' "$D27" \
  && ok AC-168-27 "前 30 秒皆 429、之後 200：回合正常完成（自首次請求起 ${D27}s）" || ng AC-168-27 "rc=$(rcof 27) 自首次起=${D27}s 請求=$(nreq 27)"

# ── AC-168-28 提示與輸出格式 ─────────────────────────────────────
start_stub 28a '{"seq":[{"k":"http","status":429}],"last":{"k":"ok"}}' '{}'
run 28a -- -p "d106 28a"
outall 28a | grep -qE 'HTTP 429 · retrying in [0-9]+s · attempt 1/[0-9]+' && [ "$(rcof 28a)" = 0 ] \
  && ok AC-168-28a "-p：stderr 含原因、秒數與 attempt x/y" || ng AC-168-28a "rc=$(rcof 28a) 輸出=$(outall 28a | head -c 300)"
start_stub 28b '{"seq":[{"k":"http","status":429}],"last":{"k":"ok"}}' '{}'
run 28b -- -p --output-format json "d106 28b"
[ "$(rcof 28b)" = 0 ] && [ "$(jq -s 'length' "$ROOT/28b/out" 2>/dev/null)" = 1 ] && jq -e -s '.[0]|type=="object"' "$ROOT/28b/out" >/dev/null 2>&1 \
  && grep -q 'retrying in' "$ROOT/28b/err" && ok AC-168-28b "json：stdout 為單一合法 JSON 物件，提示在 stderr" || ng AC-168-28b "rc=$(rcof 28b) stdout 物件數=$(jq -s 'length' "$ROOT/28b/out" 2>/dev/null)"
start_stub 28c '{"seq":[{"k":"http","status":429}],"last":{"k":"ok"}}' '{}'
run 28c -- -p --output-format stream-json --verbose "d106 28c"
# FR-168-29、AC-168-42（原「無新增事件」由 D-110 取代）：init 之後、assistant 之前恰一個 system/api_retry，鍵與值固定；stderr 提示照舊。
# 對照：同樣一次 429 的 text／json 輸出不得含 api_retry（AC-168-46，見下行與 28b）。
if [ "$(rcof 28c)" = 0 ] && grep -q 'retrying in' "$ROOT/28c/err" && jq -e -s '
    (.[0].subtype=="init") and ([.[]|select(.subtype=="api_retry")]|length==1) and (.[1] as $e | .[0].session_id as $s | $e.type=="system" and $e.subtype=="api_retry"
    and ($e|keys)==(["attempt","error","error_status","max_retries","retry_delay_ms","session_id","subtype","type","uuid"])
    and $e.attempt==1 and $e.max_retries==10 and $e.error_status==429 and $e.error=="rate_limit" and $e.retry_delay_ms>=500 and $e.retry_delay_ms<=625 and $e.session_id==$s)
    and any(.[2:][]; .type=="assistant") and any(.[]; .type=="result")' "$ROOT/28c/out" >/dev/null 2>&1; then
  ok AC-168-28c "stream-json：init 後恰一個 system/api_retry（attempt 1/10、429、rate_limit），提示在 stderr"
else ng AC-168-28c "rc=$(rcof 28c) stdout=$(head -c 600 "$ROOT/28c/out")"; fi
! grep -q api_retry "$ROOT/28a/out" && ! grep -q api_retry "$ROOT/28b/out" && ok AC-168-46 "text／json 的 stdout 不含 api_retry" || ng AC-168-46 "text 或 json stdout 含 api_retry"
start_stub 28i '{"seq":[{"k":"http","status":429}],"last":{"k":"ok"}}' '{}'
env -i PATH="$PATH" HOME="$ROOT/28i/home" LANG=C.UTF-8 OMMD_BASE_URL="$(cat "$ROOT/28i/base")" OMMD_API_KEY="$KEY" OMMD_MODEL=moda \
  OMMD_SETTINGS_FILE="$ROOT/28i/settings.json" D106_CWD="$ROOT/28i/proj" timeout 90 python3 -I "$ROOT/pty.py" show "$ROOT/28i/pty.log" "$BIN" >/dev/null 2>&1
grep -q 'SEEN=1' "$ROOT/28i/pty.log" 2>/dev/null && ok AC-168-28i "互動模式：等待時畫面出現 retrying 提示" || ng AC-168-28i "pty log: $(head -c 300 "$ROOT/28i/pty.log" 2>/dev/null)"

# ── AC-168-29 中斷（-p SIGTERM／SIGINT；互動 Ctrl+C）──────────────
for sig in TERM INT; do
  T="29$sig"; start_stub "$T" '{"seq":[{"k":"http","status":429,"h":{"Retry-After":"30"}}],"last":{"k":"ok"}}' '{}'
  env -i PATH="$PATH" HOME="$ROOT/$T/home" LANG=C.UTF-8 OMMD_BASE_URL="$(cat "$ROOT/$T/base")" OMMD_API_KEY="$KEY" OMMD_MODEL=moda \
    OMMD_SETTINGS_FILE="$ROOT/$T/settings.json" D106_CWD="$ROOT/$T/proj" python3 -I -c 'import signal,os,sys
signal.signal(signal.SIGINT, signal.SIG_DFL); signal.signal(signal.SIGTERM, signal.SIG_DFL)
os.chdir(os.environ["D106_CWD"]); os.execvp(sys.argv[1], sys.argv[1:])' "$BIN" -p "d106 $T" </dev/null >"$ROOT/$T/out" 2>"$ROOT/$T/err" &
  PP=$!
  for _ in $(seq 1 150); do [ "$(nreq $T)" -ge 1 ] && break; sleep 0.1; done
  sleep 2; N1=$(nreq $T); t0=$(date +%s%N); kill -$sig $PP
  for _ in $(seq 1 60); do kill -0 $PP 2>/dev/null && [ "$(awk '{print $3}' /proc/$PP/stat 2>/dev/null)" != Z ] || break; sleep 0.05; done
  t1=$(date +%s%N); wait $PP; RC=$?; sleep 3; N2=$(nreq $T)
  EL=$(( (t1 - t0) / 1000000 ))
  if [ "$RC" != 0 ] && [ "$EL" -le 1000 ] && [ "$N1" = "$N2" ] && [ "$N1" = 1 ]; then
    ok "AC-168-29-$sig" "-p 等待中 SIG$sig：${EL}ms 內以 rc=$RC 結束，之後請求數不變（$N2）"
  else ng "AC-168-29-$sig" "rc=$RC 耗時=${EL}ms 請求 $N1→$N2"; fi
done
start_stub 29i '{"seq":[{"k":"http","status":429,"h":{"Retry-After":"30"}}],"last":{"k":"ok"}}' '{}'
env -i PATH="$PATH" HOME="$ROOT/29i/home" LANG=C.UTF-8 OMMD_BASE_URL="$(cat "$ROOT/29i/base")" OMMD_API_KEY="$KEY" OMMD_MODEL=moda \
  OMMD_SETTINGS_FILE="$ROOT/29i/settings.json" D106_CWD="$ROOT/29i/proj" timeout 90 python3 -I "$ROOT/pty.py" ctrlc "$ROOT/29i/pty.log" "$BIN" >/dev/null 2>&1
if grep -q 'SEEN=1' "$ROOT/29i/pty.log" 2>/dev/null && grep -q 'ALIVE_1S=1' "$ROOT/29i/pty.log" && grep -q 'ALIVE_4S=1' "$ROOT/29i/pty.log" && [ "$(nreq 29i)" = 1 ]; then
  ok AC-168-29i "互動模式等待中 Ctrl+C：程序持續存活（4 秒內未結束）、中斷後無新請求（請求 1）。「回到輸入列」僅以 pty 位元組計數（$(grep CTRLC_OUT pty.log 2>/dev/null)），未以畫面判定"
else ng AC-168-29i "pty log: $(head -c 300 "$ROOT/29i/pty.log" 2>/dev/null) 請求=$(nreq 29i)"; fi

# ── AC-168-26 退避與抖動（兩組獨立亂數）────────────────────────
wait $P26A $P26B 2>/dev/null
[ "$(nreq 26a)" = 11 ] && backoff_ok "$(gaps 26a)" && ok AC-168-26a "持續 503：11 個請求；第 1～10 次等待落在基準 100%～125%，總和 ≥159.5s（$(gaps 26a)）" \
  || ng AC-168-26a "請求=$(nreq 26a) 間隔=$(gaps 26a)"
[ "$(nreq 26b)" = 11 ] && backoff_ok "$(gaps 26b)" && [ "$(gaps 26a)" != "$(gaps 26b)" ] && ok AC-168-26b "第二組獨立執行：間隔落在範圍內，且與第一組逐位元不同（抖動隨機）" \
  || ng AC-168-26b "請求=$(nreq 26b) 間隔=$(gaps 26b)"

# ── AC-168-18 預設與 =20、AC-168-30 用盡與 fallback ─────────────
wait $P18A $P18C 2>/dev/null
[ "$(nreq 18a)" = 11 ] && ok AC-168-18a "持續 429、預設：共送出 11 個請求後失敗" || ng AC-168-18a "請求=$(nreq 18a)"
[ "$(nreq 18c)" = 16 ] && ok AC-168-18c "CLAUDE_CODE_MAX_RETRIES=20：16 個請求（上限 15 次重試）" || ng AC-168-18c "請求=$(nreq 18c)"
[ "$(rcof 18a)" != 0 ] && outall 18a | grep -q '429' && outall 18a | grep -q 'D106 stub 429' \
  && ok AC-168-30a "429 用盡：錯誤含 HTTP 429 與端點訊息，rc=$(rcof 18a)≠0" || ng AC-168-30a "rc=$(rcof 18a) 輸出=$(outall 18a | head -c 300)"
[ "$(mcount 18a ok-b)" = 0 ] && ok AC-168-30a-fb "429 用盡：fallback 模型 ok-b 收到 0 個請求（primary $(mcount 18a moda)）" || ng AC-168-30a-fb "ok-b 收到 $(mcount 18a ok-b) 個請求"

start_stub 30b '{"last":{"k":"http","status":529},"models":{"ok-b":{"k":"ok"}}}' '{"fallbackModel":["ok-b"]}'
run 30b -- -p "d106 30b"
[ "$(mcount 30b moda)" = 3 ] && [ "$(mcount 30b ok-b)" -ge 1 ] && [ "$(rcof 30b)" = 0 ] && grep -q STUB-OK "$ROOT/30b/out" \
  && ok AC-168-30b "持續 529 且有 fallback：主模型收到 3 個請求後切換至 ok-b，回合完成" || ng AC-168-30b "primary=$(mcount 30b moda) ok-b=$(mcount 30b ok-b) rc=$(rcof 30b)"

# ── AC-168-31 moda 路徑（agent-prompt → /chat/completions）──────
wait $P31_18 $P31_26 2>/dev/null
mpath_ok() { [ "$(jq -s '[.[]|select(.path|endswith("/chat/completions"))]|length' "$ROOT/$1"/req/*.json 2>/dev/null)" = "$(nreq $1)" ] && [ "$(nreq $1)" -ge 1 ]; }
start_stub 31-01 '{"seq":[{"k":"http","status":429}],"last":{"k":"ok"}}' '{}'
run 31-01 -- agent-prompt general-purpose "d106 31-01"
mpath_ok 31-01 && [ "$(nreq 31-01)" = 2 ] && [ "$(rcof 31-01)" = 0 ] && grep -q STUB-OK "$ROOT/31-01/out" \
  && ok AC-168-31-01 "moda：429 後 200：請求 2、路徑 /chat/completions、完成" || ng AC-168-31-01 "請求=$(nreq 31-01) rc=$(rcof 31-01) 輸出=$(head -c 200 "$ROOT/31-01/out")"
start_stub 31-18b '{"last":{"k":"http","status":429}}' '{}'
run 31-18b CLAUDE_CODE_MAX_RETRIES=3 -- agent-prompt general-purpose "d106 31-18b"
[ "$(nreq 31-18b)" = 4 ] && [ "$(rcof 31-18b)" != 0 ] && ok AC-168-31-18b "moda：MAX_RETRIES=3 → 4 個請求後失敗（與 anthropic 18b 相同）" || ng AC-168-31-18b "請求=$(nreq 31-18b) rc=$(rcof 31-18b)"
[ "$(nreq 31-18)" = 11 ] && ok AC-168-31-18 "moda：持續 429、預設 → 11 個請求（與 anthropic 18a 相同）" || ng AC-168-31-18 "請求=$(nreq 31-18)"
start_stub 31-19 '{"seq":[{"k":"http","status":429,"h":{"Retry-After":"30"}}],"last":{"k":"ok"}}' '{}'
run 31-19 -- agent-prompt general-purpose "d106 31-19"
G=$(gaps 31-19)
[ "$(nreq 31-19)" = 2 ] && [ "$(rcof 31-19)" = 0 ] && in_range "${G:-0}" 30 37.5 && ok AC-168-31-19 "moda：Retry-After 30 → ${G}s 後重送（30～37.5）" || ng AC-168-31-19 "請求=$(nreq 31-19) 間隔=${G:-無}"
start_stub 31-20 '{"seq":[{"k":"http","status":500}],"last":{"k":"ok"}}' '{}'
run 31-20 -- agent-prompt general-purpose "d106 31-20"
[ "$(nreq 31-20)" = 2 ] && [ "$(rcof 31-20)" = 0 ] && ok AC-168-31-20 "moda：500 後 200：完成" || ng AC-168-31-20 "請求=$(nreq 31-20) rc=$(rcof 31-20)"
start_stub 31-21 '{"seq":[{"k":"hang","s":20}],"last":{"k":"ok"}}' '{}'
run 31-21 OMMD_MODEL_READ_TIMEOUT_SECS=2 -- agent-prompt general-purpose "d106 31-21"
[ "$(nreq 31-21)" = 2 ] && [ "$(rcof 31-21)" = 0 ] && ok AC-168-31-21 "moda：read timeout 後 200：完成" || ng AC-168-31-21 "請求=$(nreq 31-21) rc=$(rcof 31-21)"
start_stub 31-24 '{"seq":[{"k":"http","status":400}],"last":{"k":"ok"}}' '{}'
run 31-24 -- agent-prompt general-purpose "d106 31-24"
[ "$(nreq 31-24)" = 1 ] && [ "$(rcof 31-24)" != 0 ] && ok AC-168-31-24 "moda：400 請求 1、不重試" || ng AC-168-31-24 "請求=$(nreq 31-24)"
start_stub 31-25 "{\"seq\":[$EBUDGET],\"last\":{\"k\":\"ok\"}}" '{}'
run 31-25 -- agent-prompt general-purpose "d106 31-25"
[ "$(nreq 31-25)" = 1 ] && [ "$(rcof 31-25)" != 0 ] && ok AC-168-31-25 "moda：budget_exceeded 請求 1、不重試" || ng AC-168-31-25 "請求=$(nreq 31-25)"
[ "$(nreq 31-26)" = 11 ] && backoff_ok "$(gaps 31-26)" && ok AC-168-31-26 "moda：持續 503 退避序列同 anthropic（11 請求、範圍內）" || ng AC-168-31-26 "請求=$(nreq 31-26) 間隔=$(gaps 31-26)"

# 結果摘要（不含判定）
echo "NOTE 長等待平行執行；實際耗時見 run 日誌。AC-168-19/31-19 間隔以 stub 收到請求的時間計。"
exit $fail
