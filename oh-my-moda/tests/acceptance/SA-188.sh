#!/usr/bin/env bash
# 驗收腳本 SA-188（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-188-notebook-edit.md；
# 另依 docs/usage.md「NotebookEdit 工具」與 backlog SA-188 列）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。
# 只用本機 stub 模型與隔離 HOME。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
export HOME="$SB/SA-188-home"; mkdir -p "$HOME"
exec python3 -I - "$SB" "$BIN" "$HERE" SA-188 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

TRUST = {"OMMD_TRUST_WORKSPACE": "1"}


def nb(cells=None, ids=True):
    cells = cells or [("code", "print('hello')")]
    out = []
    for i, (t, s) in enumerate(cells):
        c = {"cell_type": t, "metadata": {}, "source": s}
        if ids:
            c["id"] = "c%d" % i
        if t == "code":
            c.update(execution_count=3, outputs=[{"output_type": "stream", "name": "stdout", "text": "OLD-OUT\n"}])
        out.append(c)
    return json.dumps({"cells": out, "metadata": {}, "nbformat": 4, "nbformat_minor": 5 if ids else 4}, indent=1)


def load(p):
    return json.load(open(p))["cells"]


def rd(p):
    return open(p, "rb").read()


class Run:
    """一個 -p 情境：stub 依序呼叫工具。calls 中的 {P} 換成專案目錄絕對路徑。"""

    def __init__(self, tag, calls, *args, files=None, mode="acceptEdits", pre=None, **kw):
        kw.setdefault("env", dict(TRUST))
        c = self.c = Case(tag, **kw)
        for k, v in (files if files is not None else {"test.ipynb": nb()}).items():
            p = os.path.join(c.proj, k)
            os.makedirs(os.path.dirname(p), exist_ok=True)
            open(p, "wb").write(v if isinstance(v, bytes) else v.encode())
        if pre:
            pre(c)
        calls = json.loads(json.dumps(calls).replace("{P}", c.proj).replace("{H}", c.d))
        ANSWER[tag] = script(calls)
        c.run("-p", "QA-RUN", *(["--permission-mode", mode] if mode else []), *args)
        self.p = lambda n="test.ipynb": os.path.join(c.proj, n)

    @property
    def res(self):
        seen = {}
        for b in self.c.results:
            seen[b["tool_use_id"]] = b
        return [(bool(b.get("is_error")), text_of(b.get("content"))) for b in seen.values()]

    def show(self):
        return "rc=%s 結果=%s err=%s" % (self.c.rc, one(self.res, 300), one(self.c.err, 200))


def E(path="{P}/test.ipynb", **kw):
    return ("NotebookEdit", dict(notebook_path=path, **kw))


REP = dict(cell_id="c0", new_source="print('world')")


def changed(p):
    c = load(p)[0]
    return c["source"] == "print('world')" and c["execution_count"] is None and c["outputs"] == []


def ac01():
    r = Run("a01", [E(edit_mode="replace", **REP)])
    check("AC-01-檔案", changed(r.p()), "replace 後 cell0=%r；%s" % (load(r.p())[0], r.show()))
    tools = r.c.reqs[0]["req"]["tools"]
    s = [t for t in tools if t["name"] == "NotebookEdit"]
    pr = s[0]["input_schema"] if s else {}
    info("FR-01", "schema=%s" % json.dumps(pr, ensure_ascii=False)[:700])
    check("FR-01", s and set(pr.get("properties", {})) >= {"notebook_path", "cell_id", "new_source", "cell_type", "edit_mode"} and "notebook_path" in pr.get("required", []), "請求含 NotebookEdit 工具與五個參數")
    r = Run("a01m", [E(cell_id="c1", new_source="# 改")], files={"test.ipynb": nb([("code", "x"), ("markdown", "# 舊")])})
    c = load(r.p())
    check("FR-03-markdown", c[1]["source"] == "# 改" and c[0]["outputs"] != [] and "outputs" not in c[1], "markdown 只改 source、其他儲格不動：%r" % c[1])


