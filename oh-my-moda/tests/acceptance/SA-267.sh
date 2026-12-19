#!/usr/bin/env bash
# 驗收腳本 SA-267（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-261-mcp-event-subscription.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
W="$SB/acc-SA-267"; rm -rf "$W"; mkdir -p "$W"

# 1 AC-261-01：MCP 伺服器事件訂閱功能可在設定中開啟／關閉
h=$( { timeout 60 "$BIN" --help </dev/null 2>&1 | head -400; timeout 60 "$BIN" mcp --help </dev/null 2>&1 | head -200; timeout 60 "$BIN" mcp add --help </dev/null 2>&1 | head -200; timeout 60 "$BIN" mcp serve --help </dev/null 2>&1 | head -200; } )
hit=$(grep -i -E 'subscri|mcp.?event|event.?subscri' <<<"$h")
[ -n "$hit" ] && ok 1 "CLI/設定說明出現事件訂閱開關：$(head -1 <<<"$hit")" || ng 1 "ommd --help／mcp --help／mcp add --help／mcp serve --help 皆無事件訂閱（subscribe）開關或設定"

# 2 AC-261-02：訂閱後，MCP 伺服器推送的事件能在會話中可見
cat > "$W/srv.py" <<'EOF'
import sys, json
log=open(sys.argv[1],'a')
def send(o): sys.stdout.write(json.dumps(o)+"\n"); sys.stdout.flush()
for line in sys.stdin:
    log.write(line); log.flush()
    try: m=json.loads(line)
    except Exception: continue
    if m.get("method")=="initialize":
        send({"jsonrpc":"2.0","id":m["id"],"result":{"protocolVersion":"2025-06-18","capabilities":{"tools":{},"resources":{"subscribe":True},"logging":{}},"serverInfo":{"name":"ev267","version":"1"}}})
    elif m.get("method")=="notifications/initialized":
        send({"jsonrpc":"2.0","method":"notifications/message","params":{"level":"info","data":"EVT267-PUSHED"}})
        send({"jsonrpc":"2.0","method":"notifications/resources/updated","params":{"uri":"ev://EVT267-RES"}})
    elif "id" in m:
        send({"jsonrpc":"2.0","id":m["id"],"result":{"tools":[],"resources":[]}})
EOF
printf '{"mcpServers":{"ev267":{"type":"stdio","command":"python3","args":["-I","%s/srv.py","%s/rx.log"]}}}' "$W" "$W" > "$W/mcp.json"
out=$(timeout 120 "$BIN" -p --permission-prompts auto --mcp-config "$W/mcp.json" "Use the mcp tool: list servers, then read any resource from server ev267. Print verbatim every server notification or log message you received." </dev/null 2>&1 | head -200)
if grep -q 'EVT267-' <<<"$out"; then ok 2 "伺服器推送事件出現在會話輸出"
else ng 2 "stub MCP server 推送 notifications/message 與 resources/updated，會話輸出無事件；server 收到的 JSON-RPC 行數=$(cat "$W/rx.log" 2>/dev/null | wc -l)"; echo "$out" | tail -15; fi

exit $fail
