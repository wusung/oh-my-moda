"""Fake stdio MCP server for D-098 events/list tests.

argv[1] mode:
  "two_pages"    - events/list: 第一頁回一個事件並帶 nextCursor，第二頁（cursor=c2）再回一個事件；兩頁都帶 _meta
  "no_ext"       - 新版，capabilities.extensions 不含 io.modelcontextprotocol/events
  "old"          - server/discover 回 -32601；initialize 的 capabilities.extensions 仍含事件擴充（舊版）
  "events_error" - 新版並宣告事件，但 events/list 回 -32601
argv[2] 紀錄檔路徑：把收到的每個 method 逐行寫入（完整 JSON-RPC 行）
"""
import json
import sys

MODE = sys.argv[1] if len(sys.argv) > 1 else "two_pages"
LOG = sys.argv[2] if len(sys.argv) > 2 else None


def send(obj):
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()


def log(method, params=None):
    if LOG:
        line = {"method": method}
        if params is not None:
            line["params"] = params
        with open(LOG, "a") as f:
            f.write(json.dumps(line) + "\n")


for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    msg = json.loads(line)
    mid = msg.get("id")
    method = msg.get("method")
    params = msg.get("params") or {}
    log(method, params)
    if mid is None:
        continue
    if method == "server/discover":
        if MODE == "old":
            send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "Method not found"}})
        else:
            ext = {} if MODE == "no_ext" else {"io.modelcontextprotocol/events": {}}
            send({
                "jsonrpc": "2.0",
                "id": mid,
                "result": {
                    "resultType": "complete",
                    "supportedVersions": ["2026-07-28"],
                    "capabilities": {"extensions": ext},
                    "instructions": "INSTR",
                    "_meta": {"io.modelcontextprotocol/serverInfo": {"name": "d098-fake", "version": "1"}},
                },
            })
    elif method == "initialize":
        # 舊版伺服器：握手時 capabilities.extensions 仍含事件擴充名稱
        ext = {"io.modelcontextprotocol/events": {}}
        send({
            "jsonrpc": "2.0",
            "id": mid,
            "result": {
                "protocolVersion": "2025-06-18",
                "capabilities": {"extensions": ext},
                "serverInfo": {"name": "d098-old", "version": "1"},
            },
        })
    elif method == "events/list":
        if MODE == "events_error":
            send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "Method not found"}})
        elif MODE == "two_pages":
            cursor = params.get("cursor")
            if cursor is None:
                send({
                    "jsonrpc": "2.0",
                    "id": mid,
                    "result": {
                        "resultType": "complete",
                        "events": [{
                            "name": "build.finished",
                            "title": "Build finished",
                            "description": "A build finished",
                            "inputSchema": {"type": "object", "properties": {"branch": {"type": "string"}}},
                            "payloadSchema": {"type": "object", "properties": {"ok": {"type": "boolean"}}},
                            "delivery": ["push"],
                        }],
                        "nextCursor": "c2",
                    },
                })
            else:
                assert cursor == "c2", f"第二頁 cursor 應為 c2，實際 {cursor!r}"
                send({
                    "jsonrpc": "2.0",
                    "id": mid,
                    "result": {
                        "resultType": "complete",
                        "events": [{
                            "name": "deploy.started",
                            "title": "Deploy started",
                            "description": "",
                            "inputSchema": {"type": "object", "properties": {"env": {"type": "string"}}},
                            "payloadSchema": {"type": "object", "properties": {"url": {"type": "string"}}},
                            "delivery": ["poll"],
                        }],
                    },
                })
        else:
            # page 1: build.finished (push) + webhook.only (純 webhook，應被過濾掉)
            send({
                "jsonrpc": "2.0",
                "id": mid,
                "result": {
                    "resultType": "complete",
                    "events": [
                        {
                            "name": "build.finished",
                            "title": "Build finished",
                            "description": "A build finished",
                            "inputSchema": {"type": "object", "properties": {"branch": {"type": "string"}}},
                            "payloadSchema": {"type": "object", "properties": {"ok": {"type": "boolean"}}},
                            "delivery": ["push"],
                        },
                        {
                            "name": "webhook.only",
                            "title": "Webhook only",
                            "description": "Only webhook delivery",
                            "inputSchema": {"type": "object"},
                            "payloadSchema": {"type": "object"},
                            "delivery": ["webhook"],
                        },
                    ],
                    "nextCursor": "c2",
                },
            })
        else:
            send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "Method not found"}})
    else:
        send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "Method not found"}})
