"""Stdio MCP server for D-252 tests (run with python3 -I): argv[1] is a trigger file.

Once the file exists, 40 `notifications/message` events (EV-00 … EV-39) are sent 8 ms apart.
"""
import json
import os
import sys
import threading
import time

lock = threading.Lock()


def send(obj):
    with lock:
        sys.stdout.write(json.dumps(dict(obj, jsonrpc="2.0")) + "\n")
        sys.stdout.flush()


def events():
    while not os.path.exists(sys.argv[1]):
        time.sleep(0.005)
    for i in range(40):
        send({"method": "notifications/message", "params": {"level": "info", "data": "EV-%02d" % i}})
        time.sleep(0.008)


threading.Thread(target=events, daemon=True).start()
for line in sys.stdin:
    request = json.loads(line)
    if "id" not in request:
        continue
    if request["method"] == "initialize":
        result = {"protocolVersion": request["params"]["protocolVersion"], "capabilities": {"tools": {}, "logging": {}},
                  "serverInfo": {"name": "events", "version": "1"}}
    elif request["method"] == "tools/list":
        result = {"tools": [{"name": "echo", "inputSchema": {"type": "object"}}]}
    else:
        result = {}
    send({"id": request["id"], "result": result})
