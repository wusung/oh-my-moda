"""stdio MCP server that records every line it receives (run with python3 -I).

argv[1]: log file. Tools: echo (replies), hang (never replies),
progress (notifications every 0.5 s for 3 s, then replies), pause (replies, then
stops reading stdin until the file <log>.gate exists). Never answers resources/list.
"""
import json
import os
import sys
import time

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
    if mid is None or method == "resources/list":
        continue
    if method == "initialize":
        send(mid, {"protocolVersion": params.get("protocolVersion"), "capabilities": {"tools": {}},
                   "serverInfo": {"name": "log", "version": "0"}})
    elif method == "tools/list":
        send(mid, {"tools": [{"name": n, "inputSchema": {"type": "object"}} for n in ("echo", "hang")]})
    elif method == "tools/call" and params.get("name") != "hang":
        if params.get("name") == "progress":
            for step in range(6):
                time.sleep(0.5)
                sys.stdout.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/progress",
                                             "params": {"progressToken": mid, "progress": step}}) + "\n")
                sys.stdout.flush()
        send(mid, {"content": [{"type": "text", "text": "ok"}], "isError": False})
        if params.get("name") == "pause":
            while not os.path.exists(LOG + ".gate"):
                time.sleep(0.01)
    elif method != "tools/call":
        sys.stdout.write(json.dumps({"jsonrpc": "2.0", "id": mid,
                                     "error": {"code": -32601, "message": "Method not found"}}) + "\n")
        sys.stdout.flush()
