#!/usr/bin/env bash
# 驗收腳本 D-036（REQ：無，defect；條件取自 /home/ubuntu/Workspace/oh-my-moda/handoff/D-036-swe-20261895.md「範圍」1～4 與「完工」黑箱）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
W="$SB/acc-D-036"; rm -rf "$W"; mkdir -p "$W"
# 隔離 HOME（INCIDENT-claude-json-purge）；真實模型只經 moda_env.py 注入的 OMMD_BASE_URL／OMMD_MODEL／OMMD_AUTH_TOKEN，其餘 MODA_*／ANTHROPIC_*／OMMD_API_KEY 清掉
export HOME="$SB/D-036-home"; rm -rf "$HOME"; mkdir -p "$HOME"
for v in $(env | sed -n 's/^\(\(MODA\|ANTHROPIC\)_[A-Za-z0-9_]*\)=.*/\1/p') OMMD_API_KEY; do unset "$v"; done

# 沙盒內最小 stdio MCP server（換行分隔 JSON-RPC 2.0）：argv[1]=收訊紀錄檔，argv[2]=模式（hang-init：不回 initialize；linger：stdin 關閉後仍存活 60 秒，模擬不理會 EOF 的 server；linger-noterm：linger＋忽略 SIGTERM）
cat > "$W/srv.py" <<'EOF'
import sys, json, os, time, signal
log = open(sys.argv[1], 'a'); mode = sys.argv[2] if len(sys.argv) > 2 else ""
if "noterm" in mode: signal.signal(signal.SIGTERM, signal.SIG_IGN)
log.write("SPAWN pid=%d env=%s\n" % (os.getpid(), os.environ.get("D036_ENV", ""))); log.flush()
sys.stderr.write("STDERR-LEAK-D036\n"); sys.stderr.flush()
def send(o): sys.stdout.write(json.dumps(o) + "\n"); sys.stdout.flush()
for line in sys.stdin:
    log.write("RX " + line); log.flush()
    try: m = json.loads(line)
    except Exception: continue
    meth = m.get("method"); i = m.get("id")
    if meth == "initialize":
        if mode == "hang-init": continue
        send({"jsonrpc": "2.0", "id": i, "result": {"protocolVersion": "2025-06-18", "capabilities": {"tools": {}, "resources": {}}, "serverInfo": {"name": "d036", "version": "1"}}})
    elif meth == "tools/list":
        # echo 需宣告 text 參數，否則模型會以為不能傳參數（check 5 的模型呼叫依賴此欄位）
        _sch = {"type": "object", "properties": {"text": {"type": "string"}}}
        send({"jsonrpc": "2.0", "id": i, "result": {"tools": [{"name": n, "inputSchema": _sch if n == "echo" else {"type": "object"}} for n in ("echo", "boom", "slow")]}})
    elif meth == "tools/call":
        n = m["params"]["name"]; a = m["params"].get("arguments") or {}
        if n == "echo": send({"jsonrpc": "2.0", "id": i, "result": {"content": [{"type": "text", "text": "ECHO-D036:" + str(a.get("text", ""))}], "isError": False}})
        elif n == "boom": send({"jsonrpc": "2.0", "id": i, "result": {"content": [{"type": "text", "text": "BOOM-D036 failure"}], "isError": True}})
        elif n == "slow": log.write("SLOW-START\n"); log.flush(); time.sleep(20); send({"jsonrpc": "2.0", "id": i, "result": {"content": [{"type": "text", "text": "SLOW-DONE"}]}})
        else: send({"jsonrpc": "2.0", "id": i, "error": {"code": -32602, "message": "unknown tool"}})
    elif meth == "resources/list":
        send({"jsonrpc": "2.0", "id": i, "result": {"resources": [{"uri": "res://d036", "name": "d036"}]}})
    elif meth == "resources/read":
        send({"jsonrpc": "2.0", "id": i, "result": {"contents": [{"uri": m["params"]["uri"], "mimeType": "text/plain", "text": "RES-D036-CONTENT"}]}})
    elif i is not None:
        send({"jsonrpc": "2.0", "id": i, "error": {"code": -32601, "message": "method not found"}})
