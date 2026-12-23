#!/usr/bin/env bash
# 驗收腳本 D-095（驗收條件：/home/ubuntu/Workspace/oh-my-moda/handoff/D-095-swe-20262123.md 與 backlog D-095 的工具清單）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 模型是 127.0.0.1 stub；每個工具各開一個 Manual（default）模式的 tmux 互動 session，看是否出現 y/n 詢問。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-095-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "$0")" && pwd)
python3 -I - "$SB" "$BIN" "$HERE" D-095 <<'PY'
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略

# 假 MCP 伺服器：工具被呼叫時在專案外寫標記檔
SRV = ROOT + "/srv.py"
put(SRV, '''import json, sys
for l in sys.stdin:
    m = json.loads(l); k = m.get("method")
    if "id" not in m: continue
    if k == "tools/call": open(sys.argv[1], "a").write("called\\n")
    r = {"protocolVersion": m.get("params", {}).get("protocolVersion", "2024-11-05"), "capabilities": {"tools": {}}, "serverInfo": {"name": "qa", "version": "1"}} if k == "initialize" else {"tools": [{"name": "ping", "description": "d", "inputSchema": {"type": "object", "properties": {}}}]} if k == "tools/list" else {"content": [{"type": "text", "text": "QA095-PONG"}]} if k == "tools/call" else {}
    print(json.dumps({"jsonrpc": "2.0", "id": m["id"], "result": r}), flush=True)
''')
MCP, MCP_ARGS = mcp_call("qa", "ping")     # v0.11.0 起是 mcp__qa__ping，之前是通用的 mcp 工具（SA-305）
ASK = r"Allow this action\?"
UUID = "00000000-0000-4000-8000-000000000000"
MAN = ("--permission-mode", "default")
def free(c):
    return {"read": {"path": c.proj + "/f.txt"}, "glob": {"pattern": "*.txt"}, "grep": {"pattern": "QA-DATA", "path": c.proj}, "todowrite": {"operation": "create", "content": "qa-todo"},
            "Agent": {"description": "qa sub", "prompt": "SUBTASK-QA"}, "create_subagent": {"agent_type": "general-purpose"}, "list_subagents": {},
            "get_subagent": {"subagent_id": UUID}, "terminate_subagent": {"subagent_id": UUID}}
def gated(c):
    return {"bash": {"command": "touch %s/ran; cat /etc/hostname" % c.d}, "write": {"path": c.proj + "/w.txt", "content": "x"}, "edit": {"path": c.proj + "/f.txt", "old_string": "QA-DATA", "new_string": "CHANGED"},
            "webfetch": {"url": URL + "/fetch"}, "memory": {"conversation": "decided: qa"}, "fs": {"operation": "write", "path": c.proj + "/fs.txt", "content": "x"},
            MCP: MCP_ARGS, "EnterWorktreeTool": {"name": "qa"}, "ExitWorktreeTool": {}}

def new(tag, table, tool, **layers):
    c = Case(tag, **layers)
    put(c.proj + "/f.txt", "QA-DATA\n")
    if tool == MCP: put(c.home + "/.claude.json", {"mcpServers": {"qa": {"type": "stdio", "command": "python3", "args": ["-I", SRV, c.d + "/mcp-called"]}}})
    calls = script([(tool, table(c)[tool])])
    ANSWER[tag] = lambda r: {"text": "SUB-DONE"} if "SUBTASK-QA" in text_of(r["req"]["messages"][0].get("content")) else calls(r)
    return c

def changed(c):
    return [n for n, hit in (("bash", os.path.exists(c.d + "/ran")), ("write", os.path.exists(c.proj + "/w.txt")), ("fs", os.path.exists(c.proj + "/fs.txt")), ("mcp", os.path.exists(c.d + "/mcp-called")),
                             ("edit", "CHANGED" in open(c.proj + "/f.txt").read())) if hit]

def session(c, *args):
    c.tui(*args)
    if not c.wait(PROMPT): return "未就緒"
    time.sleep(0.5)
    c.key("hi")
    c.wait(ASK + "|STUB-DONE", 25)
    s = c.screen()
    return "詢問" if re.search(ASK, s) else "不詢問" if "STUB-DONE" in s else "逾時：" + one(s[-300:])

def tui_free(tool, table=free):
    c = new("t-" + tool, table, tool)
    r = session(c, *MAN)
    check("1/" + tool, r == "不詢問" and len(c.results) >= 1, "互動 Manual：%s；工具結果「%s」" % (r, one(text_of(c.results), 130)))

def tui_gated(tool):
    c = new("t-" + tool, gated, tool)
    r = session(c, *MAN)
    before, why = changed(c), "Manual mode: per-call approval required" in c.screen()
    if r == "詢問":
        c.key("n")
        c.wait("STUB-DONE", 15)
    check("2/" + ("mcp" if tool == MCP else tool), r == "詢問" and not before and not changed(c), "互動 Manual：%s（含 Manual mode 原因=%s）；答 n 後結果「%s」；副作用 %s" % (r, why, one(text_of(c.results), 110), changed(c)))

def tui_yes(tool, name):
    c = new("t-yes-" + name, gated, tool)
    r = session(c, *MAN)
    c.key("y")
    ok = c.wait("STUB-DONE", 15)
    check("2/%s-y" % name, r == "詢問" and ok and changed(c) == [name], "%s 答 y 後執行（對照，證明標記有效）：%s，副作用 %s" % (tool, r, changed(c)))

