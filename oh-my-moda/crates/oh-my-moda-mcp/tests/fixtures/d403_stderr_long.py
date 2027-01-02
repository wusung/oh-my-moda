"""D-403 fixture: stdio server that writes one stderr line longer than 4 KiB
during `initialize`, then exits 0.

Handles `initialize` so the client handshake completes, writes a single stderr
line of 4 KiB + 100 bytes (terminated by newline) to verify stderr tail
truncation keeps only the first 4 KiB, then exits.
"""
import json
import sys

LONG = 4 * 1024 + 100  # 4 KiB + 100 bytes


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
        # One stderr line over 4 KiB, newline-terminated.
        sys.stderr.buffer.write(b"y" * LONG)
        sys.stderr.buffer.write(b"\n")
        sys.stderr.buffer.flush()
        send({
            "jsonrpc": "2.0",
            "id": mid,
            "result": {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "serverInfo": {"name": "d403-stderr-long", "version": "0"},
            },
        })
        sys.exit(0)
    elif method == "notifications/initialized":
        pass