log.write("EOF\n"); log.flush()
if "linger" in mode: time.sleep(60)
EOF
srv() { printf '{"command":"python3","args":["-I","%s/srv.py","%s/%s"%s],"env":{"D036_ENV":"ENVOK-D036"}}' "$W" "$W" "$1" "${2:+,\"$2\"}"; }
printf '{"mcpServers":{"t":%s,"lz":%s}}' "$(srv a.log linger)" "$(srv lz.log)" > "$W/a.json"
# url-only server 的記錄端：每個 POST 記下 JSON-RPC method 後回 404（check 3 用）
cat > "$W/rec.py" <<'PY'
import json, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        try: m = json.loads(body).get("method", "")
        except Exception: m = ""
        open(LOG, "a").write("POST %s %s\n" % (self.path, m))
        self.send_response(404); self.send_header("content-length", "0"); self.end_headers()
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 600 python3 -I "$W/rec.py" "$W/rec.port" "$W/rec.log" & REC=$!
for _ in $(seq 1 20); do [ -s "$W/rec.port" ] && break; sleep 0.3; done
printf '{"mcpServers":{"t":%s,"h":%s,"u":{"url":"http://127.0.0.1:%s/mcp"}}}' "$(srv b.log linger)" "$(srv h.log hang-init)" "$(cat "$W/rec.port")" > "$W/b.json"
printf '{"mcpServers":{"t":%s}}' "$(srv c.log)" > "$W/c.json"
alive() { pgrep -f "$W/srv.py" >/dev/null && echo yes || echo no; }

