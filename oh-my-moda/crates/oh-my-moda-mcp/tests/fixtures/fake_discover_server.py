"""Fake stdio MCP server for D-307 era detection tests.

argv[1] mode:
  "discover_ok_old"     - server/discover -> supportedVersions ["2025-06-18"] (legacy)
  "discover_err_method" - server/discover -> -32601 method not found (legacy)
  "discover_err_params" - server/discover -> -32602 invalid params (legacy)
  "discover_err_unknown" - server/discover -> -32000 generic error (legacy, AC-3)
  "discover_err_unsupported_old"
                        - server/discover -> -32022 with data.supported ["2025-06-18"] (legacy)
  "discover_err_unsupported_2025_11_25"
                        - server/discover -> -32022 with data.supported ["2025-11-25"] (legacy: old version)
  "discover_err_unsupported_2027_01_01"
                        - server/discover -> -32022 with data.supported ["2027-01-01"] (incompatible: only future)
  "discover_err_unsupported_none"
                        - server/discover -> -32022 with data.supported [] (incompatible: empty, no initialize)
  "discover_hang"       - never answers server/discover (timeout -> legacy)
  "hang_all"            - never answers any request (probe and initialize both time out, AC-4 error)
  "discover_exit"       - exits on first request that is not initialize (AC-5)
  "discover_exit_always" - exits on any request (two consecutive exits -> error, AC-5)
  "discover_ok_new"     - server/discover -> supportedVersions ["2026-07-28"] (modern, batch 1 uses initialize)
  "discover_late"       - answers server/discover only after initialize arrives (AC-4 late probe)
FAKE_MCP_SPAWN_LOG env: one line per process start.
FAKE_MCP_LINE_LOG env: each received full JSON line is appended (one per line).
"""
import json
import os
import sys

MODE = sys.argv[1] if len(sys.argv) > 1 else "discover_ok_old"
log = os.environ.get("FAKE_MCP_SPAWN_LOG")
if log:
    with open(log, "a") as f:
        f.write("spawn\n")
line_log = os.environ.get("FAKE_MCP_LINE_LOG")

# discover_exit: first request that is not initialize ends the process.
discover_exit_first = True
# discover_late: don't answer server/discover until an initialize has arrived.
discover_late_initialized = False


def send(obj):
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()


for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    if line_log:
        with open(line_log, "a") as f:
            f.write(line + "\n")
    msg = json.loads(line)
    method = msg.get("method")
    mid = msg.get("id")

    # discover_exit_always: any request ends the process (two consecutive exits -> error).
    if MODE == "discover_exit_always":
        sys.exit(3)

    # AC-5: first request that is not initialize ends the process.
    if discover_exit_first:
        discover_exit_first = False
        if MODE == "discover_exit" and method != "initialize":
            sys.exit(3)

    # Notifications have no id.
    if mid is None:
        if method == "notifications/initialized":
            discover_late_initialized = True
        continue

    if method == "initialize":
        if MODE == "hang_all":
            pass  # never respond
        else:
            discover_late_initialized = True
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
        if MODE == "discover_exit":
            sys.exit(3)
        send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "Method not found"}})
        continue

    # server/discover handling.
    if MODE == "discover_late":
        # Only answer after initialize has arrived; otherwise hang.
        if not discover_late_initialized:
            pass  # never respond
        else:
            send({"jsonrpc": "2.0", "id": mid, "result": {"supportedVersions": ["2025-06-18"]}})
        continue

    if MODE == "discover_ok_old":
        send({"jsonrpc": "2.0", "id": mid, "result": {"supportedVersions": ["2025-06-18"]}})
    elif MODE == "discover_err_method":
        send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "Method not found"}})
    elif MODE == "discover_err_params":
        send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32602, "message": "Invalid params"}})
    elif MODE == "discover_err_unknown":
        send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32000, "message": "Internal error"}})
    elif MODE == "discover_err_unsupported_old":
        send({
            "jsonrpc": "2.0",
            "id": mid,
            "error": {"code": -32022, "message": "Unsupported protocol version",
                      "data": {"supported": ["2025-06-18"]}},
        })
    elif MODE == "discover_err_unsupported_2025_11_25":
        send({
            "jsonrpc": "2.0",
            "id": mid,
            "error": {"code": -32022, "message": "Unsupported protocol version",
                      "data": {"supported": ["2025-11-25"]}},
        })
    elif MODE == "discover_err_unsupported_2027_01_01":
        send({
            "jsonrpc": "2.0",
            "id": mid,
            "error": {"code": -32022, "message": "Unsupported protocol version",
                      "data": {"supported": ["2027-01-01"]}},
        })
    elif MODE == "discover_err_unsupported_none":
        send({
            "jsonrpc": "2.0",
            "id": mid,
            "error": {"code": -32022, "message": "Unsupported protocol version",
                      "data": {"supported": []}},
        })
    elif MODE == "discover_ok_new":
        send({"jsonrpc": "2.0", "id": mid, "result": {"supportedVersions": ["2026-07-28"]}})
    elif MODE == "hang_all":
        pass  # never answer server/discover either
