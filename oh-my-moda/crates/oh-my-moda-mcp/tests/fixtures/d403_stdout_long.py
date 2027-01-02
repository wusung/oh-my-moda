"""D-403 fixture: stdio server that replies to `tools/call` with one JSON line
longer than 16 MiB, triggering the stdout single-line limit.

Handles `initialize` + `notifications/initialized` so the client handshake
completes, then answers `tools/call echo` with a result whose single line
exceeds MAX_LINE_BYTES (16 MiB). The reader task must abort the connection
while the request waiter is in flight.
"""
import json
import sys

LONG = 16 * 1024 * 1024 + 1  # 16 MiB + 1 byte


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
    if method == "initialize":
        send({
            "jsonrpc": "2.0",
            "id": mid,
            "result": {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "serverInfo": {"name": "d403-stdout-long", "version": "0"},
            },
        })
    elif method == "notifications/initialized":
        pass
    elif method == "tools/call" and mid is not None:
        send({
            "jsonrpc": "2.0",
            "id": mid,
            "result": {
                "content": [{"type": "text", "text": "x" * LONG}],
                "isError": False,
            },
        })
