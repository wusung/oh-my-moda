#!/usr/bin/env bash
# 驗收腳本 SA-052（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-052-strict-mcp-config.md，AC-052-01～03；部署 ommd @ bdb058347）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 做法：本地 127.0.0.1 Messages API stub + stdio MCP 伺服器 qs（寫啟動標記檔）；隨機假金鑰 OMMD_AUTH_TOKEN，OMMD_MODEL=moda；HOME＝沙盒假 HOME。約 10～20 秒。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export HOME="$SB/SA-052-home"; mkdir -p "$HOME"
ROOT="$SB/acc-sa052-$$"; mkdir -p "$ROOT" || exit 2
export OMMD_AUTH_TOKEN="sa052-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="moda"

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
timeout 300 python3 -I "$ROOT/stub.py" "$ROOT/stub-port" "$ROOT/stub.log" & SSP=$!
trap 'kill $SSP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/stub-port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/stub-port")"
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)"

# stdio MCP 伺服器：啟動時寫標記檔；tools/call 回 pong
cat > "$ROOT/mcp-srv.py" <<'PY'
import json, os, sys
open(os.environ["MCP_MARK"], "a").close()
for line in sys.stdin:
    line = line.strip()
    if not line: continue
    try: m = json.loads(line)
    except Exception: continue
    i = m.get("id"); k = m.get("method")
    if i is None: continue
    if k == "initialize":
        r = {"protocolVersion": m.get("params", {}).get("protocolVersion", "2024-11-05"), "capabilities": {"tools": {}}, "serverInfo": {"name": "qs", "version": "1"}}
    elif k == "tools/list":
        r = {"tools": [{"name": "ping", "description": "ping", "inputSchema": {"type": "object", "properties": {}}}]}
    elif k == "tools/call":
        r = {"content": [{"type": "text", "text": "pong"}]}
    else:
        r = {}
    print(json.dumps({"jsonrpc": "2.0", "id": i, "result": r}), flush=True)
PY

# mkmcp <tag>：寫 --mcp-config JSON（qs 伺服器），印出配置檔路徑；mark 路徑為 $ROOT/<tag>.mcp-mark
mkmcp() {
  local tag=$1
  local f="$ROOT/$tag.mcp.json"; local mark="$ROOT/$tag.mcp-mark"
  jq -n --arg py "$ROOT/mcp-srv.py" --arg mark "$mark" \
    '{mcpServers:{qs:{command:"python3",args:["-I",$py],env:{MCP_MARK:$mark}}}}' > "$f"
  echo "$f"
}

run() {
  local tag=$1; shift
  rm -f "$ROOT/$tag.mcp-mark" 2>/dev/null
  timeout 30 "$BIN" --strict-mcp-config "$@" -p "test" </dev/null >"$ROOT/$tag.out" 2>"$ROOT/$tag.err"; RC=$?
  echo "  [$tag] rc=$RC stdout='$(head -c 80 "$ROOT/$tag.out" | tr '\n' ' ')' stderr='$(head -c 160 "$ROOT/$tag.err" | tr '\n' ' ')'"
}

# ===== AC-052-01：--strict-mcp-config --mcp-config <valid> → 只有配置中的 MCP 伺服器被載入 =====
CFG1=$(mkmcp c1); MARK1="$ROOT/c1.mcp-mark"
run a1 --mcp-config "$CFG1"
if [ $RC = 0 ] && grep -q 'STUB-DONE' "$ROOT/a1.out" && [ -e "$MARK1" ] && grep -qi 'loaded' "$ROOT/a1.err"; then
  ok AC-052-01 "有效 --mcp-config：rc=0、stdout 含 STUB-DONE、qs 伺服器標記檔已建立（被載入）、stderr 含 loaded"
else
  ng AC-052-01 "有效 --mcp-config：rc=$RC stdout='$(head -c 120 "$ROOT/a1.out")' stderr='$(head -c 200 "$ROOT/a1.err")' mark=$( [ -e "$MARK1" ] && echo yes || echo no )"
fi

# ===== AC-052-02：--strict-mcp-config --print "test"（未提供 --mcp-config）→ 不載入任何 MCP 伺服器 =====
run a2
if [ $RC = 0 ] && grep -q 'STUB-DONE' "$ROOT/a2.out" && grep -qi 'no --mcp-config\|no MCP servers will be loaded' "$ROOT/a2.err"; then
  ok AC-052-02 "無 --mcp-config：rc=0、stdout 含 STUB-DONE、stderr 顯示不載入 MCP 伺服器"
else
  ng AC-052-02 "無 --mcp-config：rc=$RC stdout='$(head -c 120 "$ROOT/a2.out")' stderr='$(head -c 200 "$ROOT/a2.err")'"
fi

# ===== AC-052-03：--strict-mcp-config --mcp-config /nonexistent → exit 1，明確錯誤訊息 =====
run a3 --mcp-config "$ROOT/不存在的-mcp-config.json"
if [ $RC = 1 ] && grep -qi 'mcp-config\|does not exist\|not found' "$ROOT/a3.err"; then
  ok AC-052-03 "不存在的 --mcp-config：rc=1、stderr 含錯誤：$(head -c 160 "$ROOT/a3.err")"
else
  ng AC-052-03 "不存在的 --mcp-config：rc=$RC stderr='$(head -c 160 "$ROOT/a3.err")'"
fi

echo "  產物：$ROOT"
exit $fail
