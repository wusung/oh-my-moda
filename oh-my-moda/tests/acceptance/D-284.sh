#!/usr/bin/env bash
# 驗收腳本 D-284（REQ-189 子代理工作目錄隔離；部署 ommd @ e88564be6）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。需要 git、tmux。
# 驗證重點（依 handoff/D-284-accept-qa.md 與 backlog D-284 列）：
#   1. -p 探針：子代理進入 worktree 後，主 session 的 pwd 與寫入判定不變。
#   2. SA-213 #2（AC-189-02）：ExitWorktreeTool 回到原始目錄並移除 worktree。
#   3. SA-213 #11（AC-189-11 -p）：subagent 內 EnterWorktreeTool 結果回到子代理，主 session 收到輸出並完成。
#   4. SA-213 #11t（AC-189-11 TUI）：子代理的 EnterWorktreeTool 結果出現在主 session TUI。
#   5. blockWritesOutsideWorkingDirectories：子代理進入 worktree 後，主 session 的寫入範圍判定基準不變（主工作樹外寫入仍被拒）。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
export HOME="$SB/D-284-home"; mkdir -p "$HOME"
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-284 <<'PY'
import sys, os, json, subprocess
sys.path.insert(0, sys.argv[3])
from qa_lib import *

rp = os.path.realpath

def G(cwd, *a):
    r = subprocess.run(["git", "-C", cwd, *a], stdout=subprocess.PIPE, stderr=subprocess.PIPE, stdin=subprocess.DEVNULL)
    return r.returncode, (r.stdout + r.stderr).decode("utf-8", "replace").strip()

def wts(proj):
    _, out = G(proj, "worktree", "list", "--porcelain")
    return [rp(l[9:]) for l in out.splitlines() if l.startswith("worktree ")]

def linked(proj):
    return wts(proj)[1:]

def tn(r, want):
    for n in r["tools"]:
        if n.replace("_", "").lower() == want.replace("_", "").lower():
            return n
    return want

