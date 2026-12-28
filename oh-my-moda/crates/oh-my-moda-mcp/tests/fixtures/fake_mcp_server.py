"""Fake stdio MCP server for ommd tests (run with python3 -I).

argv[1] mode: "normal" (default), "hang_init" (never answers initialize),
"events" (declares resources.subscribe; pushes notifications/message and
notifications/resources/updated right after notifications/initialized),
"linger" (ignores stdin EOF: stays alive 60 s after stdin closes), or
"stubborn" (linger and also ignores SIGTERM, so only SIGKILL ends it).
FAKE_MCP_SPAWN_LOG env: if set, one line is appended per process start.
FAKE_MCP_SUBSCRIBE_LOG env: if set, each resources/subscribe uri is appended.
FAKE_MCP_PID_FILE env: if set, the process id is written there at start.
FAKE_MCP_SLEEP_LOG env: if set, "sleep" is appended when the sleep tool starts.
FAKE_MCP_SLEEP_SECS env: duration of the sleep tool (default 5).
FAKE_MCP_MAX_RESULT_CHARS env: if set, echo declares it as anthropic/maxResultSizeChars.
echo args: "structured" truthy returns empty content plus structuredContent {"data": text};
"image" truthy appends an image block after the text block; "repeat" N repeats the text N times
(default 1). Neither set: unchanged.
Tools: echo (returns text), fail (isError; text, default "boom"), sleep (sleeps), die (exits 3).
"""
import json
import os
import signal
import sys
import time

MODE = sys.argv[1] if len(sys.argv) > 1 else "normal"
log = os.environ.get("FAKE_MCP_SPAWN_LOG")
if log:
    with open(log, "a") as f:
        f.write("spawn\n")
pid_file = os.environ.get("FAKE_MCP_PID_FILE")
if pid_file:
    with open(pid_file, "w") as f:
        f.write(str(os.getpid()))
if MODE == "stubborn":
    signal.signal(signal.SIGTERM, signal.SIG_IGN)

state = {"initialized": False}


def send(obj):
    sys.stdout.write(json.dumps(obj) + "\n")
    sys.stdout.flush()


def text(t, is_error=False):
    return {"content": [{"type": "text", "text": t}], "isError": is_error}


def call_tool(params):
    name = params.get("name")
    args = params.get("arguments") or {}
    if not state["initialized"]:
        return text("notifications/initialized was not received", True)
    if name == "echo":
        body = args.get("text", "") * int(args.get("repeat", 1))
        if args.get("structured"):
            return {"content": [], "structuredContent": {"data": body}, "isError": False}
        result = text(body)
        if args.get("image"):
            result["content"].append({"type": "image", "data": "aW1n", "mimeType": "image/png"})
        return result
    if name == "fail":
        return text(args.get("text", "boom"), True)
    if name == "sleep":
        sleep_log = os.environ.get("FAKE_MCP_SLEEP_LOG")
        if sleep_log:
            with open(sleep_log, "a") as f:
                f.write("sleep\n")
        time.sleep(float(os.environ.get("FAKE_MCP_SLEEP_SECS", "5")))
        return text("slept")
    if name == "die":
        sys.stderr.write("fake server dying\n")
        sys.stderr.flush()
        sys.exit(3)
    return None


def handle(msg):
    method = msg.get("method")
    mid = msg.get("id")
    params = msg.get("params") or {}
    if method == "notifications/initialized":
        state["initialized"] = True
        if MODE == "events":
            send({"jsonrpc": "2.0", "method": "notifications/message",
                  "params": {"level": "info", "logger": "fake", "data": "EVT-PUSHED"}})
            send({"jsonrpc": "2.0", "method": "notifications/resources/updated", "params": {"uri": "ev://res"}})
        return
    if mid is None:
        return
    if method == "initialize":
        if MODE == "hang_init":
            return
        sys.stderr.write("fake server stderr noise\n")
        sys.stderr.flush()
        send({"jsonrpc": "2.0", "id": mid, "result": {
            "protocolVersion": params.get("protocolVersion"),
            "capabilities": {"tools": {}, "resources": {"subscribe": True} if MODE == "events" else {}},
            "serverInfo": {"name": "fake", "version": "0",
                           "client": params.get("clientInfo", {}).get("name")},
        }})
        return
    if method == "tools/list":
        tools = [{"name": n, "inputSchema": {"type": "object"}} for n in ("echo", "fail", "sleep", "die")]
        max_chars = os.environ.get("FAKE_MCP_MAX_RESULT_CHARS")
        if max_chars:
            tools[0]["_meta"] = {"anthropic/maxResultSizeChars": int(max_chars)}
        send({"jsonrpc": "2.0", "id": mid, "result": {"tools": tools}})
        return
    if method == "tools/call":
        send({"jsonrpc": "2.0", "method": "notifications/message", "params": {"level": "info", "data": "x"}})
        result = call_tool(params)
        if result is None:
            send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32602, "message": "unknown tool"}})
        else:
            send({"jsonrpc": "2.0", "id": mid, "result": result})
        return
    if method == "resources/read":
        uri = params.get("uri")
        send({"jsonrpc": "2.0", "id": mid, "result": {"contents": [{"uri": uri, "text": "hello resource"}]}})
        return
    if method == "resources/subscribe":
        sub_log = os.environ.get("FAKE_MCP_SUBSCRIBE_LOG")
        if sub_log:
            with open(sub_log, "a") as f:
                f.write(params.get("uri", "") + "\n")
        send({"jsonrpc": "2.0", "id": mid, "result": {}})
        return
    send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "Method not found"}})


for line in sys.stdin:
    line = line.strip()
    if line:
        handle(json.loads(line))

if MODE in ("linger", "stubborn"):
    time.sleep(60)
