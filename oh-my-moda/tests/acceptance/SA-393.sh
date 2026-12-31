#!/usr/bin/env bash
# 驗收腳本 SA-393（第 1、2 張）（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-332-agent-definition-files.md，
# FR-332-14（MCP 部分）、FR-332-22～24、AC-332-21（內嵌伺服器）、AC-332-23～26、P1～P8；docs/usage.md 代理定義檔的 mcpServers）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。MCP 伺服器為沙盒內假 stdio 程式（啟動即寫紀錄）；模型為 127.0.0.1 stub。約 40 秒。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
# 資料夾信任情境必須在任何 git repo 之外（REQ-293：repo 內以 repo 根目錄為信任單位，上層清單項目會算確切受信任）。
# 沙盒本身在 git repo 內時（boot-sandbox 的沙盒就是），情境改放 /tmp 下的新目錄；本腳本不刪任何檔案。
WORK=$SB
if git -C "$WORK" rev-parse --git-dir >/dev/null 2>&1; then WORK=$(mktemp -d /tmp/acc-sa393-XXXXXX) || exit 2; fi
if git -C "$WORK" rev-parse --git-dir >/dev/null 2>&1; then echo "中止：情境目錄 $WORK 在 git repo 內"; exit 2; fi
SHELL=/bin/bash exec timeout 280 python3 -I - "$WORK" "$BIN" "$HERE" SA-393 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

MCP = ROOT + "/mcp.py"
put(MCP, r'''import json, os, sys
log = open(sys.argv[1], "a")
def rec(*a):
    log.write(json.dumps(a) + "\n"); log.flush()
rec("start", os.getpid(), "OMMD_API_KEY" in os.environ, os.environ.get("QA_CANARY"))
for line in sys.stdin:
    m = json.loads(line)
    if "id" not in m: continue
    meth = m.get("method")
    if meth == "initialize":
        r = {"protocolVersion": m["params"].get("protocolVersion", "2025-06-18"), "capabilities": {"tools": {}}, "serverInfo": {"name": "qa", "version": "1"}}
    elif meth == "tools/list":
        r = {"tools": [{"name": "ping", "description": "qa ping", "inputSchema": {"type": "object", "properties": {}}}]}
    elif meth == "tools/call":
        rec("call"); r = {"content": [{"type": "text", "text": "PONG-" + sys.argv[2]}]}
    else:
        r = {}
    print(json.dumps({"jsonrpc": "2.0", "id": m["id"], "result": r}), flush=True)
''')


def who(rec):
    m = re.search(r"QAMARK\[([^\]]+)\]", json.dumps(rec["req"].get("system"), ensure_ascii=False))
    return m.group(1) if m else "main"


def srv(c, sid):
    return {"command": "python3", "args": [MCP, c.d + "/mcp-%s.log" % sid, sid]}


def marks(c, sid):
    try:
        return [json.loads(x) for x in open(c.d + "/mcp-%s.log" % sid)]
    except OSError:
        return []


def starts(c, sid):
    return [m for m in marks(c, sid) if m[0] == "start"]


def alive(pid):
    try:
        return "\nState:\tZ" not in open("/proc/%d/status" % pid).read()
    except OSError:
        return False


def agent_md(c, path, name, inline=(), refs=(), extra="", raw=None):
    y = ""
    if raw is not None:
        y = raw
    elif inline or refs:
        y = "mcpServers:\n" + "".join("  - %s\n" % r for r in refs)
        for sname, sid, *cmd in inline:
            s = srv(c, sid)
            y += "  - %s:\n      command: %s\n      args: %s\n" % (sname, cmd[0] if cmd else s["command"], json.dumps(s["args"]))
    put("%s/%s.md" % (path, name), "---\nname: %s\ndescription: qa agent %s\n%s%s---\nQAMARK[%s] You are %s.\n" % (name, name, extra, y, name, name))


