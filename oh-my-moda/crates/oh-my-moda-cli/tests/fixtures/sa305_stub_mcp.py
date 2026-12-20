"""SA-305 stub stdio MCP server (run with python3 -I).

Environment:
  STUB_TOOLS        JSON array of tools/list entries (default: echo + slow).
  STUB_PAGE_SIZE    tools per tools/list page; more pages are chained with nextCursor.
  STUB_LIST         "error" -> tools/list returns JSON-RPC error -32042;
                    "hang"  -> tools/list is never answered.
  STUB_LIST_CHANGED "1" -> after the first tools/call, add tool "extra" and
                    send notifications/tools/list_changed (before the response).
  STUB_CALL_LOG     file: one JSON line {"name", "arguments"} per tools/call.
  STUB_INIT_DELAY   seconds to wait before answering initialize.
Every tools/call answers with the text "<name>:<json arguments>".
"""
import json
import os
import sys
import time

DEFAULT_TOOLS = [
    {"name": "echo", "description": "Echo the given text back",
     "inputSchema": {"type": "object", "properties": {"text": {"type": "string", "description": "text to echo"}},
                     "required": ["text"]}},
    {"name": "slow", "description": "Pretend to work slowly",
     "inputSchema": {"type": "object", "properties": {"secs": {"type": "number"}}}},
]

tools = json.loads(os.environ["STUB_TOOLS"]) if os.environ.get("STUB_TOOLS") else list(DEFAULT_TOOLS)
page_size = int(os.environ.get("STUB_PAGE_SIZE", "0")) or max(len(tools), 1)
calls = {"n": 0}


def send(obj):
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()


def tools_list(mid, params):
    mode = os.environ.get("STUB_LIST", "")
    if mode == "hang":
        return
    if mode == "error":
        send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32042, "message": "stub tools/list exploded"}})
        return
    start = int(params.get("cursor") or 0)
    result = {"tools": tools[start:start + page_size]}
    if start + page_size < len(tools):
        result["nextCursor"] = str(start + page_size)
    send({"jsonrpc": "2.0", "id": mid, "result": result})


def tools_call(mid, params):
    name = params.get("name")
    args = params.get("arguments")
    log = os.environ.get("STUB_CALL_LOG")
    if log:
        with open(log, "a") as f:
            f.write(json.dumps({"name": name, "arguments": args}) + "\n")
    calls["n"] += 1
    if calls["n"] == 1 and os.environ.get("STUB_LIST_CHANGED") == "1":
        tools.append({"name": "extra", "description": "Added later", "inputSchema": {"type": "object"}})
        send({"jsonrpc": "2.0", "method": "notifications/tools/list_changed"})
    text = "%s:%s" % (name, json.dumps(args, sort_keys=True))
    send({"jsonrpc": "2.0", "id": mid, "result": {"content": [{"type": "text", "text": text}], "isError": False}})


for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    msg = json.loads(line)
    method, mid, params = msg.get("method"), msg.get("id"), msg.get("params") or {}
    if mid is None:
        continue
    if method == "initialize":
        time.sleep(float(os.environ.get("STUB_INIT_DELAY", "0")))
        send({"jsonrpc": "2.0", "id": mid, "result": {
            "protocolVersion": params.get("protocolVersion"),
            "capabilities": {"tools": {"listChanged": True}},
            "serverInfo": {"name": "sa305-stub", "version": "0"}}})
    elif method == "tools/list":
        tools_list(mid, params)
    elif method == "tools/call":
        tools_call(mid, params)
    else:
        send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "Method not found"}})
