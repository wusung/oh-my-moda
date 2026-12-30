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
  "discover_exit_with_stderr" - like discover_exit_always, writes fixed stderr before exit
  "discover_ok_new"     - server/discover -> supportedVersions ["2026-07-28"] (modern, batch 1 uses initialize)
  "discover_late"       - answers initialize first, then the pending server/discover (AC-4 late probe)
  "discover_slow_start" - sleeps 1 s at startup before reading; first non-initialize request ends process (A.4 slow start)
  "hang_init_by_spawn"  - by cross-process spawn count file: 1st normal, 2nd never answers initialize, 3rd normal (cache clear)
FAKE_MCP_SPAWN_LOG env: one line per process start.
FAKE_MCP_LINE_LOG env: each received full JSON line is appended (one per line).
FAKE_MCP_PID_FILE env: writes its pid at start (one per line).
FAKE_MCP_STDERR_LOG env: appends fixed text to stderr before exiting (for discover_exit_with_stderr).
FAKE_MCP_SPAWN_COUNT_FILE env: cross-process spawn counter file for hang_init_by_spawn.
"""
import json
import os
import sys
import time

MODE = sys.argv[1] if len(sys.argv) > 1 else "discover_ok_old"
log = os.environ.get("FAKE_MCP_SPAWN_LOG")
if log:
    with open(log, "a") as f:
        f.write("spawn\n")
line_log = os.environ.get("FAKE_MCP_LINE_LOG")
pid_file = os.environ.get("FAKE_MCP_PID_FILE")
if pid_file:
    with open(pid_file, "a") as f:
        f.write(str(os.getpid()) + "\n")
stderr_log = os.environ.get("FAKE_MCP_STDERR_LOG")
spawn_count_file = os.environ.get("FAKE_MCP_SPAWN_COUNT_FILE")

# discover_exit: first request that is not initialize ends the process.
discover_exit_first = True
# discover_late: remember pending server/discover id; answer initialize first, then it.
discover_late_pending_id = None
# discover_slow_start: sleep once at startup before reading; first request must be initialize else exit.
discover_slow_start_first = True


def send(obj):
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()


def write_stderr(text):
    if stderr_log:
        with open(stderr_log, "a") as f:
            f.write(text + "\n")
    sys.stderr.write(text + "\n")
    sys.stderr.flush()


def next_spawn_count():
    """跨行程的啟動次數計數（用於 hang_init_by_spawn）。"""
    if not spawn_count_file:
        return 0
    count = 0
    if os.path.exists(spawn_count_file):
        try:
            with open(spawn_count_file, "r") as f:
                count = int(f.read().strip() or "0")
        except Exception:
            count = 0
    count += 1
    try:
        with open(spawn_count_file, "w") as f:
            f.write(str(count))
    except Exception:
        pass
    return count


current_spawn_count = next_spawn_count()

# discover_slow_start: sleep once at startup before reading; first request must be initialize else exit.
if MODE == "discover_slow_start" and current_spawn_count == 1:
    time.sleep(1)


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

    # discover_exit_always / discover_exit_with_stderr: any request ends the process.
    if MODE in ("discover_exit_always", "discover_exit_with_stderr"):
        if MODE == "discover_exit_with_stderr":
            write_stderr("fake server fixed stderr message before exit")
        sys.exit(3)

    # AC-5: first request that is not initialize ends the process.
    if discover_exit_first:
        discover_exit_first = False
        if MODE == "discover_exit" and method != "initialize":
            sys.exit(3)

    # hang_init_by_spawn: second connection never answers initialize.
    if MODE == "hang_init_by_spawn" and current_spawn_count == 2 and method == "initialize":
        pass  # never respond

    # Notifications have no id.
    if mid is None:
        continue

    # discover_slow_start: first request must be initialize else exit.
    if MODE == "discover_slow_start" and discover_slow_start_first:
        discover_slow_start_first = False
        if method != "initialize":
            sys.exit(3)

    if method == "initialize":
        if MODE == "hang_all":
            pass  # never respond
        elif MODE == "hang_init_by_spawn" and current_spawn_count == 2:
            pass  # second connection: never answer initialize
        else:
            send({
                "jsonrpc": "2.0",
                "id": mid,
                "result": {
                    "protocolVersion": msg.get("params", {}).get("protocolVersion", "2025-06-18"),
                    "capabilities": {"tools": {}},
                    "serverInfo": {"name": "discover-fake", "version": "0"},
                },
            })
            if MODE == "discover_late" and discover_late_pending_id is not None:
                # Answer the pending server/discover immediately after initialize.
                send({
                    "jsonrpc": "2.0",
                    "id": discover_late_pending_id,
                    "result": {"supportedVersions": ["2025-06-18"]},
                })
                write_stderr("discover_late answered")
                discover_late_pending_id = None
        continue

    if method == "tools/list":
        send({"jsonrpc": "2.0", "id": mid, "result": {"tools": [{"name": "echo", "inputSchema": {"type": "object"}}]}})
        continue

    if method == "tools/call":
        name = (msg.get("params") or {}).get("name")
        args = (msg.get("params") or {}).get("arguments") or {}
        text = args.get("text", "")
        if name == "echo":
            if MODE == "discover_new_input_required":
                send({
                    "jsonrpc": "2.0",
                    "id": mid,
                    "result": {
                        "resultType": "input_required",
                        "inputRequests": [{"name": "extra", "prompt": "please provide more"}],
                    },
                })
            else:
                send({"jsonrpc": "2.0", "id": mid, "result": {"content": [{"type": "text", "text": text}], "isError": False}})
        else:
            send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32602, "message": "unknown tool"}})
        continue

    if method == "server/discover":
        if MODE == "discover_late":
            # Remember the pending id; answer it after initialize arrives.
            discover_late_pending_id = mid
            pass  # never respond yet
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
        elif MODE == "discover_new_input_required":
            send({"jsonrpc": "2.0", "id": mid, "result": {"supportedVersions": ["2026-07-28"]}})
        elif MODE == "hang_all":
            pass  # never answer server/discover either
        continue

    # Unknown method.
    if MODE == "discover_exit":
        sys.exit(3)
    send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "Method not found"}})
