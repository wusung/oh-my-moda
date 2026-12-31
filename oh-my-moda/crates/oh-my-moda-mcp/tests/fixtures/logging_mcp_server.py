"""stdio MCP server that records every line it receives (run with python3 -I).

argv[1]: log file. Tools: echo (replies), hang (never replies).
"""
import json
import sys

LOG = sys.argv[1]


def send(mid, result):
    sys.stdout.write(json.dumps({"jsonrpc": "2.0", "id": mid, "result": result}) + "\n")
    sys.stdout.flush()


for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    with open(LOG, "a") as f:
        f.write(line + "\n")
    msg = json.loads(line)
    method, mid, params = msg.get("method"), msg.get("id"), msg.get("params") or {}
    if mid is None:
        continue
    if method == "initialize":
        send(mid, {"protocolVersion": params.get("protocolVersion"), "capabilities": {"tools": {}},
                   "serverInfo": {"name": "log", "version": "0"}})
    elif method == "tools/list":
        send(mid, {"tools": [{"name": n, "inputSchema": {"type": "object"}} for n in ("echo", "hang")]})
    elif method == "tools/call" and params.get("name") != "hang":
        send(mid, {"content": [{"type": "text", "text": "ok"}], "isError": False})
    elif method != "tools/call":
        sys.stdout.write(json.dumps({"jsonrpc": "2.0", "id": mid,
                                     "error": {"code": -32601, "message": "Method not found"}}) + "\n")
        sys.stdout.flush()
