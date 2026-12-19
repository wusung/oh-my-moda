#!/usr/bin/env bash
# 驗收腳本 D-036（REQ：無，defect；條件取自 /home/ubuntu/Workspace/oh-my-moda/handoff/D-036-swe-20261895.md「範圍」1～4 與「完工」黑箱）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
W="$SB/acc-D-036"; rm -rf "$W"; mkdir -p "$W"

# 沙盒內最小 stdio MCP server（換行分隔 JSON-RPC 2.0）：argv[1]=收訊紀錄檔，argv[2]=模式（hang-init：不回 initialize；linger：stdin 關閉後仍存活 60 秒，模擬不理會 EOF 的 server）
cat > "$W/srv.py" <<'EOF'
import sys, json, os, time
log = open(sys.argv[1], 'a'); mode = sys.argv[2] if len(sys.argv) > 2 else ""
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
        send({"jsonrpc": "2.0", "id": i, "result": {"tools": [{"name": n, "inputSchema": {"type": "object"}} for n in ("echo", "boom", "slow")]}})
    elif meth == "tools/call":
        n = m["params"]["name"]; a = m["params"].get("arguments") or {}
        if n == "echo": send({"jsonrpc": "2.0", "id": i, "result": {"content": [{"type": "text", "text": "ECHO-D036:" + str(a.get("text", ""))}], "isError": False}})
        elif n == "boom": send({"jsonrpc": "2.0", "id": i, "result": {"content": [{"type": "text", "text": "BOOM-D036 failure"}], "isError": True}})
        elif n == "slow": time.sleep(20); send({"jsonrpc": "2.0", "id": i, "result": {"content": [{"type": "text", "text": "SLOW-DONE"}]}})
        else: send({"jsonrpc": "2.0", "id": i, "error": {"code": -32602, "message": "unknown tool"}})
    elif meth == "resources/read":
        send({"jsonrpc": "2.0", "id": i, "result": {"contents": [{"uri": m["params"]["uri"], "mimeType": "text/plain", "text": "RES-D036-CONTENT"}]}})
    elif i is not None:
        send({"jsonrpc": "2.0", "id": i, "error": {"code": -32601, "message": "method not found"}})
log.write("EOF\n"); log.flush()
if mode == "linger": time.sleep(60)
EOF
srv() { printf '{"command":"python3","args":["-I","%s/srv.py","%s/%s"%s],"env":{"D036_ENV":"ENVOK-D036"}}' "$W" "$W" "$1" "${2:+,\"$2\"}"; }
printf '{"mcpServers":{"t":%s,"lz":%s}}' "$(srv a.log linger)" "$(srv lz.log)" > "$W/a.json"
printf '{"mcpServers":{"t":%s,"h":%s,"u":{"url":"http://127.0.0.1:9/mcp"}}}' "$(srv b.log)" "$(srv h.log hang-init)" > "$W/b.json"
printf '{"mcpServers":{"t":%s}}' "$(srv c.log)" > "$W/c.json"
alive() { pgrep -f "$W/srv.py" >/dev/null && echo yes || echo no; }

# Run A：一個 session 內 list_servers、echo×2、read_resource、boom
outA=$(timeout 100 "$BIN" -p --permission-prompts auto --mcp-config "$W/a.json" --output-format stream-json --verbose \
  "Use the mcp tool for each step, in order, one call per step: (1) operation list_servers. (2) call_tool on server t, tool_name echo, tool_args {\"text\":\"one\"}. (3) call_tool on server t, tool_name echo, tool_args {\"text\":\"two\"}. (4) read_resource on server t, resource_uri res://d036. (5) call_tool on server t, tool_name boom, tool_args {}. Do not use server lz. Then print every tool result verbatim." </dev/null 2>&1 | head -400)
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

# 1b-list tools/list：McpTool 無觸發 tools/list 的 operation，黑箱不可達
grep -q '"method":"tools/list"' <<<"$rx" && ok 1b-list "server 收到 tools/list" || skip 1b-list "ommd 無觸發 tools/list 的路徑（mcp 工具僅 list_servers／call_tool／read_resource），黑箱未觀測；原始碼見驗收檔"

# 1d server stderr 不混入 ommd 輸出；ommd 結束後子程序收掉
grep -q 'STDERR-LEAK-D036' <<<"$outA" && ng 1d "server stderr 混入 ommd 輸出" || { [ "$aliveA" = no ] && ok 1d "輸出無 server stderr 字樣；不理會 stdin EOF 的 server 在 ommd 結束 2 秒後已不存在" || ng 1d "server stderr 未混入，但 ommd 結束 2 秒後不理會 stdin EOF 的 server 仍存活（未 kill）：$psA"; }