def ac02():
    r = Run("a02", [E(edit_mode="insert", cell_type="markdown", new_source="# 新說明")])
    c = load(r.p())
    check("AC-02", len(c) == 2 and c[0]["cell_type"] == "markdown" and c[0]["source"] == "# 新說明" and c[1]["source"] == "print('hello')", "insert 無 cell_id：%r %s" % ([(x["cell_type"], x["source"]) for x in c], r.show()))
    r = Run("a02b", [E(edit_mode="insert", cell_type="code", cell_id="c0", new_source="y=1")], files={"test.ipynb": nb([("code", "a"), ("code", "b")])})
    c = load(r.p())
    check("FR-04", [x["source"] for x in c] == ["a", "y=1", "b"] and c[1].get("outputs") == [] and c[1].get("execution_count", 0) is None, "insert 在 c0 之後：%r" % c[1])
    r = Run("a02c", [E(edit_mode="insert", new_source="z")])
    check("FR-04-缺cell_type", r.res and r.res[0][0] and rd(r.p()) == nb().encode(), "insert 缺 cell_type 回錯誤、檔案不變：%s" % r.show())


def ac03():
    r = Run("a03", [E(cell_id="nope", new_source="z")])
    check("AC-03", r.res and r.res[0][0] and "cell not found" in r.res[0][1] and rd(r.p()) == nb().encode(), r.show())
    r = Run("a03d", [E(edit_mode="delete", cell_id="nope")])
    check("FR-05-不存在", r.res and r.res[0][0] and rd(r.p()) == nb().encode(), r.show())
    r = Run("a03e", [E(edit_mode="delete", cell_id="c0")], files={"test.ipynb": nb([("code", "a"), ("code", "b")])})
    check("FR-05-刪除", [x["source"] for x in load(r.p())] == ["b"] and r.res and not r.res[0][0], r.show())


def ac04():
    bad = nb().encode().replace(b"hello", b"h\xff\xfello")
    r = Run("a04", [E(**REP)], files={"test.ipynb": bad})
    check("AC-04", r.res and r.res[0][0] and "invalid UTF-8" in r.res[0][1] and rd(r.p()) == bad, r.show())


def ac05():
    f = {"notebooks/in.ipynb": nb(), "other/out.ipynb": nb()}
    rule = {"permissions": {"allow": ["Edit(notebooks/**)"]}}
    r = Run("a05", [E("{P}/other/out.ipynb", **REP), E("{P}/notebooks/in.ipynb", **REP)], files=f, mode="default", user=rule)
    check("AC-05", len(r.res) == 2 and r.res[0][0] and rd(r.p("other/out.ipynb")) == nb().encode(), "allow Edit(notebooks/**)，路徑外：%s" % one(r.res[:1]))
    check("AC-05-對照", len(r.res) == 2 and not r.res[1][0] and changed(r.p("notebooks/in.ipynb")), "路徑內放行：%s" % one(r.res[1:]))
    r = Run("a05d", [E("{P}/notebooks/in.ipynb", **REP), E("{P}/other/out.ipynb", **REP)], files=f, user={"permissions": {"deny": ["Edit(notebooks/**)"]}})
    check("usage-deny-Edit路徑", len(r.res) == 2 and r.res[0][0] and rd(r.p("notebooks/in.ipynb")) == nb().encode() and not r.res[1][0], "deny Edit(notebooks/**)：%s" % r.show())


def ac06():
    r = Run("a06", [E(**REP)], "--output-format", "stream-json", "--verbose")
    ok = False
    body = None
    if r.res:
        try:
            body = json.loads(r.res[0][1])
            ok = body.get("success") is True and body.get("operation") == "replace" and body.get("path", "").endswith("test.ipynb") and body.get("cell_id") == "c0"
        except ValueError:
            body = r.res[0][1]
    check("AC-06", r.c.rc == 0 and ok and "panic" not in r.c.err, "-p 結果=%r rc=%s" % (body, r.c.rc))


