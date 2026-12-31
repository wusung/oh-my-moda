"""D-098 會話測試用的 stdio MCP 伺服器：推送時間由測試控制。

argv[1] 紀錄檔：收到的每則訊息一行 JSON（method、params）；送出事件後另記一行 `sent`。
收到 `events/stream` 先確認。之後出現 `<紀錄檔>.push` 就推送一個事件，出現 `<紀錄檔>.exit` 就結束行程。
收到 `notifications/cancelled` 之後仍照樣推送，測試才能證明是 ommd 不再交付。
"""
import json
import os
import sys
import threading
import time

LOG = sys.argv[1]
SUBSCRIPTION = "io.modelcontextprotocol/subscriptionId"
EVENTS = {"io.modelcontextprotocol/events": {}}
BUILD = {
    "name": "build.finished",
    "description": "A build has completed",
    "inputSchema": {"type": "object", "properties": {"branch_filter": {"type": "string"}}},
    "delivery": ["push"],
}
RESULTS = {
    "server/discover": {"supportedVersions": ["2026-07-28"], "capabilities": {"tools": {}, "extensions": EVENTS}},
    "tools/list": {"tools": [{"name": "echo", "description": "Echo", "inputSchema": {"type": "object"}}]},
    "events/list": {"events": [BUILD]},
}
lock = threading.Lock()


def send(message):
    with lock:
        print(json.dumps({"jsonrpc": "2.0", **message}), flush=True)


def record(method, params):
    with lock, open(LOG, "a") as log:
        log.write(json.dumps({"method": method, "params": params}) + "\n")


def notify(stream, kind, **params):
    send({"method": f"notifications/events/{kind}", "params": {**params, "_meta": {SUBSCRIPTION: stream}}})


def push_when_asked(stream):
    while not os.path.exists(LOG + ".push"):
        if os.path.exists(LOG + ".exit"):
            os._exit(0)
        time.sleep(0.01)
    data = {"branch": "main", "note": "EVENT-SENTINEL"}
    notify(stream, "event", eventId="e1", name="build.finished", timestamp="2026-12-31T00:00:00Z", data=data, cursor="c1")
    record("sent", {})


for line in sys.stdin:
    if not line.strip():
        continue
    message = json.loads(line)
    method, request = message.get("method"), message.get("id")
    record(method, message.get("params") or {})
    if request is None:
        continue
    if method == "events/stream":
        notify(request, "active", cursor="c0", truncated=False, heartbeatMs=30000)
        threading.Thread(target=push_when_asked, args=(request,), daemon=True).start()
    elif method in RESULTS:
        send({"id": request, "result": {"resultType": "complete", **RESULTS[method]}})
    else:
        send({"id": request, "error": {"code": -32601, "message": "Method not found"}})