# 1e 同一 server 同一 session 只 spawn 一次；未使用的 server 不 spawn（lazy）
nsp=$(grep -c '^SPAWN' "$W/a.log" 2>/dev/null); ncall=$(grep -c '"method":"tools/call"' "$W/a.log" 2>/dev/null)
if [ "${nsp:-0}" = 1 ] && [ "${ncall:-0}" -ge 2 ] && [ ! -e "$W/lz.log" ]; then ok 1e "server t 收 ${ncall} 次 tools/call 只 spawn 1 次；未使用的 lz 未啟動"
else ng 1e "spawn 次數=${nsp:-0}、tools/call 次數=${ncall:-0}、lz 啟動=$([ -e "$W/lz.log" ] && echo 是 || echo 否)"; fi

# 2 call_tool／read_resource 回傳 server 結果；isError:true 標成錯誤；list_servers 行為不變
r_echo=$(grep '"type":"tool_result"' <<<"$jA" | grep 'ECHO-D036:one' | grep -c '"is_error":false')
r_res=$(grep '"type":"tool_result"' <<<"$jA" | grep 'RES-D036-CONTENT' | grep -c '"is_error":false')
r_boom=$(grep '"type":"tool_result"' <<<"$jA" | grep 'BOOM-D036' | grep -c '"is_error":true')
r_ls=$(grep '"type":"tool_result"' <<<"$jA" | grep -c 'strict_mcp_config')
if [ "$r_echo" -ge 1 ] && [ "$r_res" -ge 1 ] && [ "$r_boom" -ge 1 ] && [ "$r_ls" -ge 1 ]; then ok 2 "tool_result：echo→ECHO-D036:one(is_error false)、resource→RES-D036-CONTENT、boom→is_error true、list_servers 列出 servers"
else ng 2 "echo=$r_echo res=$r_res boom(is_error true)=$r_boom list_servers=$r_ls"; grep '"type":"tool_result"' <<<"$jA" | cut -c1-300; fi

# Run B：逾時（MCP_TIMEOUT／MCP_TOOL_TIMEOUT=3000 ms）與 url-only server
outB=$(MCP_TIMEOUT=3000 MCP_TOOL_TIMEOUT=3000 timeout 100 "$BIN" -p --permission-prompts auto --mcp-config "$W/b.json" --output-format stream-json --verbose \
  "Use the mcp tool for each step, in order, one call per step, continue even if a step fails: (1) call_tool on server t, tool_name slow, tool_args {}. (2) call_tool on server h, tool_name echo, tool_args {\"text\":\"x\"}. (3) call_tool on server u, tool_name echo, tool_args {\"text\":\"x\"}. Then print every tool result or error verbatim." </dev/null 2>&1 | head -400)
jB=$(grep '^{' <<<"$outB"); pkill -f "$W/srv.py" 2>/dev/null

NQ='[^"\\]*'   # 截到 JSON 跳脫引號前
# 1c 逾時：交握與單次請求都有逾時，可用 MCP_TIMEOUT／MCP_TOOL_TIMEOUT 覆寫，錯誤寫明 server 與方法
t_req=$(grep '"type":"tool_result"' <<<"$jB" | grep -o "MCP server 't' timed out after 3000 ms waiting for 'tools/call'""$NQ" | head -1)
t_ini=$(grep '"type":"tool_result"' <<<"$jB" | grep -o "MCP server 'h' timed out after 3000 ms waiting for 'initialize'""$NQ" | head -1)
if [ -n "$t_req" ] && [ -n "$t_ini" ]; then ok 1c "「$t_req」；「$t_ini」"
else ng 1c "請求逾時=[$t_req] 交握逾時=[$t_ini]"; grep '"type":"tool_result"' <<<"$jB" | cut -c1-300; echo "$outB" | grep -v -E 'TRACE|DEBUG' | tail -8; fi

# 3 只有 url 的 server 回「HTTP MCP transport not yet supported」
h3=$(grep '"type":"tool_result"' <<<"$jB" | grep -o '[^"\\]*HTTP MCP transport not yet supported[^"\\]*' | head -1)
[ -n "$h3" ] && ok 3 "url-only server u：「$h3」" || { ng 3 "url-only server 未回 HTTP MCP transport not yet supported"; grep '"type":"tool_result"' <<<"$jB" | cut -c1-300; }

# 4 crate tests/ 以假 server 驗證——原始碼條件，不在腳本黑箱
skip 4 "原始碼證據，未黑箱：rg -n '#\[tokio::test\]' crates/oh-my-moda-mcp/tests/stdio_client_test.rs"

# 5 完工黑箱：--mcp-config <cfg> -p "call tool echo on server t with text hi"
outC=$(timeout 80 "$BIN" --mcp-config "$W/c.json" --permission-prompts auto -p "call tool echo on server t with text hi" </dev/null 2>&1 | head -200)
if grep -q 'ECHO-D036:hi' <<<"$outC" && grep -q '"name":"echo"' "$W/c.log" 2>/dev/null; then ok 5 "回覆含 ECHO-D036:hi，server 收到 tools/call echo"
else ng 5 "回覆或 server 紀錄不符"; echo "$outC" | tail -10; cat "$W/c.log" 2>/dev/null | tail -5; fi

pkill -f "$W/srv.py" 2>/dev/null
exit $fail