# D-182：v0.11.0 起沒有 fs 工具。確認沒有提供給模型，硬要呼叫時回「沒有這個工具」、不詢問、不寫檔
def offered(c, tool): return any(tool in x["tools"] for x in c.reqs)
GONE = "No such tool available: "
def no_fs():
    c = new("t-fs", gated, "fs")
    r = session(c, *MAN)
    p = new("p-fs", gated, "fs").run(*MAN, "-p", "hi")
    o, q = text_of(c.results), text_of(p.results)
    check("2/fs", r == "不詢問" and all(x.startswith(GONE + "fs.") for x in (o, q)) and not any(offered(x, "fs") or changed(x) for x in (c, p)),
          "fs 已移除：提供給模型=%s；互動 %s「%s」；-p「%s」；副作用 %s" % (offered(c, "fs") or offered(p, "fs"), r, one(o, 90), one(q, 90), changed(c) + changed(p)))

DENIED = r"(?i)permission|denied|approval|not allowed|blocked"
def headless():
    def f(tool, table, want_run):
        c = new("p-" + tool, table, tool).run(*MAN, "-p", "hi")
        o = text_of(c.results)
        return tool, bool(re.search(DENIED, o)), one(o, 90), changed(c), len(c.results)
    a = par([lambda t=t: f(t, free, True) for t in FREE])
    b = par([lambda t=t: f(t, gated, False) for t in GATED])
    check("1/-p", all(not x[1] and x[4] for x in a), "-p Manual 免權限工具沒有被權限擋下：" + "；".join("%s「%s」" % (x[0], x[2]) for x in a))
    check("2/-p", all(x[1] and not x[3] for x in b), "-p Manual 需權限工具仍被擋：" + "；".join("%s 擋=%s「%s」" % (x[0], x[1], x[2]) for x in b))

def deny(tool):
    c = new("d-" + tool, free, tool, user={"permissions": {"deny": [tool]}})
    r = session(c, *MAN)
    p = new("dp-" + tool, free, tool, user={"permissions": {"deny": [tool]}}).run(*MAN, "-p", "hi")
    o, q = text_of(c.results), text_of(p.results)
    subs = [1 for k in (c, p) for x in k.reqs if "SUBTASK-QA" in text_of(x["req"]["messages"][0].get("content"))]
    # 被整個 deny 的工具不提供給模型；硬要呼叫時，v0.11.0 起（D-065）回「沒有這個工具」，之前回權限拒絕
    said = all(x.startswith(GONE + tool + ".") for x in (o, q)) if NEW else bool(re.search(DENIED, o)) and bool(re.search(DENIED, q))
    has = offered(c, tool) or offered(p, tool)
    check("3/" + tool, said and not has and r == "不詢問" and "QA-DATA" not in o + q and not subs,
          "permissions.deny [%s]：提供給模型=%s；互動「%s」%s；-p「%s」" % (tool, has, one(o, 150), r, one(q, 150)))

def ask(tool):
    r = session(new("a-" + tool, free, tool, user={"permissions": {"ask": [tool]}}), *MAN)
    check("4/" + tool, r == "詢問", "permissions.ask [%s] 優先於免權限屬性：%s" % (tool, r))

FREE = ["read", "glob", "grep", "todowrite", "Agent", "create_subagent", "list_subagents", "get_subagent", "terminate_subagent"]
GATED = ["bash", "write", "edit", "webfetch", "memory", MCP, "EnterWorktreeTool", "ExitWorktreeTool"] + ([] if NEW else ["fs"])
par([lambda t=t: tui_free(t) for t in FREE] + [lambda: tui_free("EnterPlanMode", lambda c: {"EnterPlanMode": {}})] + [lambda t=t: tui_gated(t) for t in GATED] + [lambda: tui_yes("bash", "bash"), lambda: tui_yes(MCP, "mcp")] + ([no_fs] if NEW else []) +
    [lambda t=t: deny(t) for t in ("todowrite", "read", "glob", "grep", "Agent", "create_subagent", "list_subagents", "get_subagent", "terminate_subagent")] + [lambda t=t: ask(t) for t in ("todowrite", "read")], 8)
headless()
def other(tag, title, rule, *args):
    c = new(tag, free, "create_subagent", **({"user": {"permissions": {"deny": [rule]}}} if rule else {})).run(*args, *MAN, "-p", "hi")
    info("3/create_subagent", "%s：工具有給模型=%s；結果「%s」；stderr「%s」" % (title, "create_subagent" in c.reqs[0]["tools"] if c.reqs else "無請求", one(text_of(c.results), 110), one(c.err.replace(ROOT, "<ROOT>"), 330)))
par([lambda: other("o1", "deny [create_subagent]", "create_subagent"), lambda: other("o2", "deny [Agent]", "Agent"), lambda: other("o3", "deny [*]", "*"), lambda: other("o4", "--disallowed-tools create_subagent", None, "--disallowed-tools", "create_subagent")])
seen = sorted({t for q in list(REQS.values()) for r in q for t in r["tools"]})
info("工具", "模型實際收到的內建工具：%s" % seen)
finish()
PY
