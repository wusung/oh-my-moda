"""D-098 訂閱測試用的 stdio MCP 伺服器（MCP 2026-07-28，宣告事件擴充）。

argv[1] 行為（第 n 次指收到第 n 個 `events/stream` 或 `events/poll`，從 1 起）：
  push        確認 c0、事件 e1（c1）、重複的 e1、事件 e2（c2）、暫時錯誤、心跳 c3，之後保持開啟
  reject      回錯誤 -32024
  terminated  確認後送 notifications/events/terminated
  reopen      第 1 次：確認 c0、事件 e1（c1）、心跳 c2、結束；第 2 次：確認（truncated、c9）、重複的 e1、事件 e3，保持開啟
  no_cursor   第 1 次：確認與事件 e1 都沒有 cursor、結束；第 2 次：確認（truncated）、事件 e2，保持開啟
  crash       確認後結束行程
  echo        確認，再送一個事件，`data.name` 是訂閱的事件名稱；`subscriptionId` 用字串
  flood       第 1 次：確認後連續送 1000 個事件，不結束；第 2 次：確認、事件 after，保持開啟
  no_confirm  每次都不確認就正常結束
  silent      收下 `events/stream`，什麼都不送
  poll        第 1 次：沒有事件、p1；第 2 次：事件 a、p2、hasMore；第 3 次：重複的 a 與事件 b、p3、truncated；之後沒有事件
  poll_reject 第 1 次成功；第 2 次回錯誤 -32024
  poll_flaky  第 1、2 次回錯誤 -32603；第 3 次成功；第 4 次有事件 a；之後沒有事件
  poll_down   每次都回錯誤 -32603
argv[2] 紀錄檔：收到的每則訊息一行 JSON（id、method、params、at 秒）
"""
import json
import sys
import time

MODE, LOG = sys.argv[1], sys.argv[2]
SUBSCRIPTION = "io.modelcontextprotocol/subscriptionId"
count = 0


def send(message):
    print(json.dumps({"jsonrpc": "2.0", **message}), flush=True)


def notify(stream, kind, **params):
    send({"method": f"notifications/events/{kind}", "params": {**params, "_meta": {SUBSCRIPTION: stream}}})


def occurrence(event_id, name="build.finished", **more):
    return {"eventId": event_id, "name": name, "timestamp": "2026-12-31T00:00:00Z", "data": {"name": name, "id": event_id}, **more}


def finish(stream):
    send({"id": stream, "result": {"resultType": "complete", "_meta": {SUBSCRIPTION: stream}}})


def fail(request, code, message):
    send({"id": request, "error": {"code": code, "message": message}})


def stream(request, params, n):
    if MODE == "reject":
        fail(request, -32024, "Forbidden")
    elif MODE == "terminated":
        notify(request, "active", cursor="c0", heartbeatMs=30000)
        notify(request, "terminated", error={"code": -32024, "message": "Access revoked"})
    elif MODE == "push":
        notify(request, "active", cursor="c0", truncated=False, heartbeatMs=30000)
        notify(request, "event", **occurrence("e1", cursor="c1"))
        notify(request, "event", **occurrence("e1", cursor="c1"))
        notify(request, "event", **occurrence("e2", cursor="c2"))
        notify(request, "error", error={"code": -32603, "message": "UpstreamError"})
        notify(request, "heartbeat", cursor="c3")
    elif MODE == "reopen" and n == 1:
        notify(request, "active", cursor="c0", heartbeatMs=30000)
        notify(request, "event", **occurrence("e1", cursor="c1"))
        notify(request, "heartbeat", cursor="c2")
        finish(request)
    elif MODE == "reopen":
        notify(request, "active", cursor="c9", truncated=True, heartbeatMs=30000)
        notify(request, "event", **occurrence("e1", cursor="c10"))
        notify(request, "event", **occurrence("e3", cursor="c11"))
    elif MODE == "no_cursor" and n == 1:
        notify(request, "active", heartbeatMs=30000)
        notify(request, "event", **occurrence("e1"))
        finish(request)
    elif MODE == "no_cursor":
        notify(request, "active", truncated=True, heartbeatMs=30000)
        notify(request, "event", **occurrence("e2"))
    elif MODE == "crash":
        notify(request, "active", cursor="c0", heartbeatMs=30000)
        sys.exit(3)
    elif MODE == "flood" and n == 1:
        notify(request, "active", cursor="c0", heartbeatMs=30000)
        for i in range(1000):
            notify(request, "event", **occurrence(f"f{i}", cursor=f"c{i}"))
    elif MODE == "flood":
        notify(request, "active", cursor="c9", heartbeatMs=30000)
        notify(request, "event", **occurrence("after", cursor="c10"))
    elif MODE == "no_confirm":
        finish(request)
    elif MODE == "echo":
        notify(str(request), "active", cursor="c0", heartbeatMs=30000)
        notify(str(request), "event", **occurrence("same-id", name=params["name"], cursor="c1"))


def poll(request, n):
    def answer(events, cursor, **more):
        page = {"events": events, "cursor": cursor, "truncated": False, "hasMore": False, "nextPollMs": 1, **more}
        send({"id": request, "result": {"resultType": "complete", **page}})

    if MODE == "poll_down" or (MODE == "poll_flaky" and n <= 2):
        fail(request, -32603, "UpstreamError")
    elif MODE == "poll_reject" and n == 2:
        fail(request, -32024, "Access revoked")
    elif MODE == "poll" and n == 2:
        answer([occurrence("a")], "p2", hasMore=True, nextPollMs=60000)
    elif MODE == "poll" and n == 3:
        answer([occurrence("a"), occurrence("b")], "p3", truncated=True)
    elif MODE == "poll_flaky" and n == 4:
        answer([occurrence("a")], "p4")
    else:
        answer([], f"p{n}")


for line in sys.stdin:
    if not line.strip():
        continue
    message = json.loads(line)
    method, params, request = message.get("method"), message.get("params") or {}, message.get("id")
    with open(LOG, "a") as log:
        log.write(json.dumps({"id": request, "method": method, "params": params, "at": time.time()}) + "\n")
    if request is None:
        continue
    if method == "server/discover":
        extensions = {"io.modelcontextprotocol/events": {}}
        found = {"supportedVersions": ["2026-07-28"], "capabilities": {"tools": {}, "extensions": extensions}}
        send({"id": request, "result": {"resultType": "complete", **found}})
    elif method == "tools/call":
        send({"id": request, "result": {"resultType": "complete", "content": [{"type": "text", "text": "hi"}], "isError": False}})
    elif method == "events/stream":
        count += 1
        stream(request, params, count)
    elif method == "events/poll":
        count += 1
        poll(request, count)
    else:
        fail(request, -32601, "Method not found")
