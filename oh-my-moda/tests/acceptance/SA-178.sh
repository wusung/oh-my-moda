#!/usr/bin/env bash
# 驗收腳本 SA-178（REQ：docs/requirements/sa/REQ-178-auto-memory.md）。只驗第 1 段（PR #1102）。
# 第 2 段（autoMemoryDirectory、modified、超限寫入報錯、ommd memory path、原子寫入、寫記憶的系統提示、--bare 停止擷取）不在本腳本。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 1～2 分鐘。需要 tmux、git。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-178 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

HEAD = "Auto-memory is shown below."
NOTE = "Each line's leading \"> \" was added here: leave it out of edits to the file."
TRUST = {"OMMD_TRUST_WORKSPACE": "1"}


def git(cwd, *a):
    subprocess.run(["git", "-c", "user.email=qa@example.com", "-c", "user.name=qa", *a], cwd=cwd, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def key(p):
    return re.sub(r"[^A-Za-z0-9]", "-", os.path.realpath(p))


def case(tag, mem=None, repo=True, env=None, answer=None, **layers):
    c = Case(tag, answer=answer, env=dict(TRUST, **(env or {})), **layers)
    if repo:
        git(c.proj, "init", "-q")
        git(c.proj, "commit", "-q", "--allow-empty", "-m", "i")
    c.mdir = "%s/.claude/projects/%s/memory" % (c.home, key(c.proj))
    if mem is not None:
        write_mem(c.mdir, mem)
    return c


def write_mem(d, body):
    os.makedirs(d, exist_ok=True)
    with open(d + "/MEMORY.md", "wb") as f:
        f.write(body if isinstance(body, bytes) else body.encode())


def omm(c, *a, cwd=None, env=None, t=60, data=None):
    p = subprocess.run(["timeout", str(t), BIN, *a], cwd=cwd or c.proj, env=dict(c.env, **(env or {})), stdin=subprocess.DEVNULL if data is None else None,
                       input=data, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    return p.returncode, p.stdout.decode("utf-8", "replace"), p.stderr.decode("utf-8", "replace")


def blob(r):
    s = r["req"].get("system")
    return text_of(s) + "\n\x00MESSAGES\x00\n" + "\n".join(text_of(m.get("content")) for m in r["req"]["messages"])


def block(r):
    """請求中的記憶區塊（到下一個區塊為止）；沒有回空字串。"""
    b = blob(r)
    i = b.find(HEAD)
    if i < 0:
        return ""
    rest = b[i:].split("\x00")[0]
    lines = rest.split("\n")
    out, seen = [], False
    for ln in lines:
        if ln.startswith("> ") or ln == ">":
            seen = True
        elif seen:
            break
        out.append(ln)
    return "\n".join(out)


def p(c, *a, cwd=None, env=None, prompt="go"):
    """跑一次 -p，回傳（第一個請求, rc, stderr）。"""
    n = len(c.reqs)
    rc, out, err = omm(c, *a, "-p", prompt, cwd=cwd, env=env)
    return (c.reqs[n] if len(c.reqs) > n else {"req": {"messages": []}, "tools": []}), rc, err


def memfiles(d):
    return sorted(os.listdir(d)) if os.path.isdir(d) else []


def all_memfiles(c):
    base = c.home + "/.claude/projects"
    return sorted(os.path.relpath(os.path.join(r, f), base) for r, _, fs in os.walk(base) for f in fs if "/memory" in r)


# ---------- AC-178-01：帶入與排版 ----------
def inject():
    c = case("i01", mem="- [甲](a.md) — 說明甲\n- [乙](b.md) — 說明乙\n")
    put(c.proj + "/AGENTS.md", "QA-PROJECT-MD\n")    # ommd 的專案指示檔是 AGENTS.md（usage.md）
    put(c.mdir + "/a.md", "QA-TOPIC-BODY\n")
    r, rc, err = p(c)
    want = "%s\n\nContents of %s/MEMORY.md (user's auto-memory, persists across conversations):\n\n%s\n\n> - [甲](a.md) — 說明甲\n> - [乙](b.md) — 說明乙" % (HEAD, os.path.realpath(c.mdir), NOTE)
    b = blob(r)
    check("AC-178-01-帶入", rc == 0 and want in b, "rc=%s；區塊逐字符合 CC 排版=%s；實際=%s" % (rc, want in b, block(r)[:400]))
    check("FR-178-05-順序", 0 <= b.find("QA-PROJECT-MD") < b.find(HEAD) < b.rfind("\ngo"), "CLAUDE.md 位置 %d < 記憶 %d < 使用者訊息 %d；在 system=%s" % (b.find("QA-PROJECT-MD"), b.find(HEAD), b.rfind("\ngo"), HEAD in text_of(r["req"].get("system"))))
    check("FR-178-05-topic", "QA-TOPIC-BODY" not in b, "topic 檔內容帶入=%s" % ("QA-TOPIC-BODY" in b))
    os.remove(c.mdir + "/MEMORY.md")
    r, rc, err = p(c)
    check("AC-178-01-對照刪除", rc == 0 and HEAD not in blob(r) and "MEMORY" not in err, "刪掉 MEMORY.md 後含區塊=%s；stderr=%s" % (HEAD in blob(r), one(err, 200)))
    write_mem(c.mdir, "  \n\n\t\n")
    r, rc, err = p(c)
    check("FR-178-05-空白", rc == 0 and HEAD not in blob(r), "只有空白的 MEMORY.md 含區塊=%s" % (HEAD in blob(r)))


# ---------- AC-178-08：上限 ----------
def limits():
    tail = "Keep index entries to one line under ~200 chars; move detail into topic files."
    def run(tag, body):
        c = case(tag, mem=body)
        r, rc, err = p(c)
        return c, block(r), err
    c, b, err = run("l250", "".join("- L%04d\n" % i for i in range(1, 251)))
    w = '> WARNING: MEMORY.md is 250 lines (limit: 200). Only part of it was loaded: 50 of 250 lines were cut off, starting at line 201 ("- L0201"). ' + tail
    check("AC-178-08-250行", "> - L0200\n" in b and "> - L0201\n" not in b and w in b and "WARNING" not in err, "含第 200 行、不含 201=%s；警告逐字=%s；stderr 有警告=%s；末段=%s" % ("> - L0200" in b and "> - L0201\n" not in b, w in b, "WARNING" in err, b[-300:]))
    c, b, err = run("l200", "".join("- L%04d\n" % i for i in range(1, 201)))
    check("AC-178-08-200行對照", "> - L0200" in b and "WARNING" not in b, "恰 200 行：含第 200 行=%s、有警告=%s" % ("> - L0200" in b, "WARNING" in b))
    # 100 行中文：字元數含換行恰 25,000（位元組約 75,000）
    lines = ["字" * 249] * 99 + ["字" * 250]
    body = "\n".join(lines)
    c, b, err = run("c25000", body + "\n")
    check("AC-178-08-25000字元", len(body) == 25000 and b.count("\n> 字") == 100 and "WARNING" not in b, "字元數 %d、位元組 %d：帶入行數=%d、有警告=%s" % (len(body), len(body.encode()), b.count("\n> 字"), "WARNING" in b))
    body = body + "尾"
    c, b, err = run("c25001", body + "\n")
    kb = "%.1fKB" % (len((body + "\n").encode()) / 1024)
    w = '> WARNING: MEMORY.md is %s (limit: 24.4KB) — index entries are too long. Only part of it was loaded: 1 of 100 lines were cut off, starting at line 100 ("%s…"). %s' % (kb, "字" * 60, tail)
    check("AC-178-08-25001字元", len(body) == 25001 and b.count("\n> 字") == 99 and w in b, "字元數 %d：帶入行數=%d、警告逐字=%s；末段=%s" % (len(body), b.count("\n> 字"), w in b, b[-260:]))
    c, b, err = run("c1line", "z" * 30000 + "\n")
    w = "> WARNING: MEMORY.md is 29.3KB (limit: 24.4KB) — index entries are too long. Only part of it was loaded: everything after the first 25000 characters of line 1 was cut off. " + tail
    check("FR-178-05-首行超限", ("> " + "z" * 25000 + "\n") in b and "z" * 25001 not in b and w in b, "帶入 z 數=%d；警告逐字=%s" % (b.count("z") - w.count("z"), w in b))


# ---------- AC-178-04／05、FR-178-01／02：開關 ----------
SUMMARY = lambda r: {"text": 'done "summary": "QA decision alpha"'}


def switches():
    off = {"autoMemoryEnabled": False}
    on = {"autoMemoryEnabled": True}
    grid = [("sdef", "無設定", {}, {}, True),
            ("suser", "user=false", {"user": off}, {}, False),
            ("scuser", "~/.claude/settings.json=false", {"claude_user": off}, {}, False),
            ("sproj", "project=false、managed 未設", {"project": off}, {}, False),
            ("slocal", "local=false", {"local": off}, {}, False),
            ("smant", "managed=true、project=false", {"managed": on, "project": off}, {}, True),
            ("smanf", "managed=false、project=true", {"managed": off, "project": on}, {}, False),
            ("senv1", "env=1、user=true", {"user": on}, {"CLAUDE_CODE_DISABLE_AUTO_MEMORY": "1"}, False),
            ("senv0", "env=0、user=true", {"user": on}, {"CLAUDE_CODE_DISABLE_AUTO_MEMORY": "0"}, True),
            ("senv0f", "env=0、user=false", {"user": off}, {"CLAUDE_CODE_DISABLE_AUTO_MEMORY": "0"}, False)]
    for tag, label, layers, env, want in grid:
        c = case(tag, mem="- [甲](a.md)\n", env=env, answer=SUMMARY, **layers)
        r, rc, err = p(c)
        got = HEAD in blob(r)
        cap = os.path.exists(c.mdir + "/qa-decision-alpha.md")
        ac = "AC-178-05" if tag.startswith("senv") else "AC-178-04"
        check("%s-%s" % (ac, tag), rc == 0 and got == want and cap == want, "%s：帶入=%s、結束後自動擷取=%s（預期皆 %s）rc=%s" % (label, got, cap, want, rc))
        if tag == "suser":
            rc, out, err = omm(c, "memory", "write", "foo", "--content", "QA manual note")
            _, lst, lerr = omm(c, "memory", "list")
            check("AC-178-04-手動寫入", rc == 0 and os.path.exists(c.mdir + "/foo.md") and "foo" in lst, "停用時 memory write rc=%s；list=%s" % (rc, one(lst, 200)))
            info("FR-178-10-list註記", "停用時 `ommd memory list` 的 stderr=%r；stdout=%r" % (lerr[:200], lst[:200]))


# ---------- AC-178-02／09、FR-178-06／09：自動擷取與索引 ----------
def capture():
    c = case("k01", answer=lambda r: {"text": 'done "summary": "QA decision A"' if "gobravo" not in blob(r) else 'done "summary": "QA decision B"'})
    other = c.d + "/repo-b"
    os.makedirs(other)
    git(other, "init", "-q")
    bdir = "%s/.claude/projects/%s/memory" % (c.home, key(other))
    p(c)
    a1 = memfiles(c.mdir)
    check("AC-178-02-A", a1 == ["MEMORY.md", "qa-decision-a.md"] and memfiles(bdir) == [], "repo A 執行後：A=%s、B=%s" % (a1, memfiles(bdir)))
    p(c, cwd=other, prompt="gobravo")
    check("AC-178-02-B", memfiles(c.mdir) == a1 and memfiles(bdir) == ["MEMORY.md", "qa-decision-b.md"], "repo B 執行後：A=%s、B=%s；projects 下全部=%s" % (memfiles(c.mdir), memfiles(bdir), all_memfiles(c)))
    body = open(c.mdir + "/qa-decision-a.md").read()
    check("AC-178-09-frontmatter", body.startswith("---\n") and "\n  node_type: memory\n" in body and "\n  type: project\n" in body, "frontmatter=%s" % body[:200])
    info("AC-178-09-modified", "含 modified:=%s（第 2 段）" % ("modified:" in body))
    p(c)
    idx = open(c.mdir + "/MEMORY.md").read()
    check("AC-178-09-不重複", memfiles(c.mdir) == a1 and idx.count("qa-decision-a.md") == 1, "同內容再跑一次：檔案=%s；索引=%r" % (memfiles(c.mdir), idx))
    r, _, _ = p(c)
    check("AC-178-09-下次帶入", "> - [QA decision A](qa-decision-a.md) — QA decision A" in block(r), "下一個會話帶入的區塊含擷取項目=%s" % ("qa-decision-a.md" in block(r)))
    # 手動 write／delete 維護同一份索引
    rc1, _, _ = omm(c, "memory", "write", "note1", "--content", "hello")
    mid = open(c.mdir + "/MEMORY.md").read()
    rc2, _, _ = omm(c, "memory", "delete", "note1")
    after = open(c.mdir + "/MEMORY.md").read()
    check("FR-178-09-write-delete", rc1 == 0 and rc2 == 0 and mid.count("(note1.md)") == 1 and "note1.md" not in after and "qa-decision-a.md" in after, "write 後索引=%r；delete 後=%r" % (mid, after))


# ---------- AC-178-03／12、FR-178-04：目錄導出 ----------
def derive():
    c = case("w01", mem="- QA-ROOT-ENTRY\n")
    sub = c.proj + "/a/b"
    os.makedirs(sub)
    wt = c.d + "/wt"
    git(c.proj, "worktree", "add", "-q", wt)
    for tag, cwd, label in [("sub", sub, "子目錄"), ("wt", wt, "git worktree")]:
        r, rc, _ = p(c, cwd=cwd)
        check("AC-178-03-帶入-" + tag, "> - QA-ROOT-ENTRY" in blob(r) and os.path.realpath(c.mdir) in block(r), "%s：帶入主 repo 的索引=%s" % (label, "> - QA-ROOT-ENTRY" in blob(r)))
    rc, _, _ = omm(c, "memory", "write", "fromwt", "--content", "from worktree", cwd=wt)
    _, lst, _ = omm(c, "memory", "list", cwd=c.proj)
    _, lst2, _ = omm(c, "memory", "list", cwd=sub)
    check("AC-178-03-CLI", rc == 0 and os.path.exists(c.mdir + "/fromwt.md") and "fromwt" in lst and lst == lst2, "worktree 寫入後，主根 list 含=%s、子目錄 list 相同=%s" % ("fromwt" in lst, lst == lst2))
    n = case("n01", repo=False)
    rc, _, _ = omm(n, "memory", "write", "plain", "--content", "x")
    ok1 = os.path.exists(n.mdir + "/plain.md")
    write_mem(n.mdir, "- QA-NONGIT\n")
    r, _, _ = p(n)
    s = n.proj + "/child"
    os.makedirs(s)
    r2, _, _ = p(n, cwd=s)
    check("AC-178-12-非git", rc == 0 and ok1 and "> - QA-NONGIT" in blob(r) and "> - QA-NONGIT" not in blob(r2), "非 git：write 落在 cwd 鍵=%s、同目錄帶入=%s、子目錄（不同 cwd）帶入=%s" % (ok1, "> - QA-NONGIT" in blob(r), "> - QA-NONGIT" in blob(r2)))
    rc, out, err = omm(n, "memory", "path")
    info("第2段-memory-path", "rc=%s out=%r err=%r" % (rc, out[:150], err[:150]))


# ---------- OMMD_MEMORY_DIR ----------
def override():
    c = case("o01", mem="- QA-DEFAULT-DIR\n", answer=SUMMARY)
    od = c.d + "/override"
    write_mem(od, "- QA-OVERRIDE-DIR\n")
    e = {"OMMD_MEMORY_DIR": od}
    r, rc, _ = p(c, env=e)
    b = blob(r)
    check("FR-178-06-override-帶入與擷取", "> - QA-OVERRIDE-DIR" in b and "QA-DEFAULT-DIR" not in b and os.path.exists(od + "/qa-decision-alpha.md") and memfiles(c.mdir) == ["MEMORY.md"],
          "OMMD_MEMORY_DIR：帶入覆寫目錄=%s、預設目錄內容=%s、擷取寫到=%s、預設目錄=%s" % ("QA-OVERRIDE-DIR" in b, "QA-DEFAULT-DIR" in b, memfiles(od), memfiles(c.mdir)))
    rc, _, err = omm(c, "memory", "write", "viacli", "--content", "x", env=e)
    info("OMMD_MEMORY_DIR-CLI", "memory write rc=%s；寫到覆寫目錄=%s、預設目錄=%s" % (rc, os.path.exists(od + "/viacli.md"), os.path.exists(c.mdir + "/viacli.md")))
    r, _, _ = p(c)
    check("FR-178-06-override-對照", "> - QA-DEFAULT-DIR" in blob(r) and "QA-OVERRIDE-DIR" not in blob(r), "不設環境變數時帶入預設目錄=%s" % ("QA-DEFAULT-DIR" in blob(r)))
    n = case("o02", answer=SUMMARY)
    p(n)
    st = os.stat(n.mdir) if os.path.isdir(n.mdir) else None
    info("NFR-178-03-目錄權限", "原本不存在的記憶目錄由自動擷取建立=%s；mode=%s（條文 0700 列在 autoMemoryDirectory 情境）" % (bool(st), st and oct(st.st_mode & 0o777)))


# ---------- FR-178-11、NFR-178-05 ----------
def failopen():
    for tag, label, mk in [("f01", "非 UTF-8", lambda c: write_mem(c.mdir, b"- QA-SECRET-LINE\n\xff\xfe\n")), ("f02", "chmod 000", lambda c: (write_mem(c.mdir, "- QA-SECRET-LINE\n"), os.chmod(c.mdir + "/MEMORY.md", 0)))]:
        c = case(tag)
        mk(c)
        r, rc, err = p(c)
        warn = [l for l in err.split("\n") if "MEMORY.md" in l]
        check("FR-178-11-" + tag, rc == 0 and HEAD not in blob(r) and len(warn) == 1 and "QA-SECRET-LINE" not in err, "%s：rc=%s、帶入=%s、警告=%s、警告含內容=%s" % (label, rc, HEAD in blob(r), warn, "QA-SECRET-LINE" in err))
    c = case("f03", mem="- QA-SECRET-LINE\n")
    dbg = c.d + "/debug.log"
    n = len(c.reqs)
    rc, out, err = omm(c, "-d", "--debug-file", dbg, "-p", "go")
    text = err + (open(dbg).read() if os.path.exists(dbg) else "")
    sent = "QA-SECRET-LINE" in blob(c.reqs[n])
    check("NFR-178-05-debug", rc == 0 and sent and "DEBUG" in text and "QA-SECRET-LINE" not in text, "記憶有送出=%s；debug 輸出 %d 字元、含記憶內容=%s" % (sent, len(text), "QA-SECRET-LINE" in text))


# ---------- 子代理、--bare、--safe-mode、--system-prompt ----------
def scope():
    def answer(r):
        if "QASUB" in text_of(r["req"]["messages"][0].get("content")):
            return {"text": "SUB-DONE"}
        done_ = any(isinstance(m.get("content"), list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in m["content"]) for m in r["req"]["messages"])
        return {"text": "STUB-DONE"} if done_ else {"tool": "Agent", "input": {"description": "x", "subagent_type": "general-purpose", "prompt": "QASUB"}}
    c = case("u01", mem="- QA-MEM-ENTRY\n", answer=answer)
    rc, out, err = omm(c, "--permission-mode", "bypassPermissions", "-p", "go")
    main = [r for r in c.reqs if "QASUB" not in text_of(r["req"]["messages"][0].get("content"))]
    sub = [r for r in c.reqs if "QASUB" in text_of(r["req"]["messages"][0].get("content"))]
    check("FR-178-05-子代理", main and sub and "QA-MEM-ENTRY" in blob(main[0]) and all("QA-MEM-ENTRY" not in blob(r) for r in sub), "主會話含=%s；子代理請求 %d 個、含=%s" % (main and "QA-MEM-ENTRY" in blob(main[0]), len(sub), [("QA-MEM-ENTRY" in blob(r)) for r in sub]))
    c = case("u02", mem="- QA-MEM-ENTRY\n")
    base, _, _ = p(c)
    for flag, args in [("--bare", ["--bare"]), ("--safe-mode", ["--safe-mode"])]:
        r, rc, err = p(c, *args)
        check("帶入-" + flag, rc == 0 and "QA-MEM-ENTRY" in blob(base) and r["req"]["messages"] and "QA-MEM-ENTRY" not in blob(r), "%s：rc=%s 帶入=%s（對照不加旗標=%s）" % (flag, rc, "QA-MEM-ENTRY" in blob(r), "QA-MEM-ENTRY" in blob(base)))
    r, rc, err = p(c, "--system-prompt", "QA-CUSTOM-SYSTEM")
    sysx, msg = text_of(r["req"].get("system")), text_of(r["req"]["messages"][0].get("content"))
    check("帶入---system-prompt", "QA-CUSTOM-SYSTEM" in sysx and "QA-MEM-ENTRY" not in sysx and "QA-MEM-ENTRY" in msg, "--system-prompt：system 含記憶=%s、第一則使用者訊息含=%s" % ("QA-MEM-ENTRY" in sysx, "QA-MEM-ENTRY" in msg))
    s = case("u03", answer=SUMMARY)
    p(s, "--bare")
    info("第2段-bare-擷取", "--bare 執行後的記憶檔=%s（停止擷取屬第 2 段）" % memfiles(s.mdir))


# ---------- 接續、壓縮後重新載入、互動、/context ----------
def resume():
    c = case("r01", mem="- QA-V1\n")
    p(c)
    write_mem(c.mdir, "- QA-V2\n")
    n = len(c.reqs)
    rc, out, err = omm(c, "-c", "-p", "again")
    r = c.reqs[n]
    hist = len(r["req"]["messages"])
    check("FR-178-05-continue", rc == 0 and hist >= 3 and "> - QA-V2" in blob(r), "-c -p：rc=%s、訊息數 %d、帶入新內容=%s、仍含舊內容=%s" % (rc, hist, "QA-V2" in blob(r), "> - QA-V1" in blob(r)))


def tui():
    c = case("t01", mem="- QA-V1\n")
    c.tui()
    assert c.wait(PROMPT, 30), c.screen()
    time.sleep(1)
    def turn(text, t=20):
        n = len(c.reqs)
        c.key(text)
        end = time.time() + t
        while time.time() < end and len(c.reqs) <= n:
            time.sleep(0.2)
        time.sleep(1.5)
        return c.reqs[n] if len(c.reqs) > n else {"req": {"messages": []}}
    r1 = turn("one")
    check("FR-178-05-互動", "> - QA-V1" in blob(r1), "互動第 1 回合帶入=%s" % ("QA-V1" in blob(r1)))
    write_mem(c.mdir, "- QA-V2\n")
    r2 = turn("two")
    info("互動-改檔未壓縮", "第 2 回合帶入 V1=%s、V2=%s" % ("> - QA-V1" in blob(r2), "> - QA-V2" in blob(r2)))
    turn("/compact")
    r3 = turn("three")
    check("FR-178-05-壓縮後", "> - QA-V2" in blob(r3) and "> - QA-V1" not in text_of(r3["req"].get("system")), "/compact 後的回合：帶入 V2=%s、system 仍有 V1=%s（壓縮前第 2 回合有 V2=%s）" % ("> - QA-V2" in blob(r3), "> - QA-V1" in text_of(r3["req"].get("system")), "> - QA-V2" in blob(r2)))
    c.key("/context all")
    time.sleep(2)
    s = c.screen()
    flat = re.sub(r"[║\s]", "", s)    # 長路徑會在框內換行
    check("usage-context-列出", "MEMORY.md" in flat, "/context all 畫面含 MEMORY.md=%s；相關行=%s" % ("MEMORY.md" in flat, [l.strip() for l in s.split("\n") if "MEMORY" in l or "AGENTS" in l][:6]))
    c.key("/exit")


# ---------- FR-178-08／AC-178-11：清理不刪記憶 ----------
def sweep():
    c = case("z01", mem="- [old](old.md)\n", user={"cleanupPeriodDays": 1})
    put(c.mdir + "/old.md", "old\n")
    sdir = c.home + "/.moda/sessions"
    put(sdir + "/qa-old.json", {"id": "qa-old", "last_used_unix": 1000, "created_unix": 1000})
    put(sdir + "/qa-old.messages.jsonl", "")
    for f in (c.mdir + "/old.md", c.mdir + "/MEMORY.md", sdir + "/qa-old.json", sdir + "/qa-old.messages.jsonl"):
        os.utime(f, (1000, 1000))
    before = os.path.exists(sdir + "/qa-old.json")
    rc, out, err = omm(c, "session", "list")
    check("AC-178-11-sweep", before and not os.path.exists(sdir + "/qa-old.json") and memfiles(c.mdir) == ["MEMORY.md", "old.md"], "cleanupPeriodDays=1：過期 session 被刪=%s、同樣過期的記憶檔=%s rc=%s" % (not os.path.exists(sdir + "/qa-old.json"), memfiles(c.mdir), rc))


par([inject, limits, switches, capture, derive, override, failopen, scope, resume, tui, sweep], 6)
finish()
PY
