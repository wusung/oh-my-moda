#!/usr/bin/env bash
# 驗收腳本 D-268（backlog 列 Notes 範圍 (1)～(4) 與驗收段：--settings 等路徑旗標在 --worktree 下失效、檔案不存在／行內 JSON 錯誤無提示、行內 JSON 寫入固定 /tmp 路徑）。
# 用法：bash <本檔> <沙盒路徑> <執行檔，例 ommd>
# 127.0.0.1 stub 模型（qa_lib.py），不呼叫真模型；判定看標記檔、tool_result、請求內容、結束碼、git worktree 清單。
# 3.c.link 只在 /tmp 沒有該固定路徑時執行（否則 SKIP），不覆寫既有檔案。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
exec python3 -I - "$SB" "$(command -v "$BIN")" "$HERE" D-268 <<'PY'
import sys; sys.path.insert(0, sys.argv[3]); from qa_lib import *
import glob

DENY = json.dumps({"permissions": {"deny": ["Bash"]}})
FIXED = "/tmp/ommd-settings-override.json"
TOUCH = lambda: script([("bash", {"command": "touch MARK.txt"})])

def git(c, *a):
    return subprocess.run(["git", *a], cwd=c.proj, env=c.env, check=True, capture_output=True, text=True).stdout

def mk(tag, answer=None, model="moda", env=None):
    e = {"OMMD_TRUST_WORKSPACE": "1", "GIT_AUTHOR_NAME": "qa", "GIT_AUTHOR_EMAIL": "qa@example.invalid", "GIT_COMMITTER_NAME": "qa", "GIT_COMMITTER_EMAIL": "qa@example.invalid", "GIT_CONFIG_NOSYSTEM": "1"}
    e.update(env or {})
    c = Case(tag, answer or TOUCH(), env=e, model=model)
    git(c, "init", "-q", "-b", "main"); git(c, "commit", "-q", "--allow-empty", "-m", "init")
    put(c.proj + "/deny.json", DENY)
    return c

mark = lambda c, wt=None: os.path.exists(c.proj + "/MARK.txt") or bool(wt and os.path.exists("%s/.ommd-worktrees/%s/MARK.txt" % (c.proj, wt)))
wtrees = lambda c: git(c, "worktree", "list")
res = lambda c: text_of(c.results) if c.results else ""
P = ("-p", "go")
ALLOW = ("--allowed-tools", "Bash")

def fg(tag, *flags, env=None):
    c = mk(tag, env=env).run("--worktree", tag, *ALLOW, *flags, *P)
    return c

def part1():
    c = fg("c0")
    check("0.ctl", mark(c, "c0"), "對照（allow Bash、無 deny）：worktree 內命令執行=%s rc=%s" % (mark(c, "c0"), c.rc))
    for i, tag, label, args, env in (("1.a.fg", "a1", "--worktree＋相對路徑 --settings", ("--settings", "deny.json"), None),
                                     ("1.a.env", "e1", "--worktree＋相對路徑 OMMD_SETTINGS_FILE", (), {"OMMD_SETTINGS_FILE": "deny.json"})):
        c = fg(tag, *args, env=env)
        check(i, not mark(c, tag) and len(c.results) == 1, "%s：deny 生效（執行=%s）工具結果=%s" % (label, mark(c, tag), one(res(c), 120)))
    c = mk("a2"); c.run("--worktree", "a2", *ALLOW, "--settings", c.proj + "/deny.json", *P)
    check("1.a.abs", not mark(c, "a2") and len(c.results) == 1, "--worktree＋絕對路徑：執行=%s" % mark(c, "a2"))
    c = mk("a3").run(*ALLOW, "--settings", "deny.json", *P)
    check("1.a.nowt", not mark(c) and len(c.results) == 1, "無 --worktree＋相對路徑：執行=%s" % mark(c))
    for i, tag, absolute in (("1.a.config", "cf1", False), ("1.a.config.abs", "cf2", True)):
        c = mk(tag, model=None); put(c.proj + "/cfgm.json", {"model": "qa-zz-probe"})
        c.run("--worktree", tag, "--config", (c.proj + "/cfgm.json") if absolute else "cfgm.json", *P)
        check(i, "qa-zz-probe" in c.out + c.err, "--worktree＋%s路徑 --config：輸出含設定檔的模型名=%s rc=%s「%s」" % ("絕對" if absolute else "相對", "qa-zz-probe" in c.out + c.err, c.rc, one(c.err, 120)))
    mcp = ("import json,sys\n"
           "for line in sys.stdin:\n"
           "    r=json.loads(line); i=r.get('id'); m=r.get('method')\n"
           "    if i is None: continue\n"
           "    res={'protocolVersion':r.get('params',{}).get('protocolVersion','2024-11-05'),'capabilities':{'tools':{}},'serverInfo':{'name':'q','version':'1'}} if m=='initialize' else {'tools':[{'name':'qaping','description':'p','inputSchema':{'type':'object','properties':{}}}]} if m=='tools/list' else {}\n"
           "    print(json.dumps({'jsonrpc':'2.0','id':i,'result':res}),flush=True)\n")
    for tag, flag in (("m1", True), ("m0", False)):
        c = mk(tag, script([])); put(c.proj + "/srv.py", mcp)
        put(c.proj + "/mcp.json", {"mcpServers": {"qasrv": {"command": "python3", "args": ["-I", c.proj + "/srv.py"]}}})
        c.run("--worktree", tag, *(("--mcp-config", "mcp.json") if flag else ()), *P)
        has = any("qaping" in json.dumps(r["req"]) for r in c.reqs)
        check("1.a.mcp" + ("" if flag else ".ctl"), has == flag and bool(c.reqs), "%s --mcp-config：請求含 MCP 工具=%s rc=%s" % ("相對路徑" if flag else "對照（未加）", has, c.rc))
    for tag, flag in (("p1", True), ("p0", False)):
        c = mk(tag, script([])); put(c.proj + "/pd/skills/pdskill/SKILL.md", "---\nname: pdskill\ndescription: \"qa\"\n---\nQA\n")
        put(c.proj + "/pd/plugin.json", {"name": "pd", "version": "0.1.0", "description": "qa", "skills": ["./"]})
        c.run("--worktree", tag, *(("--plugin-dir", "pd") if flag else ()), *P)
        has = any("pdskill" in json.dumps(r["req"]) for r in c.reqs)
        check("1.a.plugin" + ("" if flag else ".ctl"), has == flag and bool(c.reqs), "%s --plugin-dir：請求含 pdskill=%s rc=%s" % ("相對路徑" if flag else "對照（未加）", has, c.rc))
    for tag, flag in (("ad1", True), ("ad0", False)):
        c = mk(tag); put(c.proj + "/extra/note.txt", "QA-ADDDIR-7741")
        ANSWER[tag] = script([("read", {"path": c.proj + "/extra/note.txt"})])
        c.run("--worktree", tag, *(("--add-dir", "extra") if flag else ()), *P)
        has = "QA-ADDDIR-7741" in res(c)
        check("1.a.adddir" + ("" if flag else ".ctl"), has == flag and len(c.results) == 1, "%s --add-dir：讀到內容=%s 結果=%s" % ("相對路徑" if flag else "對照（未加）", has, one(res(c), 150)))