def ac07():
    r = Run("a07", [E(**REP)], mode="bypassPermissions", user={"permissions": {"deny": ["NotebookEdit"]}})
    check("AC-07-deny工具名", rd(r.p()) == nb().encode() and r.res and r.res[0][0], "deny NotebookEdit（bypass）：請求工具含 NotebookEdit=%s %s" % ("NotebookEdit" in r.c.reqs[0]["tools"], r.show()))
    r = Run("a07c", [E(**REP)], mode="bypassPermissions")
    check("AC-07-對照", changed(r.p()), "無 deny 時 bypass 執行：%s" % r.show())
    for tag, rule in (("a07p", "NotebookEdit(notebooks/**)"), ("a07e", "Edit(notebooks/**)")):
        r = Run(tag, [E("{P}/notebooks/in.ipynb", **REP)], files={"notebooks/in.ipynb": nb()}, mode="bypassPermissions", user={"permissions": {"deny": [rule]}})
        check("AC-07-別名" if tag == "a07p" else "AC-07-別名對照", r.res and r.res[0][0] and rd(r.p("notebooks/in.ipynb")) == nb().encode(),
              "deny %s（模型傳絕對路徑）：%s" % (rule, r.show()))
    r = Run("a07r", [("NotebookEdit", dict(notebook_path="notebooks/in.ipynb", **REP))], files={"notebooks/in.ipynb": nb()}, mode="bypassPermissions", user={"permissions": {"deny": ["NotebookEdit(notebooks/**)"]}})
    info("AC-07", "deny NotebookEdit(notebooks/**)（模型傳相對路徑）：%s" % r.show())
    for tag, rule in (("a07s", "NotebookEdit(**)"), ("a07x", "NotebookEdit(notebooks/in.ipynb)")):
        r = Run(tag, [("NotebookEdit", dict(notebook_path="notebooks/in.ipynb", **REP))], files={"notebooks/in.ipynb": nb()}, mode="bypassPermissions", user={"permissions": {"deny": [rule]}})
        info("AC-07", "deny %s（相對路徑）：%s" % (rule, one(r.res, 200)))
    for tag, mode, run in (("m1", "default", False), ("m2", "dontAsk", False), ("m3", "acceptEdits", True), ("m4", "plan", False)):
        r = Run(tag, [E(**REP)], mode=mode)
        same = rd(r.p()) == nb().encode()
        check("AC-12" if mode == "plan" else "AC-07-模式-" + mode, (changed(r.p()) if run else same and r.res and r.res[0][0]),
              "-p %s：%s%s" % (mode, "應執行 " if run else "應拒絕 ", r.show()))
        if mode == "plan":
            check("AC-12-不建子代理", len(r.c.reqs) == 2 and not any("subagent" in x[1] for x in r.res), "請求數=%d" % len(r.c.reqs))


def ac09():
    f = {"test.ipynb": nb([("code", "a"), ("code", "b")], ids=False)}
    r = Run("a09", [E(cell_id="cell-1", new_source="B2")], files=f)
    check("AC-09", [x["source"] for x in load(r.p())] == ["a", "B2"], "無 id 用 cell-1：%r %s" % ([x["source"] for x in load(r.p())], r.show()))
    before = nb([("code", "a"), ("code", "b")])
    r = Run("a09c", [E(cell_id="cell-1", new_source="B2")], files={"test.ipynb": before})
    check("AC-09-對照", r.res and r.res[0][0] and "cell not found" in r.res[0][1] and rd(r.p()) == before.encode(), "有 id 時用 cell-1：%s" % r.show())


def ac10():
    r = Run("a10", [E("{P}/test.json", **REP)], files={"test.json": nb()})
    check("AC-10", r.res and r.res[0][0] and "Not a .ipynb file" in r.res[0][1] and rd(r.p("test.json")) == nb().encode(), r.show())


