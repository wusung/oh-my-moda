"""Fake stdio MCP server for D-307 era detection tests.

argv[1] mode:
  "discover_ok_old"     - server/discover -> supportedVersions ["2025-06-18"] (legacy)
  "discover_err_method" - server/discover -> -32601 method not found (legacy)
  "discover_err_params" - server/discover -> -32602 invalid params (legacy)
  "discover_err_unknown" - server/discover -> -32000 generic error (legacy)
  "discover_err_unsupported_old"  - server/discover -> -32022 data.supported ["2025-06-18"]
  "discover_err_unsupported_2025_11_25"  - ... ["2025-11-25"]
  "discover_err_unsupported_2027_01_01"  - ... ["2027-01-01"] (incompatible)
  "discover_err_unsupported_none"  - ... []
  "discover_err_unsupported_new"  - server/discover -> -32022, data.supported ["2026-07-28"] (new version)
  "discover_hang"       - never answers server/discover (timeout -> legacy)
  "hang_all"            - never answers any request (AC-4 error)
  "discover_exit"       - exits on first request that is not initialize (AC-5)
  "discover_exit_always" - exits on any request (two consecutive exits -> error, AC-5)
  "discover_exit_with_stderr" - like discover_exit_always, writes fixed stderr before exit
  "discover_ok_new"     - server/discover -> full DiscoverResult with 2026-07-28 (modern)
  "discover_new_input_required" - like discover_ok_new; tools/call echo returns input_required (AC-8)
  "discover_late"       - answers initialize first, then the pending server/discover (AC-4 late probe)
  "discover_slow_start" - sleeps 1s at startup; first request must be initialize else exit (A.4 legacy slow start)
  "discover_slow_new"   - sleeps 2.5s at startup; initialize returns -32601, server/discover returns 2026-07-28 (A.4 modern slow start)
  "discover_slow_new_second" - like discover_slow_new, but sleeps 2.5s only on 2nd spawn (AC-7 cached Modern full startup time)
  "discover_listen"     - server/discover -> {\"tools\": {\"listChanged\": true}}; on subscriptions/listen -> notifications/subscriptions/acknowledged, then on first tools/call -> notifications/tools/list_changed with subscriptionId; tools/list adds \"extra\"
  "discover_listen_false" - server/discover -> {\"tools\": {\"listChanged\": false}}; no subscriptions/listen
  "discover_listen_error" - server/discover -> listChanged: true; on subscriptions/listen -> -32601
  "discover_listen_closed" - server/discover -> listChanged: true, resultType: \"complete\"; on subscriptions/listen -> resultType: \"complete\"
  "discover_no_meta"    - requests without params._meta (except server/discover) get -32602 (AC-2)
  "hang_init_by_spawn"  - by cross-process spawn count: 1st normal, 2nd never answers initialize, 3rd normal (cache clear)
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
        f.write("spawn\\n")
line_log = os.environ.get("FAKE_MCP_LINE_LOG")
pid_file = os.environ.get("FAKE_MCP_PID_FILE")
if pid_file:
    with open(pid_file, "a") as f:
        f.write(str(os.getpid()) + "\\n")
stderr_log = os.environ.get("FAKE_MCP_STDERR_LOG")
spawn_count_file = os.environ.get("FAKE_MCP_SPAWN_COUNT_FILE")

discover_exit_first = True
discover_late_pending_id = None
discover_slow_start_first = True
call_count = 0

def send(obj):
    sys.stdout.write(json.dumps(obj) + "\\n")
    sys.stdout.flush()

def write_stderr(text):
    if stderr_log:
        with open(stderr_log, "a") as f:
            f.write(text + "\\n")
    sys.stderr.write(text + "\\n")
    sys.stderr.flush()

def next_spawn_count():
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

if MODE == "discover_slow_new" and current_spawn_count == 1:
    time.sleep(2.5)
if MODE == "discover_slow_new_second" and current_spawn_count == 2:
    time.sleep(2.5)

def has_meta(params):
    return (
        isinstance(params, dict)
        and isinstance(params.get("_meta"), dict)
        and "io.modelcontextprotocol/protocolVersion" in params["_meta"]
        and "io.modelcontextprotocol/clientCapabilities" in params["_meta"]
        and "io.modelcontextprotocol/clientInfo" in params["_meta"]
    )

for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    if line_log:
        with open(line_log, "a") as f:
            f.write(line + "\\n")
    msg = json.loads(line)
    method = msg.get("method")
    mid = msg.get("id")
    params = msg.get("params") or {}

    if MODE in ("discover_exit_always", "discover_exit_with_stderr"):
        if MODE == "discover_exit_with_stderr":
            write_stderr("fake server fixed stderr message before exit")
        sys.exit(3)

    if discover_exit_first:
        discover_exit_first = False
        if MODE == "discover_exit" and method != "initialize":
            sys.exit(3)

    if MODE == "discover_slow_start" and discover_slow_start_first:
        discover_slow_start_first = False
        if method != "initialize":
            sys.exit(3)

    if MODE == "discover_no_meta" and method != "server/discover" and not has_meta(params):
        send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32602, "message": "Invalid params"}})
        continue

    if mid is None:
        continue

    if method == "initialize":
        if MODE == "hang_all":
            pass
        elif MODE == "hang_init_by_spawn" and current_spawn_count == 2:
            pass
        elif MODE in ("discover_slow_new", "discover_slow_new_second"):
            send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "Method not found"}})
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
                send({
                    "jsonrpc": "2.0",
                    "id": discover_late_pending_id,
                    "result": {"supportedVersions": ["2025-06-18"]},
                })
                write_stderr("discover_late answered")
                discover_late_pending_id = None
        continue

    if method == "tools/list":
        if MODE == "discover_listen":
            send({
                "jsonrpc": "2.0",
                "id": mid,
                "result": {
                    "tools": [
                        {"name": "echo", "inputSchema": {"type": "object"}},
                        {"name": "extra", "inputSchema": {"type": "object"}},
                    ]
                },
            })
        else:
            send({"jsonrpc": "2.0", "id": mid, "result": {"tools": [{"name": "echo", "inputSchema": {"type": "object"}}]}})
        continue

    if method == "tools/call":
        call_count += 1
        name = params.get("name")
        args = params.get("arguments") or {}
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
            elif MODE == "discover_listen" and call_count == 1:
                # First tools/call: send notifications/tools/list_changed
                send({"jsonrpc": "2.0", "method": "notifications/tools/list_changed", "params": {"subscriptionId": mid}})
                send({"jsonrpc": "2.0", "id": mid, "result": {"content": [{"type": "text", "text": text}], "isError": False}})
            else:
                send({"jsonrpc": "2.0", "id": mid, "result": {"content": [{"type": "text", "text": text}], "isError": False}})
        else:
            send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32602, "message": "unknown tool"}})
        continue

    if method == "server/discover":
        if MODE == "discover_late":
            discover_late_pending_id = mid
            continue

        if MODE == "discover_ok_old":
            send({"jsonrpc": "2.0", "id": mid, "result": {"supportedVersions": ["2025-06-18"]}})
        elif MODE in ("discover_ok_new", "discover_new_input_required", "discover_slow_new", "discover_slow_new_second", "discover_listen_false", "discover_no_meta"):
            send({
                "jsonrpc": "2.0",
                "id": mid,
                "result": {
                    "resultType": "complete",
                    "supportedVersions": ["2026-07-28"],
                    "capabilities": {"tools": {}},
                    "instructions": "INSTRUCTIONS-D307",
                    "_meta": {"io.modelcontextprotocol/serverInfo": {"name": "discover-fake-new", "version": "1"}},
                },
            })
        elif MODE == "discover_listen":
            send({
                "jsonrpc": "2.0",
                "id": mid,
                "result": {
                    "resultType": "complete",
                    "supportedVersions": ["2026-07-28"],
                    "capabilities": {"tools": {"listChanged": true}},
                    "instructions": "INSTRUCTIONS-D307",
                    "_meta": {"io.modelcontextprotocol/serverInfo": {"name": "discover-fake-new", "version": "1"}},
                },
            })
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
                "error": {"code": -32022, "message": "Unsupported protocol version", "data": {"supported": ["2025-06-18"]}},
            })
        elif MODE == "discover_err_unsupported_2025_11_25":
            send({
                "jsonrpc": "2.0",
                "id": mid,
                "error": {"code": -32022, "message": "Unsupported protocol version", "data": {"supported": ["2025-11-25"]}},
            })
        elif MODE == "discover_err_unsupported_2027_01_01":
            send({
                "jsonrpc": "2.0",
                "id": mid,
                "error": {"code": -32022, "message": "Unsupported protocol version", "data": {"supported": ["2027-01-01"]}},
            })
        elif MODE == "discover_err_unsupported_none":
            send({
                "jsonrpc": "2.0",
                "id": mid,
                "error": {"code": -32022, "message": "Unsupported protocol version", "data": {"supported": []}},
            })
        elif MODE == "discover_err_unsupported_new":
            send({
                "jsonrpc": "2.0",
                "id": mid,
                "error": {"code": -32022, "message": "Unsupported protocol version", "data": {"supported": ["2026-07-28"]}},
            })
        elif MODE == "hang_all":
            pass
        continue

    if method == "subscriptions/listen":
        if MODE == "discover_listen":
            # First subscriptions/listen -> acknowledgment notification; also record subscription id
            send({"jsonrpc": "2.0", "method": "notifications/subscriptions/acknowledged", "params": {"subscriptionId": mid}})
            discover_late_pending_id = mid
        elif MODE == "discover_listen_error":
            send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "Method not found"}})
        elif MODE == "discover_listen_closed":
            send({"jsonrpc": "2.0", "id": mid, "result": {"resultType": "complete"}})
        continue

    if MODE == "discover_exit":
        sys.exit(3)
    send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "Method not found"}})