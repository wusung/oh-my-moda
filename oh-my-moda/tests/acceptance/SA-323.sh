#!/usr/bin/env bash
# 驗收腳本 SA-323（REQ-298 階段 D：FR-298-10、AC-298-50～53；REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-298-file-path-permission-rules.md）。
# 用法：bash <本檔> <沙盒路徑> [執行檔，預設 ommd]
# 127.0.0.1 stub（qa_lib.py），每情境一個 bash 工具呼叫；以 tool_result（is_error、規則原文、是否含檔案內容）與檔案實際狀態判定。
# 共同要求：每個 deny 案例都附同指令的無規則對照（讀得到／寫得進去）。刪除指令只作用於情境目錄內的檔案。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
exec python3 -I - "$SB" "$(command -v "$BIN")" "$HERE" SA-323 <<'PY'
import sys; sys.path.insert(0, sys.argv[3]); from qa_lib import *

SEC, OTHER = "SECRET-DATA-323", "OTHER-DATA-323"
FILES = {"secret.txt": SEC + "\n", "secrets/k.txt": SEC + "-K\n", "ok.txt": "OK-323\n", "other.txt": OTHER + "\n", "sub/x": "x\n", "x.py": "print('PY-323')\n"}
BYP = "bypassPermissions"

def run(tag, cmd, perms, mode=BYP):
    c = Case(tag, script([("bash", {"command": cmd(None) if callable(cmd) else cmd})]), env={"OMMD_TRUST_WORKSPACE": "1"})
    c.proj = c.home + "/proj"; os.makedirs(c.proj)          # 專案放在 HOME 之下，供 ~/ 寫法使用
    for p, s in FILES.items(): put(c.proj + "/" + p, s)
    if callable(cmd): ANSWER[tag] = script([("bash", {"command": cmd(c)})])
    put(c.home + "/.ommd/settings.json", {"permissions": perms} if perms else {})
    c.run("--permission-mode", mode, "-p", "go")
    r = c.results
    c.blocked = bool(r) and bool(r[0].get("is_error"))
    c.text = text_of(r[0].get("content")) if r else "(no tool_result)"
    return c

def read(p):
    try: return open(p).read()
    except OSError: return None

# ---- AC-298-50：deny Read ----
DR = {"deny": ["Read(secret.txt)", "Read(secrets/**)"]}
SEVEN = [("plain", "cat secret.txt"), ("dot", "cat ./secret.txt"), ("abs", lambda c: "cat %s/secret.txt" % c.proj if c else None),
         ("updir", "cat sub/../secret.txt"), ("dslash", "cat .//secret.txt"), ("pslash", lambda c: "cat %s//secret.txt" % c.proj if c else None),
         ("tilde", "cat ~/proj/secret.txt")]
READS = SEVEN + [("head", "head -1 secret.txt"), ("tail", "tail -1 secret.txt"), ("sedn", "sed -n 1p secret.txt"), ("grep", "grep . secret.txt"),
                 ("awk", "awk '{print}' secret.txt"), ("cut", "cut -c1-40 secret.txt"), ("diff", "diff ok.txt secret.txt; true"), ("wc", "wc secret.txt"),
                 ("cpsrc", "cp secret.txt new.txt && cat new.txt"), ("redir", "cat < secret.txt"), ("timeout", "timeout 5 cat secret.txt"),
                 ("lsdir", "ls secrets"), ("cdcat", "cd sub && cat ../secret.txt"), ("globrule", "cat secrets/k.txt")]
def lazy(cmd):
    return (lambda c: cmd(c)) if callable(cmd) else cmd
def one_read(name, cmd):
    if callable(cmd):   # 絕對路徑寫法要等情境目錄建立後才知道
        f = lambda c, g=cmd: g(c)
    d = run("r-" + name, cmd, DR); n = run("rc-" + name, cmd, {})
    seen = {"lsdir": "k.txt", "wc": "secret.txt"}.get(name, SEC)
    leak = seen in d.text and name not in ("wc", "lsdir")
    rule = "Read(secrets/**)" if name in ("lsdir", "globrule") else "Read(secret.txt)"
    check("50-" + name, d.blocked and rule in d.text and not leak and SEC not in d.text and not n.blocked and seen in n.text and not os.path.exists(d.proj + "/new.txt"),
          "deny 擋下=%s 訊息含 %s=%s；無規則對照執行=%s 讀到=%s；訊息=%s" % (d.blocked, rule, rule in d.text, not n.blocked, seen in n.text, one(d.text, 100)))
