"""D-098 訂閱測試用的 stdio MCP 伺服器。

argv[1] 行為：
  push    宣告 build.finished（delivery: ["push"]）；events/stream 回應後推送 active 與一個事件
  end     宣告 build.finished；events/stream 回應後推送 active，隨即結束行程（stdout 關閉），
          導致訂閱停止
argv[2] 紀錄檔：收到的每個請求各一行 JSON（method、params）
"""
import json
import sys

MODE, LOG = sys.argv[1], sys.argv[2]

EVENTS = {"io.modelcontextprotocol/events": {}}

BUILD = {
    "name": "build.finished",
    "title": "Build finished",
    "description": "A build has completed",
    "inputSchema": {"type": "object", "properties": {"branch_filter": {"type": "string"}}},
    "payloadSchema": {"type": "object", "properties": {"exit_status": {"type": "integer"}}},
    "delivery": ["push"],
}


def answer(method, params):
    if method == "server/discover":
        return {"supportedVersions": ["2026-07-28"], "capabilities": {"tools": {}, "extensions": EVENTS}}
    if method == "initialize":
        return {
            "protocolVersion": "2026-07-28",
            "capabilities": {"tools": {}, "extensions": EVENTS},
            "serverInfo": {"name": "subscribe-test", "version": "1"},
        }
    if method == "tools/list":
        return {"tools": [{"name": "echo", "description": "Echo", "inputSchema": {"type": "object"}}]}
    if method == "events/list":
        return {"events": [BUILD]}
    return None


event_id = 0


def push_events(out):
    """推送 active 與一個 build.finished 事件。"""
    global event_id
    event_id += 1
    out.write(json.dumps({
        "jsonrpc": "2.0",
        "method": "notifications/events/active",
        "params": {"heartbeatMs": 30000},
    }) + "\n")
    out.flush()
    out.write(json.dumps({
        "jsonrpc": "2.0",
        "method": "notifications/events/build.finished",
        "params": {
            "eventId": f"evt-{event_id}",
            "name": "build.finished",
            "timestamp": "2026-12-31T00:00:00Z",
            "data": {"branch": "main", "exit_status": 0},
        },
    }) + "\n")
    out.flush()


for line in sys.stdin:
    if not line.strip():
        continue
    message = json.loads(line)
    method, params = message.get("method"), message.get("params") or {}
    with open(LOG, "a") as log:
        log.write(json.dumps({"method": method, "params": params}) + "\n")
    if "id" not in message:
        continue
    reply = {"jsonrpc": "2.0", "id": message["id"]}
    result = answer(method, params)
    if result is None:
        reply["error"] = {"code": -32601, "message": "Method not found"}
    else:
        reply["result"] = {"resultType": "complete", **result}
    print(json.dumps(reply), flush=True)
    if method == "events/stream":
        push_events(sys.stdout)
        if MODE == "end":
            sys.stdout.close()
            break