def ac11():
    ino = {}
    r = Run("a11", [E(**REP)], pre=lambda c: ino.update(i=os.stat(c.proj + "/test.ipynb").st_ino))
    ls = sorted(os.listdir(r.c.proj))
    check("AC-11", changed(r.p()) and os.stat(r.p()).st_ino != ino["i"] and ls == ["test.ipynb"], "inode %s→%s，目錄=%r" % (ino["i"], os.stat(r.p()).st_ino, ls))


def fence():
    outside = lambda c: put(c.d + "/outside/x.ipynb", nb())
    for tag, mode in (("f1", "acceptEdits"),):
        a = Run(tag, [E("{H}/outside/x.ipynb", **REP)], mode=mode, pre=outside)
        b = Run(tag + "e", [("edit", {"path": "{H}/outside/x.ipynb", "old_string": "hello", "new_string": "world"})], mode=mode, pre=outside)
        check("AC-13-工作目錄外", a.res and a.res[0][0] and b.res and b.res[0][0] and rd(a.c.d + "/outside/x.ipynb") == nb().encode(),
              "NotebookEdit=%s；Edit=%s" % (one(a.res, 200), one(b.res, 200)))
    for name, path in (("git", ".git/x.ipynb"), ("claude", ".claude/x.ipynb")):
        a = Run("p" + name, [E("{P}/" + path, **REP)], files={path: nb()})
        b = Run("p" + name + "e", [("edit", {"path": "{P}/" + path, "old_string": "hello", "new_string": "world"})], files={path: nb()})
        check("AC-13-受保護-" + name, a.res and a.res[0][0] and b.res and b.res[0][0] and rd(a.p(path)) == nb().encode(),
              "NotebookEdit=%s；Edit=%s" % (one(a.res, 200), one(b.res, 200)))

    def git(c):
        for a in (["init", "-q"], ["add", "-A"], ["-c", "user.name=qa", "-c", "user.email=qa@example.invalid", "commit", "-qm", "i"]):
            subprocess.run(["git", "-C", c.proj, *a], env=dict(c.env), stdout=subprocess.DEVNULL, check=True)
    wt = []
    for tag, call in (("w1", E("{P}/test.ipynb", **REP)), ("w2", ("edit", {"path": "{P}/test.ipynb", "old_string": "hello", "new_string": "world"}))):
        r = Run(tag, [call], "--worktree", "qa", mode="bypassPermissions", pre=git)
        wt.append((r.res, rd(r.p()) == nb().encode(), r.show()))
    check("AC-13-worktree外", all(x[0] and x[0][0][0] and x[1] for x in wt), "NotebookEdit=%s；Edit=%s" % (wt[0][2], wt[1][2]))
    r = Run("w3", [E("test.ipynb", **REP)], "--worktree", "qa", mode="bypassPermissions", pre=git)
    check("AC-13-worktree內對照", r.res and not r.res[0][0], r.show())


