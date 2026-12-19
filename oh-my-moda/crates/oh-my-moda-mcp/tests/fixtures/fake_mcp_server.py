"""Fake stdio MCP server for ommd tests (run with python3 -I).

argv[1] mode: "normal" (default) or "hang_init" (never answers initialize).
FAKE_MCP_SPAWN_LOG env: if set, one line is appended per process start.
Tools: echo (returns text), fail (isError), sleep (sleeps 5 s), die (exits 3).
"""
import json
import os
import sys
import time

MODE = sys.argv[1] if len(sys.argv) > 1 else "normal"
log = os.environ.get("FAKE_MCP_SPAWN_LOG")
if log:
    with open(log, "a") as f:
        f.write("spawn\n")

state = {"initialized": False}


def send(obj):
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()


def text(t, is_error=False):
    return {"content": [{"type": "text", "text": t}], "isError": is_error}


def call_tool(params):
    name = params.get("name")
    args = params.get("arguments") or {}
    if not state["initialized"]:
        return text("notifications/initialized was not received", True)
    if name == "echo":
        return text(args.get("text", ""))
    if name == "fail":
        return text("boom", True)
    if name == "sleep":
        time.sleep(5)
        return text("slept")
    if name == "die":
        sys.stderr.write("fake server dying\n")
        sys.stderr.flush()
        sys.exit(3)
    return None


def handle(msg):
    method = msg.get("method")
    mid = msg.get("id")
    params = msg.get("params") or {}
    if method == "notifications/initialized":
        state["initialized"] = True
        return
    if mid is None:
        return
    if method == "initialize":
        if MODE == "hang_init":
            return
        sys.stderr.write("fake server stderr noise\n")
        sys.stderr.flush()
        send({"jsonrpc": "2.0", "id": mid, "result": {
            "protocolVersion": params.get("protocolVersion"),
            "capabilities": {"tools": {}, "resources": {}},
            "serverInfo": {"name": "fake", "version": "0",
                           "client": params.get("clientInfo", {}).get("name")},
        }})
        return
    if method == "tools/list":
        tools = [{"name": n, "inputSchema": {"type": "object"}} for n in ("echo", "fail", "sleep", "die")]
        send({"jsonrpc": "2.0", "id": mid, "result": {"tools": tools}})
        return
    if method == "tools/call":
        send({"jsonrpc": "2.0", "method": "notifications/message", "params": {"level": "info", "data": "x"}})
        result = call_tool(params)
        if result is None:
            send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32602, "message": "unknown tool"}})
        else:
            send({"jsonrpc": "2.0", "id": mid, "result": result})
        return
    if method == "resources/read":
        uri = params.get("uri")
        send({"jsonrpc": "2.0", "id": mid, "result": {"contents": [{"uri": uri, "text": "hello resource"}]}})
        return
    send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "Method not found"}})


for line in sys.stdin:
    line = line.strip()
    if line:
        handle(json.loads(line))
