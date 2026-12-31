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
ASK = r"1\. Yes\b(?:(?!1\. Yes\b)[\s\S]){0,400}?\d\. No\b"    # SA-355：核准選單；項數依工具而異（REQ-316 FR-316-08）
def pick_no(c): c.tm("send-keys", "-t", c.tag, "-l", re.findall(r"(\d)\. No\b", c.screen())[-1])     # No 的編號從畫面取（不送 Enter；選 No 會中斷回合）
def pick_yes(c): c.tm("send-keys", "-t", c.tag, "Enter")      # Enter = 游標所在的 Yes（游標預設在第 1 項）
UUID = "00000000-0000-4000-8000-000000000000"
MAN = ("--permission-mode", "default")
def free(c):
    return {"read": {"path": c.proj + "/f.txt"}, "glob": {"pattern": "*.txt"}, "grep": {"pattern": "QA-DATA", "path": c.proj}, "todowrite": {"operation": "create", "content": "qa-todo"},
            "Agent": {"description": "qa sub", "prompt": "SUBTASK-QA"}, "create_subagent": {"agent_type": "general-purpose"}, "list_subagents": {},
            "get_subagent": {"subagent_id": UUID}, "terminate_subagent": {"subagent_id": UUID},
            "EnterWorktreeTool": {"name": "qa-wt"}, "ExitWorktreeTool": {"action": "keep"},
            "ListMcpResourcesTool": {}, "ReadMcpResourceTool": {"server": "qa", "uri": "qa://x"}}
def gated(c):
    return {"bash": {"command": "touch %s/ran; cat /etc/hostname" % c.d}, "write": {"path": c.proj + "/w.txt", "content": "x"}, "edit": {"path": c.proj + "/f.txt", "old_string": "QA-DATA", "new_string": "CHANGED"},
            "webfetch": {"url": URL + "/fetch"}, "memory": {"conversation": "decided: qa"}, "fs": {"operation": "write", "path": c.proj + "/fs.txt", "content": "x"},
            MCP: MCP_ARGS}

# 每個情境都是 git 庫：庫內 worktree .claude/worktrees/in1（免權限）、庫外 worktree <情境>/out1（需核准）
GE = {"GIT_AUTHOR_NAME": "qa", "GIT_AUTHOR_EMAIL": "qa@example.invalid", "GIT_COMMITTER_NAME": "qa", "GIT_COMMITTER_EMAIL": "qa@example.invalid"}
def git(c, *a):
    return subprocess.run(["git", "-C", c.proj, *a], env=dict(os.environ, HOME=c.home, **GE), stdout=subprocess.PIPE, stderr=subprocess.DEVNULL).stdout.decode("utf-8", "replace")
def repo(c):
    git(c, "init", "-q", "-b", "main"); git(c, "add", "-A"); git(c, "commit", "-q", "-m", "init")
    git(c, "worktree", "add", "-q", "-b", "wt-in1", c.proj + "/.claude/worktrees/in1")
    git(c, "worktree", "add", "-q", "-b", "wt-out1", c.d + "/out1")
def new(tag, table, tool, **layers):
    c = Case(tag, **layers)
    put(c.proj + "/f.txt", "QA-DATA\n")
    repo(c)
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
        pick_no(c)
        c.wait("STUB-DONE", 15)
    check("2/" + ("mcp" if tool == MCP else tool), r == "詢問" and not before and not changed(c), "互動 Manual：%s（含 Manual mode 原因=%s）；答 n 後結果「%s」；副作用 %s" % (r, why, one(text_of(c.results), 110), changed(c)))

def tui_yes(tool, name):
    c = new("t-yes-" + name, gated, tool)
    r = session(c, *MAN)
    pick_yes(c)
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

