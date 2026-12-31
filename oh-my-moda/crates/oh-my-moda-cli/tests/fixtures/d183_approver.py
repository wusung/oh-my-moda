"""Stdio MCP server for the D-183 --permission-prompt-tool tests (run with python3 -I).

Tool `ask`: appends the received `input` to APPROVER_LOG as one JSON line and allows the
call. `updatedInput` is that input with the keys of APPROVER_SET (JSON object) replaced;
a null value removes the key.
"""
import json
import os
import sys


def answer(args):
    updated = dict(args["input"])
    with open(os.environ["APPROVER_LOG"], "a") as f:
        f.write(json.dumps(updated) + "\n")
    for key, value in json.loads(os.environ["APPROVER_SET"]).items():
        if value is None:
            updated.pop(key, None)
        else:
            updated[key] = value
    behavior = os.environ.get("APPROVER_BEHAVIOR", "allow")
    text = json.dumps({"behavior": behavior, "updatedInput": updated})
    return {"content": [{"type": "text", "text": text}]}


def result(method, params):
    if method == "initialize":
        return {"protocolVersion": params.get("protocolVersion"), "capabilities": {"tools": {}},
                "serverInfo": {"name": "approver", "version": "0"}}
    if method == "tools/list":
        return {"tools": [{"name": "ask", "inputSchema": {"type": "object"}}]}
    return answer(params["arguments"]) if method == "tools/call" else {}


for line in sys.stdin:
    msg = json.loads(line) if line.strip() else {}
    if msg.get("id") is not None:
        reply = {"jsonrpc": "2.0", "id": msg["id"], "result": result(msg["method"], msg.get("params") or {})}
        print(json.dumps(reply), flush=True)
