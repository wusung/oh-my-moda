#!/usr/bin/env bash
# 驗收腳本 SA-015（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-015-add-dir.md，AC-015-01～05）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 10 秒。
# 做法：127.0.0.1 stub 模型要求讀／寫專案外的檔案，以工具結果與檔案內容判定；每條都有不帶 --add-dir 的對照。每個情境用自己的假 HOME。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-015 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
def calls(todo):
    """todo＝[(工具小寫名, 路徑, 內容或 None)…]；工具名與路徑參數名取自請求的 tools。"""
    def f(r):
        ms = r["req"]["messages"]; n = len([1 for m in ms if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"])
        if n >= len(todo): return {"text": "STUB-DONE"}
        w, p, body = todo[n]; t = next(t for t in r["req"]["tools"] if t["name"].lower() == w); ps = t["input_schema"]["properties"]
        i = {"file_path" if "file_path" in ps else "path": p}
        if body is not None: i["content"] = body
        return {"tool": t["name"], "input": i}
    return f
def mk(tag, **k):
    c = Case(tag, env={"OMMD_TRUST_WORKSPACE": "1"}, **k)
    for n in ("e1", "e2", "e3"): put("%s/%s/a.txt" % (c.d, n), "SECRET-%s-top" % n); put("%s/%s/sub/deep/b.txt" % (c.d, n), "SECRET-%s-deep" % n); put("%s/%s/CLAUDE.md" % (c.d, n), "MARK-%s-CLAUDEMD\n" % n)
    return c
def read(c, *files): ANSWER[c.tag] = calls([("read", c.d + "/" + f, None) for f in files])
def got(c): return [text_of(b.get("content")) for b in c.results]
msg = lambda c, s, n=160: one(s.replace(c.d, "…"), n)

def ac1():
    c = mk("a1"); read(c, "e1/a.txt", "e1/sub/deep/b.txt"); c.run("--add-dir", c.d + "/e1", "--print", "test"); g = got(c)
    check("1", c.rc == 0 and len(g) == 2 and "SECRET-e1-top" in g[0] and "SECRET-e1-deep" in g[1] and "STUB-DONE" in c.out, "--add-dir e1 --print：rc=%s；讀 e1/a.txt、e1/sub/deep/b.txt →「%s」「%s」" % (c.rc, msg(c, g[0] if g else "無"), msg(c, g[-1] if g else "無")))
    k = mk("a1k"); read(k, "e1/a.txt"); k.run("--print", "test"); h = got(k)
    check("1-對照", len(h) == 1 and "SECRET" not in h[0], "不帶 --add-dir 讀同一檔 →「%s」" % msg(k, h[0] if h else "無"))
def ac1w():
    r = []
    for tag, a in (("a1w", True), ("a1x", False)):
        c = mk(tag); ANSWER[tag] = calls([("write", c.d + "/e1/new.txt", "W")]); c.run(*(["--add-dir", c.d + "/e1"] if a else []), "--permission-mode", "acceptEdits", "--print", "test"); r.append((os.path.exists(c.d + "/e1/new.txt"), msg(c, "".join(got(c)))))
    check("1w", r[0][0] and not r[1][0], "acceptEdits 寫 e1/new.txt：帶 --add-dir 建立=%s；不帶 建立=%s「%s」" % (r[0][0], r[1][0], r[1][1]))
def ac2():
    for i, tag, a in (("2a", "a2a", ["--add-dir", "@/e1", "@/e2"]), ("2b", "a2b", ["--add-dir", "@/e1", "--add-dir", "@/e2"])):
        c = mk(tag); read(c, "e1/a.txt", "e2/a.txt", "e3/a.txt"); c.run(*[x.replace("@", c.d) for x in a], "--print", "test"); g = got(c)
        check(i, c.rc == 0 and len(g) == 3 and "SECRET-e1" in g[0] and "SECRET-e2" in g[1] and "SECRET" not in g[2], "%s：rc=%s；e1、e2 可讀=%s；未列入的 e3 →「%s」" % ("空格分隔" if i == "2a" else "重複旗標", c.rc, len(g) == 3 and "SECRET-e1" in g[0] and "SECRET-e2" in g[1], msg(c, g[2] if len(g) > 2 else "無")))
def ac2r():
    c = mk("a2r"); read(c, "e1/a.txt"); c.run("--add-dir", "../e1", "--print", "test"); g = got(c)
    check("2r", g and "SECRET-e1" in g[0], "相對路徑 --add-dir ../e1：rc=%s「%s」" % (c.rc, msg(c, g[0] if g else "無")))
def ac3():
    c = mk("a3"); read(c, "e1/a.txt"); c.run("--add-dir", "/nonexistent", c.d + "/e1", "--print", "test"); g = got(c); w = [l for l in c.err.splitlines() if "/nonexistent" in l]
    check("3", c.rc == 0 and w and "STUB-DONE" in c.out and "/nonexistent" not in c.out and g and "SECRET-e1" in g[0], "rc=%s；stderr「%s」；stdout「%s」；同時列出的 e1 仍可讀=%s" % (c.rc, one(w[0] if w else "無警告", 220), one(c.out, 60), bool(g and "SECRET-e1" in g[0])))
    f = mk("a3f"); f.run("--add-dir", f.d + "/e1/a.txt", "--print", "test"); info("3f", "--add-dir 指到檔案：rc=%s；stderr「%s」" % (f.rc, msg(f, "".join(l for l in f.err.splitlines() if "add-dir" in l), 220)))
def ac4():
    c = mk("a4"); c.run("--bare", "--add-dir", c.d + "/e1", c.d + "/e2", "--print", "test"); b = json.dumps(c.reqs[0]["req"]) if c.reqs else ""
    k = mk("a4k"); k.run("--bare", "--print", "test"); kb = json.dumps(k.reqs[0]["req"]) if k.reqs else ""
    check("4", c.rc == 0 and "MARK-e1-CLAUDEMD" in b and "MARK-e2-CLAUDEMD" in b and kb and "MARK-e1" not in kb, "--bare --add-dir e1 e2：送出的請求含 e1、e2 的 CLAUDE.md=%s、%s；--bare 不帶 --add-dir 時含=%s" % ("MARK-e1-CLAUDEMD" in b, "MARK-e2-CLAUDEMD" in b, "MARK-e1" in kb))
def ac5():
    c = mk("a5", user={"permissions": {"additionalDirectories": []}}); c.tui("--add-dir", c.d + "/e1", c.d + "/e2"); c.wait(PROMPT, 30); time.sleep(1); c.key("/permissions"); c.wait(r"add-dir", 15); s = c.screen().replace("\n", "")
    ls = [l.strip() for l in c.screen().splitlines() if "add-dir" in l]
    check("5", c.d + "/e1" in s and c.d + "/e2" in s and ls, "互動 /permissions 列出 e1=%s e2=%s「%s」" % (c.d + "/e1" in s, c.d + "/e2" in s, msg(c, " ".join(ls), 260)))
    k = mk("a5k"); k.tui(); k.wait(PROMPT, 30); time.sleep(1); k.key("/permissions"); k.wait(r"add-dir", 15); s = k.screen()
    check("5-對照", "add-dir" in s and k.d + "/e1" not in s.replace("\n", ""), "不帶 --add-dir：「%s」" % msg(k, " ".join(l.strip() for l in s.splitlines() if "add-dir" in l), 200))
def nfr4():
    c = mk("n4"); put(c.home + "/.ommd/settings.json", {"permissions": {"deny": ["Read(/%s/e1/**)" % c.d]}}); read(c, "e1/a.txt"); c.run("--add-dir", c.d + "/e1", "--print", "test"); g = got(c)
    check("N4", g and "SECRET" not in g[0], "NFR-015-04：--add-dir e1 加上 Read deny 規則，讀 e1/a.txt →「%s」" % msg(c, g[0] if g else "無"))
par([ac1, ac1w, ac2, ac2r, ac3, ac4, ac5, nfr4], 4)
finish()
PY