FREE = ["read", "glob", "grep", "todowrite", "Agent", "create_subagent", "list_subagents", "get_subagent", "terminate_subagent", "EnterWorktreeTool", "ExitWorktreeTool", "ListMcpResourcesTool", "ReadMcpResourceTool"]
GATED = ["bash", "write", "edit", "webfetch", "memory", MCP] + ([] if NEW else ["fs"])
par([lambda t=t: tui_free(t) for t in FREE] + [lambda: tui_free("EnterPlanMode", lambda c: {"EnterPlanMode": {}})] + [lambda t=t: tui_gated(t) for t in GATED] + [lambda: tui_yes("bash", "bash"), lambda: tui_yes(MCP, "mcp")] + ([no_fs] if NEW else []) +
    [lambda t=t: deny(t) for t in ("todowrite", "read", "glob", "grep", "Agent", "create_subagent", "list_subagents", "get_subagent", "terminate_subagent")] + [lambda t=t: ask(t) for t in ("todowrite", "read")], 8)
headless()

# ---- AC-189-32（FR-189-13 權限表）與 D-095 Redo 範圍 1～4 ----
import glob as G
REJ = DENIED + r'|"error"|No such tool'
MODES = ["default", "acceptEdits", "plan", "dontAsk", "bypassPermissions"]
SUBS = ["create_subagent", "list_subagents", "get_subagent", "terminate_subagent"]
def paths(tag):
    d = "%s/%s" % (ROOT, tag)
    return d + "/proj/.claude/worktrees/in1", d + "/out1"
def wcase(tag, calls, **layers):
    c = Case(tag, answer=script(calls), **layers)
    put(c.proj + "/f.txt", "QA-DATA\n"); repo(c)
    return c
def res(c, i):
    r = c.results
    return text_of(r[i]) if len(r) > i else "(無結果)"
def wts(c):
    return len([l for l in git(c, "worktree", "list", "--porcelain").splitlines() if l.startswith("worktree ")])
def branch(c, b):
    return b in git(c, "branch", "--list", b)
def mrun(c, m, *extra):
    return c.run("--permission-mode", m, *extra, "-p", "hi")

def s_name_path(m):
    t = "w-%s" % m[:3]
    c = wcase(t + "-1", [("EnterWorktreeTool", {"name": "nm"})]); mrun(c, m); o = res(c, 0)
    check("1/%s/name" % m, "Created worktree" in o and not re.search(REJ, o) and branch(c, "worktree-nm"), "name 建立並進入（%s，免權限）：「%s」" % (m, one(o, 300)))
    c = wcase(t + "-2", [("EnterWorktreeTool", {"path": paths(t + "-2")[0]})]); mrun(c, m); o = res(c, 0)
    check("1/%s/path-in" % m, not re.search(REJ, o), "path 進入庫內 worktree（%s，免權限）：「%s」" % (m, one(o, 300)))
    c = wcase(t + "-3", [("EnterWorktreeTool", {"path": paths(t + "-3")[1]})]); mrun(c, m); o = res(c, 0)
    check("2/%s/path-out" % m, bool(re.search(REJ, o)) and wts(c) == 3, "path 進入庫外 worktree（%s，需核准，-p 拒絕）：「%s」" % (m, one(o, 300)))
    c = wcase(t + "-4", [("EnterWorktreeTool", {"path": paths(t + "-4")[0]}), ("ExitWorktreeTool", {"action": "keep"})]); mrun(c, m); o = res(c, 1)
    check("1/%s/keep" % m, not re.search(REJ, o) and wts(c) == 3, "keep（%s，免權限）：「%s」" % (m, one(o, 300)))
    c = wcase(t + "-5", [("EnterWorktreeTool", {"name": "nm2"}), ("ExitWorktreeTool", {"action": "remove"})]); mrun(c, m); o = res(c, 1)
    check("1/%s/remove-clean" % m, not re.search(REJ, o) and wts(c) == 3 and not branch(c, "worktree-nm2"), "沒有變更的 remove（%s，免權限，連分支一併刪）：「%s」" % (m, one(o, 300)))

