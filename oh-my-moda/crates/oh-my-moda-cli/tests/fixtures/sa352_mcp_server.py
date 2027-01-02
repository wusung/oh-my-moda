"""Stdio MCP server for SA-352 / REQ-314 prompt command tests (run with python3 -I).

STUB_LOG            every received request is appended as one JSON line
STUB_PROMPTS        JSON list of prompt definitions, e.g.
                    [{"name": "plain", "description": "d", "inputSchema": {...}}]
STUB_PROMPT_PAGES   JSON list of pages; each page is a list of prompt names
                    (for prompts/list pagination)
STUB_PROMPT_REPLY   JSON dict: prompt name -> {"messages": [...]} result for
                    prompts/get; default: one user text message "called <name>"
STUB_PROMPT_ERROR   prompt name -> answers prompts/get with a JSON-RPC error
STUB_PROMPT_HANG    prompt name -> never answers prompts/get
STUB_DELAY=<secs>   delay before answering initialize
STUB_EXIT_ON_CALL=1 the server exits instead of answering prompts/get
STUB_CHANGE=<name>  the first prompts/get adds prompt <name> and sends
                    notifications/prompts/list_changed before its result
"""
import json
import os
import sys
import time

ENV = os.environ


def send(obj):
    sys.stdout.write(json.dumps(dict(obj, jsonrpc="2.0")) + "\n")
    sys.stdout.flush()


def wait_for_file(path):
    while not os.path.exists(path):
        time.sleep(0.01)


def prompt_def(name):
    return {
        "name": name,
        "description": ENV.get("STUB_ABOUT", "desc of " + name),
        "inputSchema": {
            "type": "object",
            "properties": {},
            "required": [],
        },
    }


def prompt_def_from_raw(raw):
    if isinstance(raw, str):
        return prompt_def(raw)
    if isinstance(raw, dict):
        return raw
    return prompt_def("unnamed")


def list_prompts(mid, params):
    pages_env = ENV.get("STUB_PROMPT_PAGES")
    if pages_env:
        pages_raw = json.loads(pages_env)
    else:
        prompts_raw = json.loads(ENV.get("STUB_PROMPTS", '["plain"]'))
        pages_raw = [prompts_raw]
    pages = [[prompt_def_from_raw(item) for item in page] for page in pages_raw]
    index = int((params.get("cursor") or "p0")[1:])
    result = {"prompts": pages[index] if index < len(pages) else []}
    if ENV.get("STUB_SAME_CURSOR"):
        result["nextCursor"] = "p1"
    elif index + 1 < len(pages):
        result["nextCursor"] = "p%d" % (index + 1)
    send({"id": mid, "result": result})


def get_prompt(mid, params):
    name = params.get("name")
    if ENV.get("STUB_EXIT_ON_CALL"):
        sys.exit(3)
    extra = ENV.get("STUB_CHANGE")
    if extra and not getattr(list_prompts, "changed", False):
        list_prompts.changed = True
        pages = json.loads(ENV.get("STUB_PROMPT_PAGES", '[[\"plain\"]]'))
        pages[-1].append(extra)
        if ENV.get("STUB_CHANGE_FAILS"):
            pass
        send({"method": "notifications/prompts/list_changed"})
    replies = json.loads(ENV.get("STUB_PROMPT_REPLY", "{}"))
    if name in replies:
        send({"id": mid, "result": replies[name]})
        return
    if ENV.get("STUB_PROMPT_ERROR") == name:
        send({"id": mid, "error": {"code": -32000, "message": "PROMPT-ERROR"}})
        return
    if ENV.get("STUB_PROMPT_HANG") == name:
        return  # never answer
    send({"id": mid, "result": {"messages": [{"role": "user", "content": [{"type": "text", "text": "called " + name}]}]}})


def handle(msg):
    method, mid, params = msg.get("method"), msg.get("id"), msg.get("params") or {}
    if ENV.get("STUB_LOG"):
        with open(ENV["STUB_LOG"], "a") as f:
            f.write(json.dumps(msg) + "\n")
    if mid is None:
        return
    if method == "initialize":
        time.sleep(float(ENV.get("STUB_DELAY", "0")))
        result = {
            "protocolVersion": params.get("protocolVersion"),
            "capabilities": {"prompts": {}, "tools": {}},
            "serverInfo": {"name": "stub", "version": "0"}}
        if ENV.get("STUB_INSTRUCTIONS"):
            result["instructions"] = json.loads(ENV["STUB_INSTRUCTIONS"])
        send({"id": mid, "result": result})
    elif method == "prompts/list":
        list_prompts(mid, params)
    elif method == "prompts/get":
        get_prompt(mid, params)
    elif method == "tools/list":
        send({"id": mid, "result": {"tools": []}})
    elif method == "resources/list":
        send({"id": mid, "result": {"resources": []}})
    else:
        send({"id": mid, "error": {"code": -32601, "message": "Method not found"}})


if ENV.get("STUB_PID_FILE"):
    with open(ENV["STUB_PID_FILE"], "w") as f:
        f.write("%d\n" % os.getpid())

for line in sys.stdin:
    if line.strip():
        handle(json.loads(line))