def hooks():
    def cfg(matcher, event="PreToolUse", cmd=None):
        return lambda c: put(c.home + "/.ommd/settings.json", {"hooks": {event: [{"matcher": matcher, "hooks": [{"type": "command", "command": cmd or "cat >> %s/hook.log; echo >> %s/hook.log" % (c.d, c.d)}]}]}})

    def log(r):
        p = r.c.d + "/hook.log"
        return open(p).read() if os.path.exists(p) else ""
    r = Run("h1", [E("test.ipynb", **REP)], pre=cfg("NotebookEdit"))
    s = log(r)
    got = json.loads(s.splitlines()[0]) if s.strip() else {}
    check("AC-13-hook-匹配", got.get("tool_name") == "NotebookEdit" and got.get("tool_input", {}).get("notebook_path") == r.p(), "模型傳相對路徑，hook 收到 tool_input=%r" % got.get("tool_input"))
    r = Run("h2", [E(**REP)], pre=cfg("Edit"))
    check("AC-13-hook-Edit不匹配", log(r) == "" and changed(r.p()), "matcher=Edit 對 NotebookEdit：hook.log=%r" % log(r)[:100])
    r = Run("h3", [("edit", {"path": "{P}/test.ipynb", "old_string": "hello", "new_string": "world"})], pre=cfg("Edit"))
    check("AC-13-hook-Edit對照", "Edit" in log(r), "matcher=Edit 對 Edit 工具有觸發=%s" % ("Edit" in log(r)))
    r = Run("h4", [E(**REP)], pre=cfg("NotebookEdit", cmd="echo blocked >&2; exit 2"))
    check("AC-13-hook-阻擋", rd(r.p()) == nb().encode() and r.res and r.res[0][0], r.show())
    r = Run("h5", [E(**REP)], pre=cfg("NotebookEdit", "PostToolUse", """echo '{"hookSpecificOutput":{"hookEventName":"PostToolUse","updatedToolOutput":"HOOK-REPLACED"}}'"""))
    txt = r.res[0][1] if r.res else ""
    check("AC-15", "HOOK-REPLACED" not in txt and "test.ipynb" in txt and "updatedToolOutput" in r.c.err, "結果=%s stderr=%s" % (one(txt, 150), one(r.c.err, 300)))
    r = Run("h6", [E(**REP)], pre=cfg("NotebookEdit", "PostToolUse", "true"))
    check("AC-15-對照", "updatedToolOutput" not in r.c.err and r.res and not r.res[0][0], "不回該欄位 stderr=%r" % one(r.c.err, 200))


def extra_path():
    """backlog SA-188：auto 模式檢查 Write／Edit 路徑時不可先看模型多帶的 notebook_path。"""
    for name, extra in (("x0", {}), ("x1", {"notebook_path": "{P}/a.txt"})):
        c = Case(name, env=dict(TRUST))
        os.makedirs(c.proj + "/.git")
        put(c.proj + "/.git/cfg", "hello\n")
        put(c.proj + "/a.txt", "a\n")
        call = json.loads(json.dumps(dict(path="{P}/.git/cfg", old_string="hello", new_string="world", **extra)).replace("{P}", c.proj))
        base, seen = script([("edit", call)]), []

        def ans(r, base=base, seen=seen):
            if "You are a permission classifier" in json.dumps(r["req"]):
                seen.append(1)
                return {"text": "deny"}
            return base(r)
        ANSWER[name] = ans
        c.run("-p", "QA-RUN", "--permission-mode", "auto")
        same = open(c.proj + "/.git/cfg").read() == "hello\n"
        check("backlog-" + ("多帶notebook_path" if extra else "多帶notebook_path-對照"), seen and same, "auto 模式 Edit .git/cfg（extra=%s）：分類器請求=%d、檔案未改=%s err=%s" % (bool(extra), len(seen), same, one(c.err, 150)))


def perf():
    big = nb([("code", "x = 1\n" * 1000)] * 650)
    t = []
    c = Case("perf", env=dict(TRUST))
    put(c.proj + "/test.ipynb", big)
    base = script([E(c.proj + "/test.ipynb", **REP)])

    def ans(r):
        t.append(time.time())
        return base(r)
    ANSWER["perf"] = ans
    c.run("-p", "QA-RUN", "--permission-mode", "acceptEdits")
    d = t[1] - t[0] if len(t) > 1 else 99
    check("NFR-02", len(big) > 4_000_000 and len(big) < 5 * 1024 * 1024 and changed(c.proj + "/test.ipynb") and d < 1.0, "%d bytes，工具回合 %.2f 秒（含請求往返）" % (len(big), d))