def cli(c, *a, t=60):
    out = c.d + "/cli.out"
    with open(out, "wb") as f:   # --bg 的輸出接管線會等到背景工作結束，寫到檔案
        rc = subprocess.run(["timeout", str(t), BIN, *a], cwd=c.proj, env=c.env, stdin=subprocess.DEVNULL, stdout=f, stderr=subprocess.STDOUT).returncode
    return rc, open(out, encoding="utf-8", errors="replace").read()

def wait_results(c, n, t=30):
    end = time.time() + t
    while time.time() < end and len(c.results) < n: time.sleep(0.3)
    return len(c.results) >= n

def bg():
    answer = lambda r: {"text": "STUB-DONE"} if r["results"] else {"tool": "bash", "input": {"command": "touch MARK.txt"}}
    for tag, settings, want in (("bg1", ("--settings", "deny.json"), False), ("bg0", (), True)):
        c = mk(tag, answer)
        rc, out = cli(c, "--bg", "--trust-workspace", "--worktree", tag, *ALLOW, *settings, "go")
        m = re.search(r"backgrounded · ([0-9a-f]{8})", out)
        got = wait_results(c, 1)
        label = "相對路徑 --settings" if settings else "對照（無 deny）"
        check("1.a.bg" + ("" if settings else ".ctl"), rc == 0 and bool(m) and got and mark(c, tag) == want, "背景 --worktree＋%s：啟動 rc=%s id=%s 執行=%s 結果=%s" % (label, rc, m and m[1], mark(c, tag), one(res(c), 110)))
        if not m: continue
        before = len(c.results)
        rrc, rout = cli(c, "respawn", m[1])
        time.sleep(5)
        if len(c.results) <= before:        # respawn 後沒有自動送出新請求：attach 進去下一個指令
            c.tui("attach", m[1]); c.wait(PROMPT, 30); c.key("again"); wait_results(c, before + 1, 40); time.sleep(1); c.screen(); c.tm("kill-session", "-t", c.tag)
        new = len(c.results) > before
        last = text_of(c.reqs[-1]["results"]) if c.reqs and c.reqs[-1]["results"] else res(c)[-200:]
        check("1.a.respawn" + ("" if settings else ".ctl"), rrc == 0 and new and mark(c, tag) == want, "respawn（%s）rc=%s 之後有新的工具呼叫=%s 執行=%s 結果=%s" % (label, rrc, new, mark(c, tag), one(last, 110)))
        cli(c, "stop", m[1]); cli(c, "rm", m[1])