# stub 模型：第 1 輪呼叫 t.slow、第 2 輪 STUB-DONE；把請求的 MCP 相關工具名寫到 argv[2]。先用它判定版本（SA-305），Run D 再用一次
cat > "$W/stub.py" <<'PY'
import json, os, sys, http.server
PORTF, TOOLS = sys.argv[1], sys.argv[2]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, code, obj):
        b = json.dumps(obj).encode(); self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json(200, {"data": [{"id": "moda", "type": "model"}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        c = (req.get("messages") or [{}])[-1].get("content")
        names = [t.get("name", "") for t in req.get("tools") or []]
        if names: open(TOOLS, "w").write("\n".join(n for n in names if "mcp" in n.lower()) + "\n")
        # 有通用 mcp 工具（舊版）→ call_tool；沒有（新版）→ mcp__t__slow
        name, sc = ("mcp", {"operation": "call_tool", "server_name": "t", "tool_name": "slow", "tool_args": {}}) if "mcp" in names else ("mcp__t__slow", {})
        done = isinstance(c, list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in c)
        blocks = [{"type": "text", "text": "STUB-DONE"}] if done else [{"type": "tool_use", "id": "toolu_d036", "name": name, "input": sc}]
        stop = "end_turn" if done else "tool_use"
        if not req.get("stream"):
            return self._json(200, {"id": "m", "type": "message", "role": "assistant", "model": "moda", "content": blocks, "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers(); self.close_connection = True
        b = blocks[0]; ev = [("message_start", {"type": "message_start", "message": {"id": "m", "type": "message", "role": "assistant", "model": "moda", "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})]
        if b["type"] == "text": ev += [("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}), ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": b["text"]}})]
        else: ev += [("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "tool_use", "id": b["id"], "name": b["name"], "input": {}}}), ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "input_json_delta", "partial_json": json.dumps(b["input"])}})]
        ev += [("content_block_stop", {"type": "content_block_stop", "index": 0}), ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {"type": "message_stop"})]
        for e, d in ev: self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 600 python3 -I "$W/stub.py" "$W/stub.port" "$W/tools.txt" & STP=$!
for _ in $(seq 1 50); do [ -s "$W/stub.port" ] && break; sleep 0.2; done
# 確保 stub 已開始接受連線（重試最多 5 秒）
for _ in $(seq 1 50); do
  if timeout 2 python3 -I -c "import urllib.request; urllib.request.urlopen('http://127.0.0.1:$(cat "$W/stub.port")/v1/models', timeout=2)" >/dev/null 2>&1; then break; fi
  sleep 0.1
done
export OMMD_MODEL=moda OMMD_BASE_URL="http://127.0.0.1:$(cat "$W/stub.port")" OMMD_API_KEY="d036-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
unset OMMD_AUTH_TOKEN

# 版本判定（SA-305 lead 裁決 1）：依 stub 收到的 tools 清單，不看版號。GEN=1：有通用 mcp 工具；GEN=0：個別工具 mcp__<server>__<tool>
MCP_TOOL_TIMEOUT=1000  timeout 60 "$BIN" -p --permission-mode bypassPermissions --mcp-config "$W/c.json" "D-036 tools probe" </dev/null >"$W/probe.out" 2>&1
pkill -9 -f "$W/srv.py" 2>/dev/null; rm -f "$W/c.log"
if grep -qx mcp "$W/tools.txt" 2>/dev/null; then GEN=1; echo "INFO 0 tools 清單有通用 mcp 工具：以 mcp call_tool 驅動"
elif grep -qx mcp__t__echo "$W/tools.txt" 2>/dev/null; then GEN=0; echo "INFO 0 tools 清單沒有通用 mcp 工具、有 mcp__t__echo：以個別工具驅動"
else ng 0 "tools 清單沒有 mcp 也沒有 mcp__t__echo，無法驅動：$(paste -sd, "$W/tools.txt" 2>/dev/null)｜$(tail -3 "$W/probe.out" | tr '\n' ' ')"; kill "$STP" 2>/dev/null; exit 1; fi

# Run A：一個 session 內 list_servers（新版沒有此操作，改 ListMcpResourcesTool）、echo×2、read_resource、boom
if [ $GEN = 1 ]; then
  PA="Use the mcp tool for each step, in order, one call per step: (1) operation list_servers. (2) call_tool on server t, tool_name echo, tool_args {\"text\":\"one\"}. (3) call_tool on server t, tool_name echo, tool_args {\"text\":\"two\"}. (4) read_resource on server t, resource_uri res://d036. (5) call_tool on server t, tool_name boom, tool_args {}. Do not use server lz. Then print every tool result verbatim."
  PB="Use the mcp tool for each step, in order, one call per step, continue even if a step fails: (1) call_tool on server t, tool_name slow, tool_args {}. (2) call_tool on server h, tool_name echo, tool_args {\"text\":\"x\"}. (3) call_tool on server u, tool_name echo, tool_args {\"text\":\"x\"}. Then print every tool result or error verbatim."
else   # PA 與 SA-305.sh（AC-287-13）相同，改一處要改兩處
  PA="Call these tools in order, one call per step: (1) ListMcpResourcesTool with input {\"server\":\"t\"}. (2) mcp__t__echo with input {\"text\":\"one\"}. (3) mcp__t__echo with input {\"text\":\"two\"}. (4) ReadMcpResourceTool with input {\"server\":\"t\",\"uri\":\"res://d036\"}. (5) mcp__t__boom with input {}. Do not use tools of server lz. Then print every tool result verbatim."
  PB="Call this tool exactly once: (1) mcp__t__slow with input {}. Then print the tool result or error verbatim."
fi
outA=$(timeout "${D036_TIMEOUT:-100}" "$BIN" -p --permission-mode bypassPermissions --mcp-config "$W/a.json" --output-format stream-json --verbose \
  "$PA" </dev/null 2>&1 | head -400)
sleep 2; jA=$(grep '^{' <<<"$outA"); aliveA=$(alive); psA=$(pgrep -af "$W/srv.py" | head -3)
rx=$(cat "$W/a.log" 2>/dev/null)

# 1 範圍1：依 McpServerEntry 的 command／args／env spawn 子程序，stdin／stdout 換行分隔 JSON-RPC 2.0
if grep -q 'SPAWN pid=.* env=ENVOK-D036' <<<"$rx" && grep -q '^RX {.*"jsonrpc":"2.0"' <<<"$rx"; then ok 1 "server 以設定的 command/args 啟動，env D036_ENV=ENVOK-D036 傳入，收到換行分隔 JSON-RPC 2.0"
else ng 1 "server 未依設定 spawn 或未收到 JSON-RPC：$(head -3 <<<"$rx")"; echo "$outA" | grep -v -E 'TRACE|DEBUG' | tail -15; fi

# 1a 交握：initialize（protocolVersion 2025-06-18、clientInfo.name ommd）→ notifications/initialized
init=$(grep -m1 '"method":"initialize"' <<<"$rx")
if grep -q '"protocolVersion":"2025-06-18"' <<<"$init" && grep -q '"clientInfo":{"name":"ommd"' <<<"$init" && \
   awk '/"method":"initialize"/{i=NR} /"method":"notifications\/initialized"/{n=NR} END{exit !(i && n>i)}' "$W/a.log"; then ok 1a "initialize（2025-06-18、clientInfo ommd）後送 notifications/initialized"
else ng 1a "交握不符：$init"; fi

# 1b 支援 tools/call、resources/read（tools/list 見 1b-list）
if grep -q '"method":"tools/call".*"name":"echo"' <<<"$rx" && grep -q '"method":"resources/read".*"uri":"res://d036"' <<<"$rx"; then ok 1b "server 收到 tools/call(echo) 與 resources/read(res://d036)"
else ng 1b "server 未收到 tools/call 或 resources/read：$(grep RX <<<"$rx" | cut -c1-120)"; fi

# 1b-list tools/list：舊版 McpTool 無觸發 tools/list 的 operation，黑箱不可達；新版啟動時必送（REQ-287 FR-287-01）
if grep -q '"method":"tools/list"' <<<"$rx"; then ok 1b-list "server 收到 tools/list"
elif [ $GEN = 0 ]; then ng 1b-list "個別工具版啟動時應送 tools/list，server 未收到"
else skip 1b-list "ommd 無觸發 tools/list 的路徑（mcp 工具僅 list_servers／call_tool／read_resource），黑箱未觀測；原始碼見驗收檔"; fi

# 1e 同一 server 同一 session 只 spawn 一次；未使用的 server：舊版不 spawn（lazy）；新版啟動時要取 tools/list（FR-287-01），故 spawn 恰 1 次且不得收到 tools/call
nsp=$(grep -c '^SPAWN' "$W/a.log" 2>/dev/null); ncall=$(grep -c '"method":"tools/call"' "$W/a.log" 2>/dev/null)
nlz=$(grep -c '^SPAWN' "$W/lz.log" 2>/dev/null); clz=$(grep -c '"method":"tools/call"' "$W/lz.log" 2>/dev/null)
if [ $GEN = 1 ] && [ "${nsp:-0}" = 1 ] && [ "${ncall:-0}" -ge 2 ] && [ ! -e "$W/lz.log" ]; then ok 1e "server t 收 ${ncall} 次 tools/call 只 spawn 1 次；未使用的 lz 未啟動"
elif [ $GEN = 0 ] && [ "${nsp:-0}" = 1 ] && [ "${ncall:-0}" -ge 2 ] && [ "${nlz:-0}" = 1 ] && [ "${clz:-0}" = 0 ]; then ok 1e "server t 收 ${ncall} 次 tools/call 只 spawn 1 次；lz 只為 tools/list spawn 1 次、未收到 tools/call"
else ng 1e "lz spawn=${nlz:-0} tools/call=${clz:-0}；spawn 次數=${nsp:-0}、tools/call 次數=${ncall:-0}、lz 啟動=$([ -e "$W/lz.log" ] && echo 是 || echo 否)"; fi

# 2 call_tool／read_resource 回傳 server 結果；isError:true 標成錯誤；list_servers 行為不變
r_echo=$(grep '"type":"tool_result"' <<<"$jA" | grep 'ECHO-D036:one' | grep -c '"is_error":false')
r_res=$(grep '"type":"tool_result"' <<<"$jA" | grep 'RES-D036-CONTENT' | grep -c '"is_error":false')
r_boom=$(grep '"type":"tool_result"' <<<"$jA" | grep 'BOOM-D036' | grep -c '"is_error":true')
if [ $GEN = 1 ]; then LS="list_servers 列出 servers"; r_ls=$(grep '"type":"tool_result"' <<<"$jA" | grep -c 'strict_mcp_config')
else LS="ListMcpResourcesTool 列出 res://d036（server t）"; r_ls=$(grep '"type":"tool_result"' <<<"$jA" | grep '"is_error":false' | grep -F 'res://d036' | grep -cF '\"server\":\"t\"'); fi
if [ "$r_echo" -ge 1 ] && [ "$r_res" -ge 1 ] && [ "$r_boom" -ge 1 ] && [ "$r_ls" -ge 1 ]; then ok 2 "tool_result：echo→ECHO-D036:one(is_error false)、resource→RES-D036-CONTENT、boom→is_error true、$LS"
else ng 2 "echo=$r_echo res=$r_res boom(is_error true)=$r_boom 清單（$LS）=$r_ls"; grep '"type":"tool_result"' <<<"$jA" | cut -c1-300; fi

# Run B：逾時（MCP_TIMEOUT／MCP_TOOL_TIMEOUT=3000 ms）與 url-only server
recA=$(grep -c . "$W/rec.log" 2>/dev/null); recA=${recA:-0}   # 對照：Run A 的設定沒有 u，記錄端應為 0
outB=$(MCP_TIMEOUT=3000 MCP_TOOL_TIMEOUT=3000 timeout "${D036_TIMEOUT:-100}" "$BIN" -p --permission-mode bypassPermissions --mcp-config "$W/b.json" --output-format stream-json --verbose \
  "$PB" </dev/null 2>&1 | head -400)
jB=$(grep '^{' <<<"$outB"); sleep 2; aliveB=$(alive); psB=$(pgrep -af "$W/srv.py" | head -3); slowB=$(grep -c SLOW-START "$W/b.log" 2>/dev/null); pkill -f "$W/srv.py" 2>/dev/null

# 1d server stderr 不混入 ommd 輸出；ommd 結束後子程序收掉（重驗：Run A linger server；Run B linger server 且 slow 工具執行中被 MCP_TOOL_TIMEOUT 放棄）
if grep -q 'STDERR-LEAK-D036' <<<"$outA$outB"; then ng 1d "server stderr 混入 ommd 輸出"
elif [ "$aliveA" = no ] && [ "$aliveB" = no ] && [ "${slowB:-0}" -ge 1 ]; then ok 1d "輸出無 server stderr；Run A（linger）與 Run B（linger＋slow 執行中，SLOW-START×$slowB）ommd 結束 2 秒後 pgrep -af srv.py 皆無"
else ng 1d "Run A 存活=$aliveA（$psA）；Run B 存活=$aliveB slow 啟動=${slowB:-0}（$psB）"; fi

NQ='[^"\\]*'   # 截到 JSON 跳脫引號前
# 1c 逾時：交握與單次請求都有逾時，可用 MCP_TIMEOUT／MCP_TOOL_TIMEOUT 覆寫，錯誤寫明 server 與方法
# 交握逾時與 url-only 的錯誤位置：舊版在 tool_result；新版在啟動時的 stderr「ommd: MCP server '<s>' failed to start: …」（FR-287-05／06），該 server 沒有工具可叫
if [ $GEN = 1 ]; then errB=$(grep '"type":"tool_result"' <<<"$jB"); PH=""; PU=""
else errB=$(grep -v '^{' <<<"$outB"); PH="ommd: MCP server 'h' failed to start: "; PU="ommd: MCP server 'u' failed to start: "; fi
t_req=$(grep '"type":"tool_result"' <<<"$jB" | grep -o "MCP server 't' timed out after 3000 ms waiting for 'tools/call'""$NQ" | head -1)
t_ini=$(grep -o "${PH}MCP server 'h' timed out after 3000 ms waiting for 'initialize'""$NQ" <<<"$errB" | head -1)
if [ -n "$t_req" ] && [ -n "$t_ini" ]; then ok 1c "「$t_req」；「$t_ini」"
else ng 1c "請求逾時=[$t_req] 交握逾時=[$t_ini]"; grep '"type":"tool_result"' <<<"$jB" | cut -c1-300; echo "$outB" | grep -v -E 'TRACE|DEBUG' | tail -8; fi

# 3 只有 url 的 server 視為 http（REQ-319 OQ-4；SA-359 PR #947 起支援 HTTP）：先送 server/discover 探測（REQ-319 FR-319-01）；
#   記錄端一律回 404，所以 u 要回報啟動失敗（server 名稱）。對照：不含 u 的 Run A 記錄端 0 筆
h3=$(grep -o "${PU:-MCP server 'u'}"'[^"\\]*' <<<"$errB" | head -1)
if [ "$recA" = 0 ] && grep -q '^POST /mcp server/discover$' "$W/rec.log" 2>/dev/null && [ -n "$h3" ]; then
  ok 3 "url-only server u 以 HTTP 連線（記錄端收到 server/discover；Run A 0 筆），失敗回報「$h3」"
else ng 3 "Run A 記錄筆數=$recA；記錄端=$(paste -sd, "$W/rec.log" 2>/dev/null)；錯誤訊息=[$h3]"; echo "$outB" | grep -v '^{' | tail -8; fi
kill "$REC" 2>/dev/null

# 4 crate tests/ 以假 server 驗證——原始碼條件，不在腳本黑箱
skip 4 "原始碼證據，未黑箱：rg -n '#\[tokio::test\]' crates/oh-my-moda-mcp/tests/stdio_client_test.rs"

# 5 完工黑箱：--mcp-config <cfg> -p "call tool echo on server t with text hi"
# 真實模型對此模糊提示偶爾不用 mcp 工具（rc.8 重驗首跑 1 次），最多嘗試 2 次；印出嘗試次數
for try5 in 1 2; do
  rm -f "$W/c.log"
  outC=$(timeout "${D036_TIMEOUT:-80}" "$BIN" --mcp-config "$W/c.json" --permission-mode bypassPermissions -p "call tool echo on server t with text hi" </dev/null 2>&1 | head -200)
  grep -q 'ECHO-D036:hi' <<<"$outC" && grep -q '"name":"echo"' "$W/c.log" 2>/dev/null && break
done
if grep -q 'ECHO-D036:hi' <<<"$outC" && grep -q '"name":"echo"' "$W/c.log" 2>/dev/null; then ok 5 "回覆含 ECHO-D036:hi，server 收到 tools/call echo（第 $try5 次嘗試）"
else ng 5 "回覆或 server 紀錄不符"; echo "$outC" | tail -10; cat "$W/c.log" 2>/dev/null | tail -5; fi

# 真實模型回 HTTP 429 時標出，供判讀（上面的 FAIL 可能是額度造成，不是產品）
grep -qE 'HTTP 429|rate_limit_error' <<<"$outA$outB$outC" && echo "INFO 429 真實模型的 Run A／B／5 出現 HTTP 429"
pkill -f "$W/srv.py" 2>/dev/null

# Run D（127.0.0.1 stub，確定性）：stub 呼叫 t 的 slow；server 為 linger-noterm（不理會 stdin EOF、忽略 SIGTERM）
# 1d-p：-p 正常結束（MCP_TOOL_TIMEOUT=2000 放棄 slow），server 忽略 SIGTERM 仍須在 2 秒內被收掉
printf '{"mcpServers":{"t":%s}}' "$(srv d0.log linger-noterm)" > "$W/d0.json"
t0=$(date +%s.%N)
outD0=$(MCP_TOOL_TIMEOUT=2000  timeout 60 "$BIN" -p --permission-mode bypassPermissions --mcp-config "$W/d0.json" --output-format stream-json --verbose "D-036 stub run" </dev/null 2>&1 | head -200)
dD0=$(echo "$(date +%s.%N) - $t0" | bc | cut -c1-5); sleep 2
aD0=$(alive); pD0=$(pgrep -af "$W/srv.py" | head -2); sD0=$(grep -c SLOW-START "$W/d0.log" 2>/dev/null)
rD0=$(grep '^{' <<<"$outD0" | jq -r 'select(.type=="result")|.subtype' 2>/dev/null | tail -1)
[ "$aD0" = no ] && [ "${sD0:-0}" -ge 1 ] && ok 1d-p "stub：slow 執行中（SLOW-START）、server 忽略 SIGTERM；ommd -p ${dD0}s 結束（result=$rD0），2 秒後 pgrep 無 server" || ng 1d-p "存活=$aD0 slow 啟動=${sD0:-0} result=$rD0：$pD0"
pkill -9 -f "$W/srv.py" 2>/dev/null

# 1d-SIG：slow 執行中對 ommd 送 SIGTERM／SIGINT／SIGHUP，2 秒後 server 不存在（server 為 linger-noterm）
for SIG in TERM INT HUP; do
  printf '{"mcpServers":{"t":%s}}' "$(srv "s$SIG.log" linger-noterm)" > "$W/s$SIG.json"
  # python 包一層把 SIGINT 還原為預設（非互動 shell 的背景工作會繼承 SIGINT 忽略）
  MCP_TOOL_TIMEOUT=60000  python3 -I -c 'import os,signal,sys; signal.signal(signal.SIGINT, signal.SIG_DFL); os.execvp(sys.argv[1], sys.argv[1:])' \
    timeout 60 "$BIN" -p --permission-mode bypassPermissions --mcp-config "$W/s$SIG.json" "D-036 stub run" </dev/null > "$W/s$SIG.out" 2>&1 & TP=$!
  for _ in $(seq 1 60); do grep -q SLOW-START "$W/s$SIG.log" 2>/dev/null && break; sleep 0.25; done
  OP=$(pgrep -P "$TP" | head -1); spid=$(sed -n 's/^SPAWN pid=\([0-9]*\).*/\1/p' "$W/s$SIG.log" 2>/dev/null | head -1)
  if grep -q SLOW-START "$W/s$SIG.log" 2>/dev/null && [ -n "$OP" ]; then
    kill -s "$SIG" "$OP"; wait "$TP"; rcS=$?; sleep 2
    if [ -n "$spid" ] && ! kill -0 "$spid" 2>/dev/null && [ "$(alive)" = no ]; then ok "1d-$SIG" "slow 執行中對 ommd(pid $OP) 送 SIG$SIG，ommd 結束（rc=$rcS），2 秒後 server pid $spid 不存在"
    else ng "1d-$SIG" "SIG$SIG 後 server 殘留：$(pgrep -af "$W/srv.py" | head -2)"; fi
  else ng "1d-$SIG" "前置失敗：slow 未啟動或找不到 ommd pid（$(tail -3 "$W/s$SIG.out" | tr '\n' ' ')）"; kill "$TP" 2>/dev/null; wait "$TP" 2>/dev/null; fi
  pkill -9 -f "$W/srv.py" 2>/dev/null
done
kill "$STP" 2>/dev/null
exit $fail