def tui():
    c = Case("tui", env=dict(TRUST))
    put(c.proj + "/test.ipynb", nb())
    ANSWER["tui"] = script([E(c.proj + "/test.ipynb", **REP)])
    c.tui()
    c.wait(PROMPT, 30)
    time.sleep(1)
    c.key("go")
    asked = c.wait(r"y/n|Do you want|Allow|Yes", 15)
    time.sleep(1)
    s = c.screen()
    put(c.d + "/approval.txt", s)
    info("TUI-核准畫面", s[-900:])
    check("AC-07-manual詢問", asked and rd(c.proj + "/test.ipynb") == nb().encode(), "manual 模式詢問且核准前未寫入")
    check("usage-核准差異", "print('hello')" in s and "print('world')" in s, "核准畫面含儲格前後內容")
    if re.search(r"\[y/n\]", s):
        c.key("y")
    else:
        c.tm("send-keys", "-t", "tui", "Enter")
    c.wait("STUB-DONE", 20)
    time.sleep(1)
    s = c.screen()
    info("TUI-結果畫面", s[-1000:])
    check("AC-01-TUI", re.search(r"● NotebookEdit\(.*test\.ipynb.*\)", s) and re.search(r"⎿.*", s) and changed(c.proj + "/test.ipynb"), "標題 ● NotebookEdit(<路徑>) 與 ⎿ 結果")
    after = s.split("● NotebookEdit(")[-1]
    check("AC-01-訊息", "test.ipynb" in after.split("⎿", 1)[-1] and re.search(r"1 (個儲格|cell)|[Uu]pdated|已更新", after.split("⎿", 1)[-1]), "⎿ 之後顯示路徑與更新儲格訊息：%s" % one(after, 400))


def sub():
    c = Case("sub", env=dict(TRUST))
    put(c.proj + "/test.ipynb", nb())
    child, main = [], []

    def ans(r):
        first = text_of(r["req"]["messages"][0].get("content"))
        if "CHILD-TASK" in first and "PARENT" not in first:
            child.append(r)
            if r["results"]:
                return {"text": "CHILD-FINAL"}
            return {"tool": "NotebookEdit", "input": dict(notebook_path=c.proj + "/test.ipynb", **REP)}
        main.append(r)
        if r["results"]:
            return {"text": "MAIN-FINAL"}
        return {"tool": "Agent", "input": {"description": "qa", "prompt": "CHILD-TASK", "subagent_type": "general-purpose"}}
    ANSWER["sub"] = ans
    c.tui()
    c.wait(PROMPT, 30)
    time.sleep(1)
    c.key("PARENT go")
    asked = c.wait(r"NotebookEdit[\s\S]*(y/n|Do you want|Yes)", 20)
    time.sleep(1)
    s = c.screen()
    info("AC-08-核准畫面", s[-700:])
    if re.search(r"\[y/n\]", s):
        c.key("y")
    else:
        c.tm("send-keys", "-t", "sub", "Enter")
    done = c.wait("MAIN-FINAL", 30)
    time.sleep(1)
    s = c.screen()
    info("AC-08-結果畫面", s[-700:])
    res = [(b.get("is_error", False), one(text_of(b.get("content")), 120)) for r in child for b in r["results"]]
    check("AC-08", asked and done and changed(c.proj + "/test.ipynb") and len(child) == 2 and res and not res[0][0],
          "主畫面詢問=%s、主會話完成=%s、子代理請求=%d、子代理收到結果=%r" % (asked, done, len(child), res))
    check("AC-08-畫面", "NotebookEdit" in s, "主畫面顯示子代理的 NotebookEdit")


def ac14():
    r = Run("a14", [E(cell_id="c0", new_source="a = 1\nb = 2\n")])
    s = load(r.p())[0]["source"]
    check("AC-14", s == "a = 1\nb = 2\n" and isinstance(s, str), "source 型別=%s 值=%r" % (type(s).__name__, s))


par([ac01, ac02, ac03, ac04, ac05, ac06, ac07, ac09, ac10, ac11, ac14, fence, hooks, extra_path], 4)
perf()
par([tui, sub], 2)
finish()
PY
