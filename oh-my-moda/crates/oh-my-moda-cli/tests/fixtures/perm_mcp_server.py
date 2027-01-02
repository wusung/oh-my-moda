"""Stdio MCP server for REQ-043 --permission-prompt-tool tests (run with python3 -I).

Tool `approve`: appends one JSON line (the call arguments) to PERM_LOG, then returns
{"behavior":"allow","updatedInput":<input>} when PERM_BEHAVIOR=allow, otherwise
{"behavior":"deny","message":PERM_MESSAGE}.
With PERM_BEHAVIOR=exit, asking about an MCP tool makes the process exit without answering
(other tools are allowed).
"""
import json
import os
import sys


def send(obj):
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()


def handle(msg):
    method, mid, params = msg.get("method"), msg.get("id"), msg.get("params") or {}
    if mid is None:
        return
    if method == "initialize":
        send({"jsonrpc": "2.0", "id": mid, "result": {
            "protocolVersion": params.get("protocolVersion"),
            "capabilities": {"tools": {}}, "serverInfo": {"name": "perm", "version": "0"}}})
    elif method == "tools/list":
        send({"jsonrpc": "2.0", "id": mid, "result": {"tools": [{"name": "approve", "inputSchema": {"type": "object"}}]}})
    elif method == "tools/call" and params.get("name") == "approve":
        args = params.get("arguments") or {}
        with open(os.environ["PERM_LOG"], "a") as f:
            f.write(json.dumps(args) + "\n")
        behavior = os.environ.get("PERM_BEHAVIOR")
        if behavior == "exit" and str(args.get("tool_name", "")).startswith("mcp__"):
            sys.exit(0)
        if behavior in ("allow", "exit"):
            answer = {"behavior": "allow", "updatedInput": args.get("input")}
        else:
            answer = {"behavior": "deny", "message": os.environ.get("PERM_MESSAGE", "PERM-TOOL-DENY")}
        send({"jsonrpc": "2.0", "id": mid, "result": {"content": [{"type": "text", "text": json.dumps(answer)}]}})
    else:
        send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "Method not found"}})


for line in sys.stdin:
    line = line.strip()
    if line:
        handle(json.loads(line))