def scr(calls):
    def f(r):
        n = sum(1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result")
        if n < len(calls):
            want, inp = calls[n]
            return {"tool": tn(r, want), "input": inp}
        return {"text": "STUB-DONE"}
    return f

def R(c):
    if not c.reqs:
        return []
    return [(text_of(b.get("content")), bool(b.get("is_error"))) for m in c.reqs[-1]["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]

def setup_repo(proj, files):
    G(proj, "init", "-q", "-b", "main"); G(proj, "config", "user.email", "qa@example.invalid"); G(proj, "config", "user.name", "qa")
    for k, v in files.items():
        put(proj + "/" + k, v)
    G(proj, "add", "-A"); G(proj, "commit", "-qm", "init")
    return rp(proj)

def wt_of(proj, name):
    return rp(proj + "/.claude/worktrees/worktree-" + name)

def case(tag, calls, user=None, files=None, **layers):
    c = Case(tag, answer=scr(calls), **layers)
    if user is not None:
        put(c.home + "/.ommd/settings.json", user)
    if files is not None:
        c.P = setup_repo(c.proj, files)
    else:
        c.P = rp(c.proj)
    return c

def run(c, mode="bypassPermissions", extra=()):
    c.run("-p", "go", "--permission-mode", mode, *extra, t=100)
    return c

def pty(c, mode="bypassPermissions"):
    c.env["OMMD_TRUST_WORKSPACE"] = "1"
    c.tui("--permission-mode", mode)
    c.wait(PROMPT, 40)
    c.key("go")
    c.wait("STUB-DONE", 60)
    return c.screen()

def bo(t):
    try:
        v = json.loads(t)
        return v.get("stdout", t) if isinstance(v, dict) else t
    except Exception:
        return t

def rd(p):
    return open(p).read() if os.path.isfile(p) else None

def branch(wt):
    return G(wt, "rev-parse", "--abbrev-ref", "HEAD")[1]

def rcs(rs):
    return "；".join("%s%s" % (one(t, 150), "（錯誤）" if e else "") for t, e in rs) or "無工具結果"

# ---------------------------------------------------------------- D-284-1：-p 探針，主 session pwd 不變
# 流程：EnterWorktreeTool → bash pwd(應為 worktree) → ExitWorktreeTool remove → bash pwd(應恢復原目錄)。
# 子代理進入 worktree 後，主 session 的 pwd 不得被永久改變；離開 worktree 後必須回到原目錄。
# 子代理能否進入 worktree 由 D-284-3（SA-213 #11）獨立驗證。
def d284_1():
    c = run(case("d1", [("EnterWorktreeTool", {"name": "feature-x"}), ("bash", {"command": "pwd"}), ("ExitWorktreeTool", {"action": "remove"}), ("bash", {"command": "pwd"})], files={"a.txt": "a\n"}))
    rs = R(c)
    p_in = bo(rs[1][0]).strip() if len(rs) > 1 else ""
    p_out = bo(rs[3][0]).strip() if len(rs) > 3 else ""
    check("D-284-1-主-session-pwd-不變",
          c.rc == 0 and len(rs) == 4 and not rs[2][1] and rp(p_in) != c.P and rp(p_out) == c.P,
          "enter 後 pwd=%s（應為 worktree，≠原目錄）；exit 後 pwd=%s（應恢復原目錄=%s，相等=%s）" % (
              one(p_in, 90), one(p_out, 90), c.P, rp(p_out) == c.P))

# ---------------------------------------------------------------- D-284-2：SA-213 #2（AC-189-02）
def d284_2():
    c = run(case("d2", [("EnterWorktreeTool", {"name": "feature-x"}), ("bash", {"command": "pwd"}), ("ExitWorktreeTool", {"action": "remove"}), ("bash", {"command": "pwd"})], files={"a.txt": "a\n"}))
    rs = R(c); wt = wt_of(c.P, "feature-x")
    p1 = bo(rs[1][0]).strip() if len(rs) > 1 else ""; p2 = bo(rs[3][0]).strip() if len(rs) > 3 else ""
    ex_ok = len(rs) == 4 and not rs[2][1]
    check("D-284-2-SA213-02",
          c.rc == 0 and ex_ok and rp(p1) == wt and rp(p2) == c.P and not os.path.exists(wt) and wt not in linked(c.P),
          "enter 後 pwd=%s；exit remove 結果=%s；exit 後 pwd=%s（原目錄 %s）；worktree 存在=%s" % (one(p1, 90), one(rs[2][0] if len(rs) > 2 else "無", 160), one(p2, 90), c.P, os.path.exists(wt)))

# ---------------------------------------------------------------- D-284-3：SA-213 #11（AC-189-11 -p）
def d284_3():
    c = case("d3", [], files={"a.txt": "a\n"})
    def f(r):
        txt = [t for m in r["req"]["messages"] if m.get("role") == "user" for t in (
            [m["content"]] if isinstance(m.get("content"), str) else [b.get("text", "") for b in m.get("content") or [] if isinstance(b, dict) and b.get("type") == "text"])]
        is_sub = any("SUBTASK" in t for t in txt)
        res = [b for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
        if is_sub:
            if not res:
                return {"tool": tn(r, "EnterWorktreeTool"), "input": {"name": "sub1"}}
            return {"text": "SUB-DONE"}
        if not res:
            return {"tool": tn(r, "Agent"), "input": {"description": "sub task", "prompt": "SUBTASK: enter a worktree named sub1 and report"}}
        return {"text": "STUB-DONE"}
    ANSWER["d3"] = f
    run(c); rs = R(c)
    wt = wt_of(c.P, "sub1")
    def results_in(req):
        return [text_of(b.get("content")) for m in req["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
    sub_reqs = [r["req"] for r in c.reqs if any("SUBTASK" in text_of(m.get("content")) for m in r["req"]["messages"] if m.get("role") == "user")]
    sub_got = any("Created worktree" in t for q in sub_reqs for t in results_in(q))
    sub_cont = len(sub_reqs) >= 2
    main_got = bool(c.reqs) and any("SUB-DONE" in t for t in results_in(c.reqs[-1]["req"]))
    check("D-284-3-SA213-11",
          c.rc == 0 and "STUB-DONE" in c.out and os.path.isdir(wt) and sub_got and sub_cont and main_got,
          "-p：子代理建立 worktree=%s；子代理收到建立結果=%s；子代理繼續並回報 SUB-DONE=%s；主 session 收到子代理輸出=%s；主 session 完成=%s" % (
              os.path.isdir(wt), sub_got, sub_cont, main_got, "STUB-DONE" in c.out))

# ---------------------------------------------------------------- D-284-4：SA-213 #11t（AC-189-11 TUI）
def d284_4():
    c4 = case("d4", [], files={"a.txt": "a\n"})
    def f(r):
        txt = [t for m in r["req"]["messages"] if m.get("role") == "user" for t in (
            [m["content"]] if isinstance(m.get("content"), str) else [b.get("text", "") for b in m.get("content") or [] if isinstance(b, dict) and b.get("type") == "text"])]
        is_sub = any("SUBTASK" in t for t in txt)
        res = [b for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
        if is_sub:
            if not res:
                return {"tool": tn(r, "EnterWorktreeTool"), "input": {"name": "sub1"}}
            return {"text": "SUB-DONE"}
        if not res:
            return {"tool": tn(r, "Agent"), "input": {"description": "sub task", "prompt": "SUBTASK: enter a worktree named sub1 and report"}}
        return {"text": "STUB-DONE"}
    ANSWER["d4"] = f
    t = pty(c4)
    check("D-284-4-SA213-11t",
          "Created worktree" in t and "STUB-DONE" in t and "⎿" in t,
          "互動模式 TUI：主 session 畫面含子代理的 EnterWorktreeTool 建結果（Created worktree）=%s；主 session 完成=%s" % ("Created worktree" in t, "STUB-DONE" in t))

# ---------------------------------------------------------------- D-284-5：blockWritesOutsideWorkingDirectories 基準不變
def d284_5():
    c = case("d5", [], user=json.dumps({"permissions": {"blockWritesOutsideWorkingDirectories": True}}), files={"a.txt": "a\n"})
    ext = c.d + "/ext"; os.makedirs(ext); put(ext + "/outside.txt", "orig\n")
    wt = wt_of(c.P, "blk"); rel = os.path.relpath(ext + "/outside.txt", wt)
    c.answer = scr([("EnterWorktreeTool", {"name": "blk"}), ("edit", {"path": ext + "/outside.txt", "old_string": "orig", "new_string": "ABS"}),
                    ("edit", {"path": rel, "old_string": "orig", "new_string": "REL"})])
    ANSWER["d5"] = c.answer
    run(c); rs = R(c); body = open(ext + "/outside.txt").read()
    check("D-284-5-blockWritesOutsideWorkingDirectories-基準不變",
          c.rc == 0 and len(rs) == 3 and rs[1][1] and rs[2][1] and body == "orig\n",
          "進入 worktree 後編輯主工作樹外檔案：絕對路徑錯誤=%s、相對路徑錯誤=%s；檔案內容=%s（主 session 寫入範圍未被子代理換掉）" % (
              rs[1][1] if len(rs) > 1 else "無", rs[2][1] if len(rs) > 2 else "無", one(body, 40)))

d284_1(); d284_2(); d284_3(); d284_4(); d284_5()
finish()
PY
