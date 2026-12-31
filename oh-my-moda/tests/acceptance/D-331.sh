#!/usr/bin/env bash
# 驗收腳本 D-331（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-332-agent-definition-files.md，
# FR-332-25～28、AC-332-27～30；docs/usage.md「子代理可再委派自訂代理」）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。只用本機 stub 與隔離 HOME，不需要金鑰。約 30 秒。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec timeout 250 python3 -I - "$SB" "$BIN" "$HERE" D-331 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

AG = ".claude/agents"


def agent(path, name, extra="", mark=None):
    put("%s/%s.md" % (path, name), "---\nname: %s\ndescription: qa agent %s\n%s---\nQAMARK[%s] You are %s.\n" % (name, name, extra, mark or name, name))


def who(rec):
    m = re.search(r"QAMARK\[([^\]]+)\]", json.dumps(rec["req"].get("system"), ensure_ascii=False))
    return m.group(1) if m else "main"


def chain(nxt):
    """nxt：{呼叫者標記: subagent_type}。每個呼叫者第一次請求委派一次，收到結果後回 DONE-<呼叫者>。"""
    def f(r):
        w = who(r)
        done = any(isinstance(m.get("content"), list) and any(b.get("type") == "tool_result" for b in m["content"]) for m in r["req"]["messages"])
        if w in nxt and not done:
            return {"tool": "Agent", "input": {"subagent_type": nxt[w], "description": "qa " + nxt[w], "prompt": "go", "run_in_background": False}}
        return {"text": "DONE-" + w}
    return f


def case(tag, nxt, files, env=None, args=(), deny=None):
    e = {"OMMD_TRUST_WORKSPACE": "1"}
    e.update(env or {})
    layers = {"user": {"permissions": {"deny": deny}}} if deny else {}
    c = Case(tag, chain(nxt), env=e, **layers)
    for where, name, extra, mark in files:
        agent({"u": c.home + "/" + AG, "p": c.proj + "/" + AG, "plg": c.d + "/plg/agents"}[where], name, extra, mark)
    if any(f[0] == "plg" for f in files):
        put(c.d + "/plg/.claude-plugin/plugin.json", {"name": "qaplg", "version": "0.0.1", "description": "qa"})
        args = (*args, "--plugin-dir", c.d + "/plg")
    c.run("-p", "start", "--permission-mode", "bypassPermissions", *args)
    return c


def ran(c):
    return [who(r) for r in c.reqs]


def first(c, w):
    return next((r for r in c.reqs if who(r) == w), None)


def has_agent(c, w):
    r = first(c, w)
    return r is not None and "Agent" in r["tools"]


def result_of(c, w):
    """呼叫者 w 收到的 Agent 工具結果文字。"""
    for r in c.reqs:
        if who(r) == w and r["results"]:
            return text_of(r["results"])
    return ""


def listing(c, w):
    """呼叫者 w 第一次請求中可見的代理名稱（整份請求內找 qa agent 說明）。"""
    r = first(c, w)
    s = json.dumps(r["req"], ensure_ascii=False) if r else ""
    return sorted(set(re.findall(r"qa agent ([A-Za-z0-9_-]+)", s)))


def U(*names):
    return [("u", n, "", None) for n in names]


# AC-332-27 / FR-25
c = case("n27", {"main": "zt", "zt": "other"}, U("zt", "other"))
check("27", ran(c)[:3] == ["main", "zt", "other"] and "DONE-other" in result_of(c, "zt") and c.rc == 0,
      "使用者層 zt 再委派 other：請求序列=%s、zt 收到=%r、rc=%s" % (ran(c), one(result_of(c, "zt"), 120), c.rc))
c = case("n27c", {"main": "other"}, U("zt", "other"))
check("27-對照", "other" in ran(c) and "DONE-other" in result_of(c, "main"), "主會話直接委派 other：%s" % ran(c))

# FR-25：清單與主會話相同（使用者、專案、--agents），各來源都能由子代理委派
files = U("zt", "usr1") + [("p", "prj1", "", None)]
cli = ("--agents", json.dumps({"cli1": {"description": "qa agent cli1", "prompt": "QAMARK[cli1] You are cli1."}}))
for tag, target in (("l-u", "usr1"), ("l-p", "prj1"), ("l-c", "cli1")):
    c = case(tag, {"main": "zt", "zt": target}, files, args=cli)
    a, b = listing(c, "main"), listing(c, "zt")
    check("25-" + target, target in ran(c) and ("DONE-" + target) in result_of(c, "zt") and a == b and {"zt", "usr1", "prj1", "cli1"} <= set(b),
          "子代理委派 %s：序列=%s；主清單=%s 子清單=%s" % (target, ran(c), a, b))