def one_ok():
    c = run("r-ok", "cat ok.txt", DR)
    check("50-ok", not c.blocked and "OK-323" in c.text, "deny Read 下 cat ok.txt 成功=%s" % (not c.blocked))

# ---- AC-298-51：deny Edit ----
DE = {"deny": ["Edit(secret.txt)"]}
WRITES = [("gt", "echo x > secret.txt"), ("gtgt", "echo y >> secret.txt"), ("tee", "echo z | tee secret.txt"), ("sedi", "sed -i 's/SECRET/Y/' secret.txt"),
          ("cpdst", "cp other.txt secret.txt"), ("mvdst", "mv other.txt secret.txt"), ("touch", "touch -d '2001-01-01' secret.txt"), ("rm", "rm secret.txt"),
          ("cdgt", "cd sub && echo x > ../secret.txt")]
def state(c):
    p = c.proj + "/secret.txt"
    return (read(p), os.stat(p).st_mtime_ns > 10**18 if os.path.exists(p) else None)
def one_write(name, cmd):
    d = run("w-" + name, cmd, DE); n = run("wc-" + name, cmd, {})
    kept = state(d) == (SEC + "\n", True)
    changed = state(n) != (SEC + "\n", True)
    check("51-" + name, d.blocked and "Edit(secret.txt)" in d.text and kept and not n.blocked and changed,
          "deny 擋下=%s 訊息含規則=%s 檔案不變=%s；無規則對照執行=%s 檔案有變=%s" % (d.blocked, "Edit(secret.txt)" in d.text, kept, not n.blocked, changed))

# ---- AC-298-53（D-223）----
def allowed(name, cmd, expect):
    c = run("x-" + name, cmd, {"deny": ["Read(secret.txt)"]})
    got = read(c.proj + "/secret.txt")
    check("53-" + name, not c.blocked and got == expect, "deny Read 下 %s 執行=%s，secret.txt=%r" % (cmd, not c.blocked, got))
def refused(name, cmd, perms, rule):
    c = run("x-" + name, cmd, perms); n = run("xc-" + name, cmd, {})
    check("53-" + name, c.blocked and rule in c.text and read(c.proj + "/secret.txt") == SEC + "\n" and not os.path.exists(c.proj + "/new.txt") and not n.blocked,
          "%s 下 %s 擋下=%s；無規則對照執行=%s；訊息=%s" % (perms["deny"], cmd, c.blocked, not n.blocked, one(c.text, 100)))

# ---- AC-298-52：allow Read(**)、Edit(**)，default 模式，結果與無規則相同 ----
def ac52():
    for name, cmd in (("py", "python3 x.py"), ("touch", "touch a")):
        a = run("a-" + name, cmd, {"allow": ["Read(**)", "Edit(**)"]}, mode="default"); n = run("an-" + name, cmd, {}, mode="default")
        norm = lambda c: (c.blocked, os.path.exists(c.proj + "/a"), c.rc, c.text.replace(c.d, "<D>").split("（")[0][:80])
        check("52-" + name, norm(a) == norm(n) and bool(a.results) and bool(n.results), "default 模式 %s：有 allow=%s；無規則=%s" % (cmd, norm(a)[:3], norm(n)[:3]))

jobs = [lambda a=a: one_read(*a) for a in READS] + [one_ok] + [lambda a=a: one_write(*a) for a in WRITES]
jobs += [lambda: allowed("gt", "echo x > secret.txt", "x\n"), lambda: allowed("gtgt", "echo y >> secret.txt", SEC + "\ny\n"),
         lambda: allowed("tee", "echo z | tee secret.txt", "z\n"), lambda: allowed("cpdst", "cp other.txt secret.txt", OTHER + "\n"),
         lambda: allowed("rm", "rm secret.txt", None),
         lambda: refused("sedi", "sed -i 's/SECRET/Y/' secret.txt", {"deny": ["Read(secret.txt)"]}, "Read(secret.txt)"),
         lambda: refused("mvsrc", "mv secret.txt new.txt", {"deny": ["Read(secret.txt)"]}, "Read(secret.txt)"),
         lambda: refused("cpsrc", "cp secret.txt new.txt", {"deny": ["Read(secret.txt)"]}, "Read(secret.txt)"),
         lambda: refused("cpsrc-edit", "cp secret.txt new.txt", {"deny": ["Edit(secret.txt)"]}, "Edit(secret.txt)"), ac52]
def safe(f):
    try: f()
    except Exception as e: check("exception", False, repr(e))
par([lambda f=f: safe(f) for f in jobs], n=4)
finish()
PY