def s_changed(m, discard, allow_exit=False):
    t = "w6-%s-%s%s" % (m[:3],"d" if discard else "n", "x" if allow_exit else "")
    args = {"action": "remove", **({"discard_changes": True} if discard else {})}
    allow = ["write", "Write"] + (["ExitWorktreeTool", "ExitWorktree"] if allow_exit else [])
    c = wcase(t, [("EnterWorktreeTool", {"name": "ch"}), ("write", {"path": "u.txt", "content": "x"}), ("ExitWorktreeTool", args)], user={"permissions": {"allow": allow}})
    mrun(c, m); o = res(c, 2)
    made = not re.search(REJ, res(c, 1))      # 前置：Write 未追蹤檔成功（移除後檔案已不存在，不能事後檢查）
    removed = wts(c) == 3
    exp_removed = discard and (m == "bypassPermissions" or allow_exit)
    want = bool(made) and removed == exp_removed and bool(re.search(REJ, o)) == (not exp_removed)
    check("2/%s/changed-%s%s" % (m, "discard" if discard else "nodiscard", "+allow" if allow_exit else ""), want,
          "有未追蹤檔案的 remove（%s，discard=%s，ExitWorktree 允許=%s）：移除=%s；前置未追蹤檔=%s；「%s」" % (m, discard, allow_exit, removed, bool(made), one(o, 130)))

def s_rules(m, label, user, calls, expect_rej=True, idx=0):
    t = "r-%s-%s" % (label, m[:3])
    IN, OUT = paths(t)
    c = wcase(t, calls(IN, OUT), user={"permissions": user})
    mrun(c, m); o = res(c, idx)
    ok = bool(re.search(REJ, o)) == expect_rej and not branch(c, "worktree-dn") and not branch(c, "worktree-an")
    check("3/%s/%s" % (label, m), ok, "%s（%s）：「%s」" % (label, m, one(o, 130)))

def s_tui_out():
    t = "ti-out"; IN, OUT = paths(t)
    c = wcase(t, [("EnterWorktreeTool", {"path": OUT})])
    r = session(c, *MAN); n = len(re.findall(ASK, c.screen()))
    pick_no(c); c.wait("STUB-DONE", 15)
    check("2/tui-out", r == "詢問" and n == 1 and wts(c) == 3, "互動 default，path 進入庫外 worktree：%s，詢問次數 %d；答 n 後 worktree 數 %d" % (r, n, wts(c)))

def s_tui_rm():
    t = "ti-rm"
    c = wcase(t, [("EnterWorktreeTool", {"name": "tr"}), ("write", {"path": "u.txt", "content": "x"}), ("ExitWorktreeTool", {"action": "remove", "discard_changes": True})], user={"permissions": {"allow": ["write", "Write"]}})
    r = session(c, *MAN); n = len(re.findall(ASK, c.screen()))
    pick_no(c); c.wait("STUB-DONE", 15)
    check("2/tui-rm", r == "詢問" and n == 1 and wts(c) == 4, "互動 default，有未追蹤檔案的 remove 加 discard_changes：%s，詢問次數 %d；答 n 後檔案保留 worktree 數 %d" % (r, n, wts(c)))

MAP = {"EnterWorktree": "EnterWorktreeTool", "ExitWorktree": "ExitWorktreeTool"}
SWEEP = ["Agent", "EnterPlanMode", "EnterWorktreeTool", "ExitPlanMode", "ExitWorktreeTool", "EnterWorktree", "ExitWorktree", "ListMcpResourcesTool", "ReadMcpResourceTool",
         "Skill", "bash", "create_subagent", "edit", "get_subagent", "glob", "grep", "list_subagents", "memory", "read", "terminate_subagent", "todowrite", "webfetch", "write", "SendMessage", "sendmessage"]
def s_sweep(i, name):
    c = Case("sw%d" % i, user={"permissions": {"deny": [name]}}).run("-p", "hi")
    tools = c.reqs[0]["tools"] if c.reqs else []
    warn = re.search(r"not in effect|ignoring", c.err) is not None
    gone = MAP.get(name, name) not in tools
    check("3/sweep/" + name, gone and not warn and bool(c.reqs), "permissions.deny [%s] 裸名：工具仍提供給模型=%s；規則警告=%s" % (name, MAP.get(name, name) in tools, warn))