def part2():
    for i, tag, val, rx in (("2.b.fg.missing", "b1", "nope.json", r"(?i)not found|不存在"), ("2.b.fg.json", "b2", '{"a":', r"(?i)json")):
        c = mk(tag).run("--worktree", tag, "--settings", val, *P)
        check(i, c.rc == 1 and re.search(rx, c.err) is not None and "[%s]" % tag not in wtrees(c) and not c.reqs, "前景 %r：rc=%s 請求=%d 建立 worktree=%s「%s」" % (val, c.rc, len(c.reqs), "[%s]" % tag in wtrees(c), one(c.err, 150)))
    for i, tag, val in (("2.b.bg.missing", "b3", "nope.json"), ("2.b.bg.json", "b4", '{"a":')):
        c = mk(tag)
        rc, out = cli(c, "--bg", "--trust-workspace", "--worktree", tag, "--settings", val, "go")
        _, agents = cli(c, "agents", "--json")
        time.sleep(1)
        check(i, rc == 1 and "[%s]" % tag not in wtrees(c) and "backgrounded" not in out and not c.reqs, "背景 %r：rc=%s 請求=%d 建立 worktree=%s agents=%s「%s」" % (val, rc, len(c.reqs), "[%s]" % tag in wtrees(c), one(agents, 60), one(out, 150)))
    c = mk("f1"); put(c.proj + "/corrupt.json", '{"permissions":')
    c.run("--worktree", "f1", *ALLOW, "--settings", "corrupt.json", *P)
    check("2.b.failclosed", "fail-closed" in c.err and not mark(c, "f1"), "損壞檔：fail-closed 警告=%s 執行=%s rc=%s" % ("fail-closed" in c.err, mark(c, "f1"), c.rc))

def holding(needle, roots):
    out = []
    for root in roots:
        for base, _, files in os.walk(root):
            for f in files:
                p = os.path.join(base, f)
                try:
                    st = os.lstat(p)
                    if st.st_size < 1 << 20 and needle.encode() in open(p, "rb").read(): out.append((p, oct(st.st_mode & 0o777)))
                except OSError: pass
    return out

def part3():
    needle = "QAINLINE" + os.urandom(4).hex()
    inline = json.dumps({"permissions": {"deny": ["Bash", "Bash(%s)" % needle]}})
    existed = os.path.lexists(FIXED)
    snap = lambda: (os.stat(FIXED).st_mtime_ns, os.stat(FIXED).st_size) if os.path.exists(FIXED) else None
    before, during = snap(), []
    c = mk("i1")
    base = script([("bash", {"command": "touch MARK.txt"})])
    def watch(r):
        if not r["results"]: during.extend(holding(needle, ["/tmp", c.home, OMMD_TMP, c.proj]))
        return base(r)
    ANSWER["i1"] = watch
    c.run("--worktree", "i1", *ALLOW, "--settings", inline, *P)
    check("3.c.inline", not mark(c, "i1") and len(c.results) == 1 and snap() == before, "行內 JSON：deny 生效=%s 固定路徑未被寫入=%s（原本存在=%s）" % (not mark(c, "i1"), snap() == before, existed))
    bad = [x for x in during if x[1] != "0o600"]
    check("3.c.perm", not bad, "執行中含行內內容的檔案=%s（非 600 者=%d）" % (during[:4], len(bad)))
    after = holding(needle, ["/tmp", c.home, OMMD_TMP, c.proj])
    sess = [x for x in after if "/sessions/" in x[0]]
    check("3.c.cleanup", not [x for x in after if x not in sess], "結束後含行內內容的檔案=%s（會話紀錄內=%d）" % ([x for x in after if x not in sess][:4], len(sess)))
    if existed:
        print("SKIP 3.c.link 固定路徑已存在，不覆寫"); return
    victim = ROOT + "/victim.txt"; put(victim, "VICTIM"); os.symlink(victim, FIXED)
    try:
        c = mk("i2"); c.run("--worktree", "i2", *ALLOW, "--settings", inline, *P)
        check("3.c.link", open(victim).read() == "VICTIM" and not mark(c, "i2") and os.path.islink(FIXED), "固定路徑為符號連結：目標檔未改=%s deny 生效=%s 連結仍在=%s" % (open(victim).read() == "VICTIM", not mark(c, "i2"), os.path.islink(FIXED)))
    finally:
        os.unlink(FIXED)

def part4():
    for i, flag, val in (("4.d.mcp", "--mcp-config", "nope-mcp.json"), ("4.d.plugin", "--plugin-dir", "nope-pd")):
        c = mk("d" + i[-3:])
        rc, out = cli(c, "--bg", "--trust-workspace", flag, val, "go")
        check(i, rc == 1 and val in out and "backgrounded" not in out and not c.reqs, "背景 %s 不存在：rc=%s 請求=%d「%s」" % (flag, rc, len(c.reqs), one(out, 180)))

def part5():
    a, b = mk("pA"), mk("pB")
    par([lambda: a.run("--worktree", "pA", *ALLOW, "--settings", DENY, *P), lambda: b.run("--worktree", "pB", *ALLOW, "--settings", '{"permissions":{"allow":["Bash"]}}', *P)])
    check("5.par", not mark(a, "pA") and len(a.results) == 1 and mark(b, "pB"), "同時兩會話：A（deny）執行=%s、B（allow）執行=%s" % (mark(a, "pA"), mark(b, "pB")))

for f in (part1, bg, part2, part3, part4, part5):
    try: f()
    except Exception as e: check(f.__name__, False, "執行例外：%r" % e)
finish()
PY
