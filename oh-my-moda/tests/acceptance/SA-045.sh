#!/usr/bin/env bash
# 驗收腳本 SA-045（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-045-plugin-url.md，AC-045-01～03；部署 ommd @ bdb058347）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 做法：本地 127.0.0.1 Messages API stub + 本地 HTTP zip 伺服器（僅 loopback，不碰外網）；隨機假金鑰 OMMD_AUTH_TOKEN，OMMD_MODEL=moda；HOME＝沙盒假 HOME。約 10～20 秒。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export HOME="$SB/SA-045-home"; mkdir -p "$HOME"
ROOT="$SB/acc-sa045-$$"; mkdir -p "$ROOT" || exit 2
export OMMD_AUTH_TOKEN="sa045-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="moda"

# 本地 HTTP zip 伺服器（serve 一次，隨機 port；標準 BaseHTTPRequestHandler）
cat > "$ROOT/zipserv.py" <<'PY'
import sys, http.server, threading
PORTF = sys.argv[1]; ZIP_PATH = sys.argv[2]
class H(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def log_message(self, *a): pass
    def do_GET(self):
        data = open(ZIP_PATH, "rb").read()
        self.send_response(200)
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Content-Type", "application/zip")
        self.send_header("Connection", "close")
        self.end_headers()
        self.wfile.write(data)
        self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1]))
import time
try:
    while True:
        s.handle_request()
except KeyboardInterrupt:
    pass
PY

# Messages API stub
cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0))
        self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": "moda",
                    "content": [{"type": "text", "text": "STUB-DONE"}],
                    "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

# 建立 plugin zip（含 hello-plugin 技能）
PLUGIN_DIR="$ROOT/plugin-src/hello-plugin"; mkdir -p "$PLUGIN_DIR"
cat > "$PLUGIN_DIR/SKILL.md" <<'MD'
---
name: hello-url-plugin
description: plugin from url
---
body
MD
ZIP="$ROOT/plugin.zip"
python3 -I - "$ZIP" "$PLUGIN_DIR" <<'PY'
import zipfile, sys, os
with zipfile.ZipFile(sys.argv[1], "w", zipfile.ZIP_DEFLATED) as z:
    z.write(os.path.join(sys.argv[2], "SKILL.md"), "SKILL.md")
PY

timeout 300 python3 -I "$ROOT/stub.py" "$ROOT/stub-port" "$ROOT/stub.log" & SSP=$!
timeout 60 python3 -I "$ROOT/zipserv.py" "$ROOT/zip-port" "$ZIP" & ZSP=$!
trap 'kill $SSP $ZSP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/stub-port" ] && [ -s "$ROOT/zip-port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/stub-port")"
ZIPURL="http://127.0.0.1:$(cat "$ROOT/zip-port")/plugin.zip"
echo "  stub=$OMMD_BASE_URL；zip=$ZIPURL；HOME=$HOME；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)"

run_url() {
  local tag=$1; shift
  timeout 30 "$BIN" -p "test" "$@" </dev/null >"$ROOT/$tag.out" 2>"$ROOT/$tag.err"; RC=$?
  ERR=$(cat "$ROOT/$tag.err")
  echo "  [$tag] rc=$RC stdout='$(head -c 80 "$ROOT/$tag.out" | tr '\n' ' ')' stderr='$ERR'"
}

# ===== AC-045-01：有效 URL → 下載、載入、功能可用 =====
run_url u1 --plugin-url "$ZIPURL"
if [ $RC = 0 ] && grep -q 'STUB-DONE' "$ROOT/u1.out" && grep -q 'Loaded 1 plugin(s)' "$ROOT/u1.err"; then
  ok AC-045-01 "有效 URL：rc=0、stdout 含 STUB-DONE、stderr 顯示 plugin 已載入"
else
  ng AC-045-01 "有效 URL：rc=$RC stdout='$(head -c 120 "$ROOT/u1.out")' stderr='$(head -c 120 "$ROOT/u1.err")'"
fi

# ===== AC-045-02：無效 URL → 錯誤訊息，exit 1 =====
run_url u2 --plugin-url "not a url"
if [ $RC = 1 ] && grep -qi 'invalid URL\|invalid.*url' "$ROOT/u2.err"; then
  ok AC-045-02 "無效 URL：rc=1、stderr 含 invalid URL：$(head -c 160 "$ROOT/u2.err")"
else
  ng AC-045-02 "無效 URL：rc=$RC stderr='$(head -c 160 "$ROOT/u2.err")'"
fi

# ===== AC-045-03：無法連接的 URL → 網路錯誤訊息，exit 1 =====
run_url u3 --plugin-url "http://127.0.0.1:1/plugin.zip"
if [ $RC = 1 ] && grep -qi 'failed to download\|connection\|network' "$ROOT/u3.err"; then
  ok AC-045-03 "無法連接的 URL：rc=1、stderr 含網路錯誤：$(head -c 160 "$ROOT/u3.err")"
else
  ng AC-045-03 "無法連接的 URL：rc=$RC stderr='$(head -c 160 "$ROOT/u3.err")'"
fi

echo "  產物：$ROOT"
exit $fail
