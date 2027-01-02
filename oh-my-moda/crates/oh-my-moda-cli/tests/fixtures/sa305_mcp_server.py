"""Stdio MCP server for SA-305 / REQ-287 tests (run with python3 -I).

STUB_LOG            every received request is appended as one JSON line
STUB_PAGES          JSON list of pages; each page is a list of tool names
STUB_SAME_CURSOR=1  every tools/list result carries the same nextCursor
STUB_LIST=error|hang  tools/list answers a JSON-RPC error / never answers
STUB_CHANGE=<name>  the first tools/call adds tool <name> and sends
                    notifications/tools/list_changed before its result
STUB_CHANGE_FAILS=1 tools/list fails after that notification
STUB_BARRIER=<n>    answer initialize only once <n> servers logging to the same
                    directory have received theirs (needs parallel start)
STUB_DELAY=<secs>   delay before answering initialize
STUB_ABOUT=<text>   description of every tool (default: "desc of <name>")
STUB_READONLY=<json>  tool name -> value of its annotations.readOnlyHint
STUB_INSTRUCTIONS=<json>  `instructions` of the initialize result
STUB_INTERACTION=<json>  tool name -> value of its _meta["anthropic/requiresUserInteraction"]
STUB_PID_FILE=<path>  write the process id there at start
STUB_WAIT_FILE=<path>  answer initialize only once this file exists
STUB_HOLD=<path>    tools/list after STUB_CHANGE creates <path>.started and is
                    answered only once <path>.release exists
STUB_MARK_AFTER=<name>  the first tools/call marks tool <name> as requiring user
                    interaction and sends notifications/tools/list_changed
STUB_EXIT_ON_CALL=1 the server exits instead of answering tools/call
STUB_REPLY=<text>   text of every tools/call result (default: "called <name>")
"""
import json
import os
import sys
import time

ENV = os.environ
pages = json.loads(ENV.get("STUB_PAGES", '[["echo"]]'))
schemas = json.loads(ENV.get("STUB_SCHEMAS", "{}"))
state = {"changed": False, "list": ENV.get("STUB_LIST", "")}


def send(obj):
    sys.stdout.write(json.dumps(dict(obj, jsonrpc="2.0")) + "\n")
    sys.stdout.flush()


def tool(name):
    result = {"name": name, "description": ENV.get("STUB_ABOUT", "desc of " + name),
              "inputSchema": schemas.get(name, {"type": "object", "properties": {"text": {"type": "string"}}}})
    hints = json.loads(ENV.get("STUB_READONLY", "{}"))
    if name in hints:
        result["annotations"] = {"readOnlyHint": hints[name]}
    marks = json.loads(ENV.get("STUB_INTERACTION", "{}"))
    if state["changed"] and ENV.get("STUB_MARK_AFTER"):
        marks[ENV["STUB_MARK_AFTER"]] = True
    if name in marks:
        result["_meta"] = {"anthropic/requiresUserInteraction": marks[name]}
    return result


def wait_for_file(path):
    while not os.path.exists(path):
        time.sleep(0.01)


def list_tools(mid, params):
    if state["changed"] and ENV.get("STUB_HOLD"):
        open(ENV["STUB_HOLD"] + ".started", "w").close()
        wait_for_file(ENV["STUB_HOLD"] + ".release")
    if state["list"] == "hang":
        return
    if state["list"] == "error":
        send({"id": mid, "error": {"code": -32050, "message": "STUB-LIST-ERROR"}})
        return
    index = int((params.get("cursor") or "p0")[1:])
    result = {"tools": [tool(n) for n in pages[index]] if index < len(pages) else []}
    if ENV.get("STUB_SAME_CURSOR"):
        result["nextCursor"] = "p1"
    elif index + 1 < len(pages):
        result["nextCursor"] = "p%d" % (index + 1)
    send({"id": mid, "result": result})


def call_tool(mid, params):
    if ENV.get("STUB_EXIT_ON_CALL"):
        sys.exit(3)
    extra = ENV.get("STUB_CHANGE")
    if extra and not state["changed"]:
        state["changed"] = True
        pages[-1].append(extra)
        if ENV.get("STUB_CHANGE_FAILS"):
            state["list"] = "error"
        send({"method": "notifications/tools/list_changed"})
    if ENV.get("STUB_MARK_AFTER") and not state["changed"]:
        state["changed"] = True
        send({"method": "notifications/tools/list_changed"})
    text = ENV.get("STUB_REPLY", "called " + params.get("name", ""))
    send({"id": mid, "result": {"content": [{"type": "text", "text": text}]}})


def wait_for_others(count):
    folder = os.path.dirname(ENV["STUB_LOG"])
    while sum(name.endswith(".log") for name in os.listdir(folder)) < count:
        time.sleep(0.01)


def handle(msg):
    method, mid, params = msg.get("method"), msg.get("id"), msg.get("params") or {}
    if ENV.get("STUB_LOG"):
        with open(ENV["STUB_LOG"], "a") as f:
            f.write(json.dumps(msg) + "\n")
    if mid is None:
        return
    if method == "initialize":
        wait_for_others(int(ENV.get("STUB_BARRIER", "0")))
        time.sleep(float(ENV.get("STUB_DELAY", "0")))
        if ENV.get("STUB_WAIT_FILE"):
            wait_for_file(ENV["STUB_WAIT_FILE"])
        result = {
            "protocolVersion": params.get("protocolVersion"),
            "capabilities": {"tools": {"listChanged": True}, "resources": {}},
            "serverInfo": {"name": "stub", "version": "0"}}
        if ENV.get("STUB_INSTRUCTIONS"):
            result["instructions"] = json.loads(ENV["STUB_INSTRUCTIONS"])
        send({"id": mid, "result": result})
    elif method == "tools/list":
        list_tools(mid, params)
    elif method == "tools/call":
        call_tool(mid, params)
    elif method == "resources/list":
        send({"id": mid, "result": {"resources": [{"uri": "mem://one", "name": "one"}]}})
    elif method == "resources/read":
        send({"id": mid, "result": {"contents": [{"uri": params.get("uri"), "text": "RES-BODY"}]}})
    else:
        send({"id": mid, "error": {"code": -32601, "message": "Method not found"}})


if ENV.get("STUB_PID_FILE"):
    with open(ENV["STUB_PID_FILE"], "w") as f:
        f.write("%d\n" % os.getpid())

for line in sys.stdin:
    if line.strip():
        handle(json.loads(line))
