"""D-098 測試用的 stdio MCP 伺服器。

argv[1] 行為：
  two_pages     新版，宣告事件；events/list 分兩頁，各一個事件
  webhook       新版，宣告事件；一頁兩個事件，其中一個只有 webhook
  no_ext        新版，沒有宣告事件
  old           舊版（server/discover 回 -32601），initialize 仍列出事件擴充
  events_error  新版，宣告事件，但 events/list 回 -32601
argv[2] 紀錄檔：收到的每個請求與通知各一行 JSON（method、params）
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
    "delivery": ["push", "webhook"],
    "_meta": {"hidden": True},
}
DEPLOY = {"name": "deploy.started", "description": "A deploy has started", "delivery": ["poll"]}
WEBHOOK = {"name": "webhook.only", "description": "Needs a public URL", "delivery": ["webhook"]}


def events_list(params):
    """events/list 的結果；`None` 表示回錯誤。"""
    if MODE == "webhook":
        return {"events": [BUILD, WEBHOOK]}
    if MODE == "two_pages" and params.get("cursor") is None:
        return {"events": [BUILD], "nextCursor": "page-2"}
    if MODE == "two_pages" and params["cursor"] == "page-2":
        return {"events": [DEPLOY]}
    return None


def answer(method, params):
    if method == "server/discover" and MODE != "old":
        extensions = {} if MODE == "no_ext" else EVENTS
        return {"supportedVersions": ["2026-07-28"], "capabilities": {"tools": {}, "extensions": extensions}}
    if method == "initialize" and MODE == "old":
        return {
            "protocolVersion": "2025-06-18",
            "capabilities": {"tools": {}, "extensions": EVENTS},
            "serverInfo": {"name": "old", "version": "1"},
        }
    if method == "tools/list":
        return {"tools": [{"name": "echo", "description": "Echo", "inputSchema": {"type": "object"}}]}
    if method == "events/list":
        return events_list(params)
    return None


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
