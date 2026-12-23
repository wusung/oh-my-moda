#!/usr/bin/env bash
# 驗收腳本 D-025（交接：/home/ubuntu/Workspace/oh-my-moda/handoff/D-025-qa-retest.md；修正 ba5749d26）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# D-025：Edit 工具缺 new_string 時回報 "Missing or invalid 'new_string'" 且檔案未被異動。
# #3 以沙盒內自建 fake Anthropic Messages 端點（127.0.0.1 隨機埠）腳本化 tool_use，不碰真實模型端點、不需金鑰；
# HOME 指到沙盒內工作目錄，不讀寫 ~/.ommd、~/.claude。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1／2：本地編譯由 cargo-gate 攔截；證據為 rc.3 CI run 50526669532 build-test job（見 docs/acceptance/D-025.md）。
skip 1 "cargo check --workspace --tests：沙盒不放行本地編譯，證據為 CI run 50526669532 build-test（見驗收檔）"
skip 2 "cargo test --workspace --no-fail-fast：沙盒不放行本地編譯，證據為 CI run 50526669532 build-test（見驗收檔）"

# ---------- 3：fake 端點回一個省略 new_string 的 edit tool_use ----------
W="$SB/.d025-accept"; rm -rf "$W"; mkdir -p "$W/home"; cd "$W" || exit 2

cat > fake.py <<'PY'
import json, os, threading, uuid
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
PORT = int(os.environ["PORT"]); LOG = os.environ["LOG_FILE"]; lock = threading.Lock()
def text_of(m):
    c = m.get("content"); return c if isinstance(c, str) else json.dumps(c, ensure_ascii=False)
def plan(body):
    msgs = body.get("messages", [])
    first = next((text_of(m) for m in msgs if m.get("role") == "user"), "")
    last = msgs[-1] if msgs else {}
    done = "tool_result" in text_of(last)
    if "D025_EDIT" in first:
        if done: return [{"type": "text", "text": "D025_TURN_DONE"}]
        # 故意省略 new_string
        return [{"type": "tool_use", "id": "toolu_d025", "name": "edit", "input": {"path": "target.txt", "old_string": "hello"}}]
    return [{"type": "text", "text": "ok"}]
class H(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def send_json(self, st, obj):
        b = json.dumps(obj).encode(); self.send_response(st)
        self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self.send_json(200, {"data": [{"id": "fake-model", "type": "model"}]})
    do_PATCH = do_GET
    def do_POST(self):
        n = int(self.headers.get("content-length") or 0); raw = self.rfile.read(n) if n else b""
        try: body = json.loads(raw)
        except Exception: body = {}
        content = plan(body)
        with lock, open(LOG, "a", encoding="utf-8") as f:
            f.write(json.dumps({"messages": body.get("messages", []), "reply": content}, ensure_ascii=False) + "\n")
        stop = "tool_use" if content[0]["type"] == "tool_use" else "end_turn"
        msg = {"id": "msg_" + uuid.uuid4().hex[:12], "type": "message", "role": "assistant", "model": body.get("model", "fake-model"),
               "content": content, "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 10, "output_tokens": 5}}
        if not body.get("stream"): return self.send_json(200, msg)
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        ev = lambda t, d: self.wfile.write(f"event: {t}\ndata: {json.dumps(d)}\n\n".encode())
        ev("message_start", {"type": "message_start", "message": {**msg, "content": [], "stop_reason": None}})
        for i, c in enumerate(content):
            if c["type"] == "text":
                ev("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "text", "text": ""}})
                ev("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "text_delta", "text": c["text"]}})
            else:
                ev("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "tool_use", "id": c["id"], "name": c["name"], "input": {}}})
                ev("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "input_json_delta", "partial_json": json.dumps(c["input"])}})
            ev("content_block_stop", {"type": "content_block_stop", "index": i})
        ev("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 5}})
        ev("message_stop", {"type": "message_stop"})
ThreadingHTTPServer(("127.0.0.1", PORT), H).serve_forever()
PY

PORT=$(python3 -I -c 'import socket;s=socket.socket();s.bind(("127.0.0.1",0));print(s.getsockname()[1])')
LOG="$W/fake.jsonl"; : > "$LOG"
PORT=$PORT LOG_FILE="$LOG" timeout 120 python3 -I fake.py >/dev/null 2>&1 </dev/null &
FAKE=$!; trap 'kill $FAKE 2>/dev/null' EXIT
for i in $(seq 1 40); do curl -sf "http://127.0.0.1:$PORT/v1/models" >/dev/null && break; sleep 0.25; done

export HOME="$W/home" OMMD_BASE_URL="http://127.0.0.1:$PORT" OMMD_AUTH_TOKEN=dummy OMMD_MODEL=fake-model
unset OMMD_SETTINGS_FILE OMD_SETTINGS_FILE OMMD_MANAGED_SETTINGS_FILE OMMD_API_KEY MODA_API_KEY
echo '{}' > cfg.json
printf 'hello world\n' > target.txt
before=$(sha256sum target.txt | awk '{print $1}')

out=$(timeout 60 "$BIN" -p --settings cfg.json --permission-mode bypassPermissions "D025_EDIT go" </dev/null 2>&1 | head -200); rc=$?
after=$(sha256sum target.txt | awk '{print $1}')
# 送回假模型的 tool_result（toolu_d025）
res=$(jq -r '.messages[-1].content | if type=="array" then .[] | select(.type=="tool_result" and .tool_use_id=="toolu_d025") | (.content|tostring) else empty end' "$LOG" 2>/dev/null)
reqs=$(wc -l < "$LOG")
echo "  [3] 模型請求數=$reqs；送回模型的 tool_result：${res:-（無）}"
echo "  [3] target.txt sha256 前=$before 後=$after；ommd rc=$rc；輸出末行：$(printf '%s\n' "$out" | tail -2 | tr '\n' ' ')"
if grep -q "Missing or invalid 'new_string'" <<<"$res" && [ "$before" = "$after" ]; then
  ok 3 "edit 省略 new_string → 模型收到 \"Missing or invalid 'new_string'\"，target.txt sha256 前後相同"
else
  ng 3 "未收到 new_string 錯誤或檔案被異動"; printf '%s\n' "$out" | head -20
fi

cd "$SB"; rm -rf "$W"
exit $fail