def s_subfam():
    c = Case("subfam", user={"permissions": {"deny": ["Agent"]}}).run("-p", "hi")
    tools = c.reqs[0]["tools"] if c.reqs else []
    check("3/deny-Agent-family", all(s not in tools for s in SUBS) and "Agent" not in tools and bool(c.reqs), "deny [Agent]：subagent 家族仍提供給模型=%s" % [s for s in SUBS if s in tools])
def s_disallowed(name):
    c = Case("dis-" + name).run("--disallowed-tools", name, "-p", "hi")
    tools = c.reqs[0]["tools"] if c.reqs else []
    warn = re.search(r"ignoring|not in effect", c.err) is not None
    check("3/disallowed/" + name, name not in tools and not warn and bool(c.reqs), "--disallowed-tools %s：仍提供給模型=%s；警告=%s" % (name, name in tools, warn))

jobs = []
for m in MODES:
    jobs.append(lambda m=m: s_name_path(m))
    jobs.append(lambda m=m: s_changed(m, False) if m != "plan" else None)
    jobs.append(lambda m=m: s_changed(m, True) if m != "plan" else None)
    if m in ("default", "dontAsk"):
        jobs.append(lambda m=m: s_changed(m, True, allow_exit=True))
for m in ("default", "plan", "bypassPermissions"):
    jobs.append(lambda m=m: s_rules(m, "deny-EnterWorktreeTool", {"deny": ["EnterWorktreeTool"]}, lambda IN, OUT: [("EnterWorktreeTool", {"name": "dn"})]))
    jobs.append(lambda m=m: s_rules(m, "ask-EnterWorktreeTool", {"ask": ["EnterWorktreeTool"]}, lambda IN, OUT: [("EnterWorktreeTool", {"name": "an"})]))
    jobs.append(lambda m=m: s_rules(m, "deny-ExitWorktreeTool", {"deny": ["ExitWorktreeTool"]}, lambda IN, OUT: [("EnterWorktreeTool", {"name": "dx"}), ("ExitWorktreeTool", {"action": "keep"})], idx=1))
for m in ("default", "plan"):
    jobs.append(lambda m=m: s_rules(m, "allow-EnterWorktreeTool-out", {"allow": ["EnterWorktreeTool"]}, lambda IN, OUT: [("EnterWorktreeTool", {"path": OUT})]))
    jobs.append(lambda m=m: s_rules(m, "additionalDirectories-out", {"additionalDirectories": [paths("r-additionalDirectories-out-" + m[:3])[1]]}, lambda IN, OUT: [("EnterWorktreeTool", {"path": OUT})]))
jobs += [lambda: s_tui_out(), lambda: s_tui_rm(), lambda: s_subfam()]
jobs += [lambda i=i, n=n: s_sweep(i, n) for i, n in enumerate(SWEEP)]
jobs += [lambda n=n: s_disallowed(n) for n in SUBS + ["SendMessage"]]
par(jobs, 8)
print("SKIP 2/changed-plan：plan 模式阻擋 Write，-p 無法在 worktree 製造未追蹤檔案；無法實測（環境限制）", flush=True)

def other(tag, title, rule, *args):
    c = new(tag, free, "create_subagent", **({"user": {"permissions": {"deny": [rule]}}} if rule else {})).run(*args, *MAN, "-p", "hi")
    info("3/create_subagent", "%s：工具有給模型=%s；結果「%s」；stderr「%s」" % (title, "create_subagent" in c.reqs[0]["tools"] if c.reqs else "無請求", one(text_of(c.results), 110), one(c.err.replace(ROOT, "<ROOT>"), 330)))
par([lambda: other("o1", "deny [create_subagent]", "create_subagent"), lambda: other("o2", "deny [Agent]", "Agent"), lambda: other("o3", "deny [*]", "*"), lambda: other("o4", "--disallowed-tools create_subagent", None, "--disallowed-tools", "create_subagent")])
seen = sorted({t for q in list(REQS.values()) for r in q for t in r["tools"]})
info("工具", "模型實際收到的內建工具：%s" % seen)
finish()
PY