# 外掛 agents/：usage.md 記載 v0.12.0 尚未載入；只驗子代理與主會話一致
g = [("u", "zt", "", None), ("plg", "plg1", "", None)]
m = case("g-main", {"main": "qaplg:plg1"}, g)
n = case("g-nest", {"main": "zt", "zt": "qaplg:plg1"}, g)
check("25-外掛一致", ("plg1" in ran(m)) == ("plg1" in ran(n)) and listing(m, "main") == listing(n, "zt"),
      "主會話與子代理對外掛代理一致：主會話建立=%s 子代理建立=%s；清單 %s／%s" % ("plg1" in ran(m), "plg1" in ran(n), listing(m, "main"), listing(n, "zt")))
# FR-25 同名：專案高於使用者
c = case("dup", {"main": "zt", "zt": "dup"}, U("zt") + [("u", "dup", "", "dup-user"), ("p", "dup", "", "dup-proj")])
check("25-同名", "dup-proj" in ran(c) and "dup-user" not in ran(c), "子代理委派同名代理取專案層：%s" % ran(c))

# AC-332-28 / FR-26
CHAIN = {"main": "a1", "a1": "a2", "a2": "a3", "a3": "a4", "a4": "a5"}
A = U("a1", "a2", "a3", "a4", "a5")


def depth(tag, val, limit):
    env = {} if val is None else {"CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH": val}
    c = case(tag, CHAIN, A, env=env)
    want = ["a%d" % i for i in range(1, limit + 1)]
    got = sorted({w for w in ran(c) if w != "main"})
    last = "a%d" % limit
    lacks = [w for w in want if not has_agent(c, w)]
    res = result_of(c, last)
    check(tag, got == want and lacks == [last] and res != "" and "DONE-a%d" % (limit + 1) not in res and c.rc == 0,
          "MAX_DEPTH=%r：建立=%s（預期 %s）、沒有 Agent 工具的層=%s（預期 %s）、到頂層硬呼叫 Agent 的結果=%r、rc=%s" % (val, got, want, lacks, [last], one(res, 100), c.rc))


for tag, val, limit in (("28-default", None, 3), ("28-0", "0", 3), ("28-abc", "abc", 3), ("28-neg", "-1", 3), ("28-empty", "", 3), ("28-plus", "+2", 3), ("28-1", "1", 1), ("28-2", "2", 2), ("28-4", "4", 4)):
    depth(tag, val, limit)

# AC-332-29 / FR-27
c = case("29a", {"main": "zt", "zt": "other"}, [("u", "zt", "tools: Agent(third), Read\n", None)] + U("other", "third"))
check("29-括弧", "other" in ran(c) and "DONE-other" in result_of(c, "zt"), "tools: Agent(third) 的括弧清單被忽略，仍可委派 other：%s 工具=%s" % (ran(c), first(c, "zt") and first(c, "zt")["tools"]))
for tag, extra, label in (("29b", "tools: Read, Bash\n", "tools 省略 Agent"), ("29c", "disallowedTools: Agent\n", "disallowedTools: Agent")):
    c = case(tag, {"main": "zt", "zt": "other"}, [("u", "zt", extra, None)] + U("other"))
    check("29-" + tag, "zt" in ran(c) and "other" not in ran(c) and not has_agent(c, "zt"), "%s → 不能委派：序列=%s 工具=%s 結果=%r" % (label, ran(c), first(c, "zt") and first(c, "zt")["tools"], one(result_of(c, "zt"), 100)))
c = case("29d", {"main": "zt", "zt": "other"}, [("u", "zt", "tools: Agent, Read\n", None)] + U("other"))
check("29-對照", "other" in ran(c) and has_agent(c, "zt"), "對照 tools: Agent, Read → 可委派：%s" % ran(c))

# AC-332-30 / FR-28
c = case("30a", {"main": "zt", "zt": "other"}, U("zt", "other", "third"), deny=["Agent(other)"])
check("30-deny", "zt" in ran(c) and "other" not in ran(c) and "other" not in listing(c, "zt") and "third" in listing(c, "zt") and listing(c, "zt") == listing(c, "main"),
      "deny Agent(other)：子代理清單=%s 主清單=%s 序列=%s 結果=%r" % (listing(c, "zt"), listing(c, "main"), ran(c), one(result_of(c, "zt"), 100)))
c = case("30b", {"main": "zt", "zt": "third"}, U("zt", "other", "third"), deny=["Agent(other)"])
check("30-deny對照", "third" in ran(c), "同一 deny 下委派未被擋的 third：%s" % ran(c))
EMPTY = [("u", "empty", "tools: NoSuchTool\n", None)]
c = case("30c", {"main": "zt", "zt": "empty"}, U("zt") + EMPTY)
check("30-零工具", "zt" in ran(c) and "empty" not in ran(c) and result_of(c, "zt") != "", "巢狀層零可用工具 → 拒絕、不送子代理請求：序列=%s 結果=%r" % (ran(c), one(result_of(c, "zt"), 160)))
finish()
PY
