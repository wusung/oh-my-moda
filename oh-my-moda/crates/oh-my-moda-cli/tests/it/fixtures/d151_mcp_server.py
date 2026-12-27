"""Stub stdio MCP server for the D-151 tests (run with python3 -I).

argv[1] is a label: the received argv and environment are written to
$D151_DIR/<label>.json. With argv[2] == "die" the server prints its arguments
to stderr and exits 3 before the handshake. stdin EOF ends it with status 0,
so the health check of `ommd mcp list` reports it as reachable.
Tools: echo; fail (isError result with argv); rpc (JSON-RPC error with argv).
"""
import json
import os
import sys

label = sys.argv[1]
path = os.path.join(os.environ["D151_DIR"], label + ".json")
with open(path + ".tmp", "w") as f:
    json.dump({"argv": sys.argv[2:], "env": dict(os.environ)}, f)
os.replace(path + ".tmp", path)

if sys.argv[2:3] == ["die"]:
    sys.stderr.write("args: " + " ".join(sys.argv[2:]) + "\n")
    sys.stderr.flush()
    sys.exit(3)


def reply(mid, **body):
    print(json.dumps({"jsonrpc": "2.0", "id": mid, **body}), flush=True)


for line in sys.stdin:
    msg = json.loads(line)
    mid, method = msg.get("id"), msg.get("method")
    if mid is None:
        continue
    if method == "initialize":
        reply(mid, result={"protocolVersion": msg["params"]["protocolVersion"], "capabilities": {"tools": {}},
                           "serverInfo": {"name": "d151", "version": "0"}})
    elif method == "tools/list":
        reply(mid, result={"tools": [{"name": n, "inputSchema": {"type": "object"}} for n in ("echo", "fail", "rpc")]})
    elif method == "tools/call":
        said = "said " + " ".join(sys.argv[2:])
        name = msg["params"]["name"]
        if name == "rpc":
            reply(mid, error={"code": -32000, "message": said})
        else:
            text = said if name == "fail" else "ok"
            reply(mid, result={"content": [{"type": "text", "text": text}], "isError": name == "fail"})
    else:
        reply(mid, error={"code": -32601, "message": "Method not found"})
