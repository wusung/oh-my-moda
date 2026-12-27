#!/usr/bin/env bash
# 驗收腳本 SA-044（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-044-plugin-dir.md，AC-044-01～03；部署 ommd @ bdb058347）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 做法：本地 127.0.0.1 Messages API stub（隨機假金鑰 OMMD_AUTH_TOKEN，OMMD_MODEL=moda）；stub 記錄收到的 tools 列表；HOME＝沙盒假 HOME。約 10～20 秒。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export HOME="$SB/SA-044-home"; mkdir -p "$HOME"
ROOT="$SB/acc-sa044-$$"; mkdir -p "$ROOT" || exit 2
export OMMD_AUTH_TOKEN="sa044-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="moda"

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
        with open(LOG, "a") as f: f.write(json.dumps({"tools": [t.get("name") for t in json.loads(sys.stdin.read(0)) if False] or []}) + "\n")
        self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": "moda",
                    "content": [{"type": "text", "text": "STUB-DONE"}],
                    "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
# 修正 stub：記錄請求 body（含 tools）到日誌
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
        n = int(self.headers.get("content-length") or 0); raw = self.rfile.read(n)
        try: req = json.loads(raw)
        except Exception: req = {}
        with open(LOG, "a") as f: f.write(json.dumps({"tools": [t.get("name") for t in req.get("tools") or []], "path": self.path}) + "\n")
        self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": req.get("model","moda"),
                    "content": [{"type": "text", "text": "STUB-DONE"}],
                    "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

timeout 300 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/req.log" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)"

PLUGIN_DIR="$ROOT/plugins/hello-plugin"; mkdir -p "$PLUGIN_DIR"
cat > "$PLUGIN_DIR/SKILL.md" <<'MD'
---
name: hello-plugin
description: a test plugin
---
body
MD

# zip 外掛
ZIP="$ROOT/plugins.zip"
python3 -I - "$ZIP" "$PLUGIN_DIR" <<'PY'
import zipfile, sys, os
zip_path, src = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED) as z:
    for name in ["SKILL.md"]:
        z.write(os.path.join(src, name), name)
PY

# run_plugins <tag> <flag> <值>：執行 ommd -p test，檢查 stdout 與 stderr 載入訊息
run_plugins() {
  local tag=$1; shift
  : > "$ROOT/req.log"
  timeout 30 "$BIN" -p "test" "$@" </dev/null >"$ROOT/$tag.out" 2>"$ROOT/$tag.err"; RC=$?
  OUT=$(head -c 4000 "$ROOT/$tag.out"); ERR=$(head -c 4000 "$ROOT/$tag.err")
  echo "  [$tag] rc=$RC stdout='$(head -c 80 "$ROOT/$tag.out" | tr '\n' ' ')' stderr='$(head -c 120 "$ROOT/$tag.err" | tr '\n' ' ')'"
}

# ===== AC-044-01：有效外掛程式目錄 → 載入並使功能可用 =====
run_plugins d1 --plugin-dir "$PLUGIN_DIR"
if [ $RC = 0 ] && grep -q 'STUB-DONE' "$ROOT/d1.out" && grep -q 'Loaded 1 plugin(s)' "$ROOT/d1.err"; then
  ok AC-044-01 "目錄外掛：rc=0、stdout 含 STUB-DONE、stderr 顯示 plugin 已載入"
else
  ng AC-044-01 "目錄外掛：rc=$RC stdout='$(head -c 120 "$ROOT/d1.out")' stderr='$(head -c 120 "$ROOT/d1.err")'"
fi

# ===== AC-044-02：有效外掛程式 .zip → 載入並使功能可用 =====
run_plugins d2 --plugin-dir "$ZIP"
if [ $RC = 0 ] && grep -q 'STUB-DONE' "$ROOT/d2.out" && grep -q 'Loaded 1 plugin(s)' "$ROOT/d2.err"; then
  ok AC-044-02 "zip 外掛：rc=0、stdout 含 STUB-DONE、stderr 顯示 plugin 已載入"
else
  ng AC-044-02 "zip 外掛：rc=$RC stdout='$(head -c 120 "$ROOT/d2.out")' stderr='$(head -c 120 "$ROOT/d2.err")'"
fi

# ===== AC-044-03：無效路徑 → 錯誤訊息，exit 1 =====
run_plugins d3 --plugin-dir "$ROOT/不存在的路徑"
if [ $RC = 1 ] && grep -qi 'plugin\|exist\|不存在' "$ROOT/d3.err"; then
  ok AC-044-03 "無效路徑：rc=1、stderr 含錯誤：$(head -c 160 "$ROOT/d3.err")"
else
  ng AC-044-03 "無效路徑：rc=$RC stderr='$(head -c 160 "$ROOT/d3.err")'"
fi

echo "  產物：$ROOT"
exit $fail
