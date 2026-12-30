"""Fake stdio MCP server for D-307 era detection tests.

argv[1] mode:
  "discover_ok_old"     - server/discover -> supportedVersions ["2025-06-18"] (legacy)
  "discover_err_method" - server/discover -> -32601 method not found (legacy)
  "discover_err_params" - server/discover -> -32602 invalid params (legacy)
  "discover_err_unsupported_old"
                        - server/discover -> -32022 with supportedVersions ["2025-06-18"] (legacy)
  "discover_err_unsupported_none"
                        - server/discover -> -32022 with supportedVersions [] (no ommd version -> error, no initialize)
  "discover_hang"       - never answers server/discover (timeout -> legacy)
  "discover_exit"       - exits on first request that is not initialize (AC-5)
  "discover_ok_new"     - server/discover -> supportedVersions ["2026-07-28"] (modern, batch 1 uses initialize)
FAKE_MCP_SPAWN_LOG env: one line per process start.
FAKE_MCP_METHOD_LOG env: each received method (one per line) is appended.
"""
import json
import os
import sys

MODE = sys.argv[1] if len(sys.argv) > 1 else "discover_ok_old"
log = os.environ.get("FAKE_MCP_SPAWN_LOG")
if log:
    with open(log, "a") as f:
        f.write("spawn\n")
method_log = os.environ.get("FAKE_MCP_METHOD_LOG")

# discover_exit：第一個請求若不是 initialize 就結束行程（AC-5）。
discover_exit_first = True


def send(obj):
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()


for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    msg = json.loads(line)
    method = msg.get("method")
    mid = msg.get("id")

    if method_log and method:
        with open(method_log, "a") as f:
            f.write(method + "\n")

    # AC-5：第一個請求不是 initialize 就結束行程。
    if discover_exit_first:
        discover_exit_first = False
        if MODE == "discover_exit" and method != "initialize":
            sys.exit(3)

    # Notifications have no id.
    if mid is None:
        if method == "notifications/initialized":
            pass
        continue

    if method == "initialize":
        send({
            "jsonrpc": "2.0",
            "id": mid,
            "result": {
                "protocolVersion": msg.get("params", {}).get("protocolVersion", "2025-06-18"),
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "discover-fake", "version": "0"},
            },
        })
        continue

    if method == "tools/list":
        send({"jsonrpc": "2.0", "id": mid, "result": {"tools": [{"name": "echo", "inputSchema": {"type": "object"}}]}})
        continue

    if method == "tools/call":
        name = (msg.get("params") or {}).get("name")
        args = (msg.get("params") or {}).get("arguments") or {}
        text = args.get("text", "")
        if name == "echo":
            send({"jsonrpc": "2.0", "id": mid, "result": {"content": [{"type": "text", "text": text}], "isError": False}})
        else:
            send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32602, "message": "unknown tool"}})
        continue

    if method != "server/discover":
        # Unknown/first non-initialize request.
        if MODE == "discover_exit":
            sys.exit(3)
        send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "Method not found"}})
        continue

    # server/discover handling.
    if MODE == "discover_ok_old":
        send({"jsonrpc": "2.0", "id": mid, "result": {"supportedVersions": ["2025-06-18"]}})
    elif MODE == "discover_err_method":
        send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "Method not found"}})
    elif MODE == "discover_err_params":
        send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32602, "message": "Invalid params"}})
    elif MODE == "discover_err_unsupported_old":
        send({
            "jsonrpc": "2.0",
            "id": mid,
            "error": {"code": -32022, "message": "Unsupported protocol version",
                      "data": {"supportedVersions": ["2025-06-18"]}},
        })
    elif MODE == "discover_err_unsupported_none":
        send({
            "jsonrpc": "2.0",
            "id": mid,
            "error": {"code": -32022, "message": "Unsupported protocol version",
                      "data": {"supportedVersions": []}},
        })
    elif MODE == "discover_hang":
        # Never respond.
        pass
    elif MODE == "discover_ok_new":
        send({"jsonrpc": "2.0", "id": mid, "result": {"supportedVersions": ["2026-07-28"]}})