def plan(c, steps, watch=None):
    """steps：{呼叫者: [(工具, 參數)…]}；依已收到的 tool_result 數依序呼叫。watch：主會話收到子代理結果當下檢查伺服器行程。"""
    def f(r):
        w = who(r)
        n = sum(1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result")
        if watch and w == "main" and n:
            time.sleep(1)
            c.after = [alive(m[1]) for m in starts(c, watch)]
        todo = steps.get(w, [])
        return {"tool": todo[n][0], "input": todo[n][1]} if n < len(todo) else {"text": "DONE-" + w}
    ANSWER[c.tag] = f


def AGENT(n):
    return ("Agent", {"subagent_type": n, "description": "qa " + n, "prompt": "go", "run_in_background": False})


def PING(s="q"):
    return ("mcp__%s__ping" % s, {})


BYPASS = ["--permission-mode", "bypassPermissions"]


def new(tag, env=None, trust=True, **layers):
    e = {"QA_CANARY": "c1"}
    if trust:
        e["OMMD_TRUST_WORKSPACE"] = "1"
    e.update(env or {})
    c = Case(tag, env=e, **layers)
    c.U, c.P = c.home + "/.claude/agents", c.proj + "/.claude/agents"
    return c


def tools(c, w):
    r = next((r for r in c.reqs if who(r) == w), None)
    return r["tools"] if r else []


def got(c, w):
    for r in c.reqs:
        if who(r) == w and r["results"]:
            return text_of(r["results"][-1:])
    return ""


def mtools(c, w):
    return sorted(t for t in tools(c, w) if t.startswith("mcp__"))


# ---- AC-332-23（P1、P2、P8）
for tag, extra, label in (("p1", "", "P1"), ("p2", "tools: Read\n", "P2 tools: Read")):
    c = new(tag)
    agent_md(c, c.U, "zt", inline=[("q", "q")], extra=extra)
    plan(c, {"main": [AGENT("zt")], "zt": [PING()]}, watch="q")
    c.after = None
    c.run("-p", "go", *BYPASS)
    st = starts(c, "q")
    check("23-" + tag, mtools(c, "zt") == ["mcp__q__ping"] and not mtools(c, "main") and "PONG-q" in got(c, "zt") and len(st) == 1,
          "%s 子代理啟動時連線：子清單=%s 主清單=%s 呼叫結果=%r 啟動=%d" % (label, mtools(c, "zt"), mtools(c, "main"), one(got(c, "zt"), 80), len(st)))
    check("23-" + tag + "-end", c.after == [False], "%s 代理結束後、主會話仍在時伺服器行程已結束：存活=%s" % (label, c.after))
    check("23-" + tag + "-env", bool(st) and st[0][2] is False and st[0][3] == "c1", "%s 伺服器收不到 OMMD_API_KEY（對照 QA_CANARY 收得到）：%s" % (label, st[:1]))
c = new("perm")
agent_md(c, c.U, "zt", inline=[("q", "q")])
plan(c, {"main": [AGENT("zt")], "zt": [PING()]})
c.run("-p", "go")
check("23-核准", len(starts(c, "q")) == 1 and not [m for m in marks(c, "q") if m[0] == "call"] and "PONG" not in got(c, "zt"),
      "預設權限模式（-p）仍需核准：伺服器收到呼叫=%d 結果=%r（對照 23-p1 放行時有 PONG）" % (len([m for m in marks(c, "q") if m[0] == "call"]), one(got(c, "zt"), 120)))

# P8：--agent 與設定 agent 作為主會話
for tag, args, layers, extra in (("p8", ["--agent", "zt"], {}, ""), ("p8t", ["--agent", "zt"], {}, "tools: Read\n"), ("p8s", [], {"user": {"agent": "zt"}}, "")):
    c = new(tag, **layers)
    agent_md(c, c.U, "zt", inline=[("q", "q")], extra=extra)
    plan(c, {"zt": [PING()]})
    c.run("-p", "go", *args, *BYPASS)
    st = starts(c, "q")
    time.sleep(0.5)
    check("23-" + tag, "mcp__q__ping" in tools(c, "zt") and "PONG-q" in got(c, "zt") and len(st) == 1 and not alive(st[0][1]) and st[0][2] is False,
          "P8 %s%s：清單 MCP=%s 結果=%r 啟動=%d 結束後存活=%s 收到金鑰=%s" % (" ".join(args) or "settings agent", "（tools: Read）" if extra else "", mtools(c, "zt"), one(got(c, "zt"), 80), len(st),
                                                                 st and alive(st[0][1]), st and st[0][2]))
c = new("p8d")
agent_md(c, c.U, "zt", inline=[("q", "q")], extra="disallowedTools: mcp__q\n")
plan(c, {})
c.run("-p", "go", "--agent", "zt", *BYPASS)
check("23-p8-disallowed", bool(tools(c, "zt")) and not mtools(c, "zt"), "disallowedTools: mcp__q → 主會話清單沒有該伺服器工具（對照 23-p8）：%s" % mtools(c, "zt"))
c = new("p8i", env={"SHELL": "/bin/bash"})
agent_md(c, c.U, "zt", inline=[("q", "q")])
plan(c, {"zt": [PING()]})
c.tui("--agent", "zt", *BYPASS)
c.wait(PROMPT, 30)
time.sleep(1.5)
c.key("go")
ok = c.wait("DONE-zt", 30)
st = starts(c, "q")
check("23-p8-互動", ok and "PONG-q" in got(c, "zt") and len(st) == 1, "互動模式 --agent：結果=%r 啟動=%d" % (one(got(c, "zt"), 80), len(st)))
c.key("/exit")
time.sleep(2)
check("23-p8-互動結束", bool(st) and not alive(st[0][1]), "互動 /exit 後伺服器行程已結束：存活=%s" % (st and alive(st[0][1])))

# ---- AC-332-24（P4 同名）
for tag, main_agent in (("p4s", False), ("p4m", True)):
    c = new(tag)
    put(c.d + "/mcp.json", {"mcpServers": {"q": srv(c, "A")}})
    agent_md(c, c.U, "zt", inline=[("q", "B")])
    plan(c, {"zt": [PING()]} if main_agent else {"main": [AGENT("zt")], "zt": [PING()]})
    c.run("-p", "go", "--mcp-config", c.d + "/mcp.json", *(["--agent", "zt"] if main_agent else []), *BYPASS)
    warn = [l for l in c.err.splitlines() if l.startswith("warning:")]
    check("24-" + tag, "PONG-A" in got(c, "zt") and len(starts(c, "A")) == 1 and not starts(c, "B") and len(warn) == 1,
          "%s 同名：結果=%r 主啟動=%d 內嵌啟動=%d 警告=%s" % ("--agent" if main_agent else "子代理", one(got(c, "zt"), 80), len(starts(c, "A")), len(starts(c, "B")), warn))

# ---- AC-332-25（P3 引用）
seen = {}
for tag, tl in (("r1", "Read, mcp__ses"), ("r2", "Read, mcp__ses__ping"), ("r0", "Read")):
    c = new(tag)
    put(c.d + "/mcp.json", {"mcpServers": {"ses": srv(c, "ses")}})
    agent_md(c, c.U, "zt", refs=["ses"], extra="tools: %s\n" % tl)
    plan(c, {"main": [AGENT("zt")]})
    c.run("-p", "go", "--mcp-config", c.d + "/mcp.json", *BYPASS)
    seen[tag] = sorted(tools(c, "zt"))
check("25", seen["r1"] == seen["r2"] and "mcp__ses__ping" in seen["r1"], "tools 為 Read, mcp__ses 與 Read, mcp__ses__ping 的子代理清單相同：%s／%s" % (seen["r1"], seen["r2"]))
check("25-對照", bool(seen["r0"]) and "mcp__ses__ping" not in seen["r0"], "P3：tools: Read 時不提供引用的伺服器：%s" % seen["r0"])

# ---- AC-332-26（P6、P7）


def blocked(tag, args=(), layers=None, raw=None, inline=(("q", "q"),), refs=(), label="", via_cli=False):
    c = new(tag, **(layers or {}))
    if via_cli:
        args = (*args, "--agents", json.dumps({"zt": {"description": "qa", "prompt": "QAMARK[zt] x", "mcpServers": [{"q": srv(c, "q")}]}}))
    else:
        agent_md(c, c.U, "zt", inline=inline, refs=refs, raw=raw(c) if raw else None)
    plan(c, {"main": [AGENT("zt")]})
    c.run("-p", "go", *args, *BYPASS)
    return c


def warns(c):
    return [l for l in c.err.splitlines() if l.startswith(("warning:", "ommd:"))]


for tag, args, layers, label in (("p6s", ["--strict-mcp-config"], None, "--strict-mcp-config"),
                                 ("p6d", [], {"user": {"deniedMcpServers": [{"serverName": "q"}]}}, "deniedMcpServers")):
    c = blocked(tag, args, layers)
    w = warns(c)
    check("26-" + tag, not starts(c, "q") and len(w) == 1 and "DONE-zt" in got(c, "main"), "%s：啟動=%d 警告=%s 代理完成=%s" % (label, len(starts(c, "q")), w, "DONE-zt" in got(c, "main")))
c = blocked("p6c")
check("26-p6對照", len(starts(c, "q")) == 1 and not warns(c), "同一代理不加限制時啟動且不警告：啟動=%d 警告=%s" % (len(starts(c, "q")), warns(c)))
c = blocked("p6a", ["--strict-mcp-config"], via_cli=True)
check("24f-agents-strict", len(starts(c, "q")) == 1, "--strict-mcp-config 不影響 --agents 的內嵌伺服器：啟動=%d" % len(starts(c, "q")))
c = blocked("p6ad", layers={"user": {"deniedMcpServers": [{"serverName": "q"}]}}, via_cli=True)
check("24f-agents-deny", not starts(c, "q") and "DONE-zt" in got(c, "main"), "deniedMcpServers 對 --agents 有效：啟動=%d 警告=%s" % (len(starts(c, "q")), warns(c)))
c = blocked("p6allow", layers={"user": {"allowedMcpServers": [{"serverName": "other"}]}})
check("24f-allowlist", not starts(c, "q") and "DONE-zt" in got(c, "main") and len(warns(c)) == 1, "allowedMcpServers 不含 q：啟動=%d 警告=%s" % (len(starts(c, "q")), warns(c)))
c = blocked("p6b", ["--bare"], via_cli=True)
info("24f-bare", "--bare＋--agents＋denied 以外情境：啟動=%d 序列=%s 警告=%s" % (len(starts(c, "q")), [who(r) for r in c.reqs], warns(c)))
for tag, label, kw in (("p7r", "引用不存在的名稱", {"inline": (), "refs": ["nosuch"]}),
                       ("p7c", "命令無法執行", {"inline": (("q", "q", "/nonexistent/qa-cmd"),)}),
                       ("p7m", "寫成對應表", {"raw": lambda c: "mcpServers:\n  q:\n    command: python3\n    args: %s\n" % json.dumps(srv(c, "q")["args"])})):
    c = blocked(tag, **kw)
    w = warns(c)
    check("26-" + tag, not starts(c, "q") and len(w) == 1 and "DONE-zt" in got(c, "main"), "P7 %s：啟動=%d 警告=%s 代理完成=%s" % (label, len(starts(c, "q")), w, "DONE-zt" in got(c, "main")))

# ---- AC-332-21（FR-14 的內嵌伺服器部分）


def trust_case(tag, listed=None, args=(), where="proj", main_agent=False):
    c = new(tag, trust=False)
    base = {"proj": c.proj, "add": c.d + "/add", "user": c.home}[where]
    if where != "cli":
        agent_md(c, base + "/.claude/agents", "zt", inline=[("q", "q")])
    if where == "add":
        args = (*args, "--add-dir", base)
    if listed:
        put(c.home + "/.config/ommd/trusted-folders", {"proj": c.proj, "parent": c.d, "grand": os.path.dirname(c.d), "add": c.d + "/add", "both": c.proj + "\n" + c.d + "/add"}[listed] + "\n")
    plan(c, {} if main_agent else {"main": [AGENT("zt")]})
    c.run("-p", "go", *args, *(["--agent", "zt"] if main_agent else []), *BYPASS)
    c.done = "DONE-zt" in (c.out if main_agent else got(c, "main"))
    return c


for tag, kw, label in (("h5a", {}, "專案代理、資料夾未受信任"), ("h5b", {"listed": "parent"}, "只信任上層"), ("h5c", {"where": "add"}, "--add-dir 資料夾未受信任"),
                       ("h5d", {"main_agent": True}, "--agent 專案代理、未受信任")):
    c = trust_case(tag, **kw)
    w = warns(c)
    check("21-" + tag, not starts(c, "q") and c.done and len(w) >= 1, "%s → 不啟動、有警告、代理完成：啟動=%d 完成=%s 警告=%s" % (label, len(starts(c, "q")), c.done, w))
for tag, kw, label in (("h5t", {"listed": "proj"}, "專案代理、資料夾確切受信任"), ("h5f", {"args": ("--trust-workspace",)}, "--trust-workspace"),
                       ("h5at", {"where": "add", "listed": "add"}, "--add-dir 資料夾受信任"), ("h6u", {"where": "user"}, "使用者代理、資料夾未受信任")):
    c = trust_case(tag, **kw)
    check("21-" + tag, len(starts(c, "q")) == 1 and c.done, "%s → 啟動：啟動=%d 完成=%s" % (label, len(starts(c, "q")), c.done))
c = trust_case("h5g", listed="grand")
check("21-h5g", not starts(c, "q") and c.done and len(warns(c)) >= 1, "只信任上上層 → 不啟動、有警告：啟動=%d 警告=%s" % (len(starts(c, "q")), warns(c)))
c = trust_case("h5ab", where="add", listed="both")
check("21-h5ab", len(starts(c, "q")) == 1 and c.done, "--add-dir 資料夾與工作目錄都列入 → 啟動：%d" % len(starts(c, "q")))
# repo 內（REQ-293「確切受信任」）：<情境>/ 為 git repo 根目錄，工作目錄是其下的 proj
for tag, line, want in (("repo-root", "parent", 1), ("repo-outer", "grand", 0)):
    c = new(tag, trust=False)
    subprocess.run(["git", "init", "-q", c.d], check=True)
    agent_md(c, c.P, "zt", inline=[("q", "q")])
    put(c.home + "/.config/ommd/trusted-folders", {"parent": c.d, "grand": os.path.dirname(c.d)}[line] + "\n")
    plan(c, {"main": [AGENT("zt")]})
    c.run("-p", "go", *BYPASS)
    done = "DONE-zt" in got(c, "main")
    check("21-" + tag, len(starts(c, "q")) == want and done, "git repo 內、清單列%s → %s：啟動=%d 完成=%s 警告=%s" % (
        {"parent": " repo 根目錄（工作目錄的上層）", "grand": " repo 之外的上層"}[line], "啟動" if want else "不啟動", len(starts(c, "q")), done, warns(c)))
c = new("h6c", trust=False)
plan(c, {"main": [AGENT("zt")]})
c.run("-p", "go", "--agents", json.dumps({"zt": {"description": "qa", "prompt": "QAMARK[zt] x", "mcpServers": [{"q": srv(c, "q")}]}}), *BYPASS)
check("21-h6c", len(starts(c, "q")) == 1, "--agents、資料夾未受信任 → 啟動：%d" % len(starts(c, "q")))
finish()
PY
