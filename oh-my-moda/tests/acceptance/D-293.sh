#!/usr/bin/env bash
# 驗收腳本 D-293（backlog D-293：子代理連續遞迴呼叫 Agent 無深度上限、堆疊溢位 signal 6；REQ-307 AC-307-14 的遞迴情境）。
# 用法：bash <本檔> <沙盒路徑> <執行檔，例 ommd>
# 127.0.0.1 stub（qa_lib.py）。深度由請求分辨：每個子代理的首則訊息帶 DEEP-<層>。上限值依 D-331（預設 3、CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH 可調）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
exec python3 -I - "$SB" "$(command -v "$BIN")" "$HERE" D-293 <<'PY'
import sys; sys.path.insert(0, sys.argv[3]); from qa_lib import *

def depth_of(r):
    m = re.search(r"DEEP-(\d+)", text_of(r["req"]["messages"][0].get("content")))
    return int(m[1]) if m else 0
def has_result(r):
    last = r["req"]["messages"][-1].get("content")
    return isinstance(last, list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in last)
def agent_call(n):
    return {"tool": "Agent", "input": {"description": "d%d" % n, "prompt": "DEEP-%d call Agent again" % n, "subagent_type": "general-purpose"}}
def deep(r):
    """每一層都呼叫 Agent（即使工具清單沒有它），拿到結果就收斂。"""
    d = depth_of(r)
    return {"text": "BACK-%d" % d} if has_result(r) else agent_call(d + 1)
CRASH = r"(?i)overflowed its stack|stack overflow|signal 6|SIGABRT|SIGSEGV|panicked"
trust = {"OMMD_TRUST_WORKSPACE": "1"}
BYP = ("--permission-mode", "bypassPermissions")

def summary(c):
    depths = sorted({depth_of(r["req"] and r) for r in c.reqs})
    with_tool = sorted({depth_of(r) for r in c.reqs if "Agent" in r["tools"]})
    errs = [one(text_of(b.get("content")), 120) for r in c.reqs for b in r["results"] if b.get("is_error")]
    return depths, with_tool, errs

def recursion(tag, i, limit, env_extra, t=90):
    c = Case(tag, deep, env=dict(trust, **env_extra)).run(*BYP, "-p", "go", t=t)
    depths, with_tool, errs = summary(c)
    crashed = re.search(CRASH, c.out + c.err) is not None
    check(i, c.rc == 0 and not crashed and max(depths or [0]) == limit and with_tool == list(range(limit)) and len(errs) >= 1 and "BACK-0" in c.out,
          "rc=%s 崩潰訊息=%s 最深層=%s 帶 Agent 工具的層=%s 錯誤結果=%s stdout=%s" % (c.rc, crashed, max(depths or [0]), with_tool if limit < 10 else "%d 層" % len(with_tool), errs[:1], one(c.out, 60)))

def single():
    c = Case("one", lambda r: ({"text": "SUB-ONE"} if depth_of(r) else {"text": "STUB-DONE"} if has_result(r) else agent_call(1)), env=trust).run(*BYP, "-p", "go")
    got = text_of(c.results)
    check("2-single", c.rc == 0 and "SUB-ONE" in got and not any(b.get("is_error") for b in c.results) and "STUB-DONE" in c.out, "單層子代理：rc=%s 主代理收到=%s" % (c.rc, one(got, 120)))

def sequential():
    """連續 8 次單層呼叫：深度在結束時遞減，每次都成功。"""
    def ans(r):
        if depth_of(r): return {"text": "SUB-SEQ"}
        n = len([1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"])
        x = agent_call(1); x["input"]["description"] = "seq%d" % n
        return x if n < 8 else {"text": "STUB-DONE"}
    c = Case("seq", ans, env=trust).run(*BYP, "-p", "go")
    res = {b["tool_use_id"]: (bool(b.get("is_error")), text_of(b.get("content"))) for b in c.results}
    good = sum(1 for e, t in res.values() if not e and "SUB-SEQ" in t)
    check("3-sequential", c.rc == 0 and len(res) == 8 and good == 8, "連續 8 次單層呼叫：成功 %d／%d" % (good, len(res)))

def after_limit():
    """先遞迴到上限，回到主代理後再呼叫一次單層仍成功。"""
    def ans(r):
        d = depth_of(r)
        if d: return {"text": "BACK-%d" % d} if has_result(r) else agent_call(d + 1)
        n = len([1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"])
        x = agent_call(1); x["input"]["description"] = "round%d" % n
        return x if n < 2 else {"text": "STUB-DONE"}
    c = Case("again", ans, env=trust).run(*BYP, "-p", "go")
    n3 = sum(1 for r in c.reqs if depth_of(r) == 3 and not has_result(r))
    check("4-after-limit", c.rc == 0 and n3 == 2 and "STUB-DONE" in c.out, "兩輪遞迴各到第 3 層（第 3 層首次請求 %d 次），rc=%s" % (n3, c.rc))

def interactive():
    c = Case("tui", deep, env=trust)
    c.tui(*BYP); up = c.wait(PROMPT, 30); c.key("go"); done = c.wait("BACK-0", 40); time.sleep(1); s = c.screen()
    alive = c.tm("display-message", "-p", "-t", c.tag, "#{pane_dead}").strip() == "0"
    depths, with_tool, errs = summary(c); c.tm("kill-session", "-t", c.tag)
    check("5-interactive", up and done and alive and max(depths or [0]) == 3 and not re.search(CRASH, s), "互動模式遞迴：完成=%s 行程仍在=%s 最深層=%s 錯誤結果=%s" % (done, alive, max(depths or [0]), errs[:1]))

for f in (lambda: recursion("deep", "1-recursion", 3, {}), single, sequential, after_limit, interactive,
          lambda: recursion("d8", "6-limit8", 8, {"CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH": "8"}),
          lambda: recursion("d60", "7-limit60", 60, {"CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH": "60"}, t=200)):
    try: f()
    except Exception as e: check(getattr(f, "__name__", "case"), False, "執行例外：%r" % e)
finish()
PY
