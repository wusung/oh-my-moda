#!/usr/bin/env bash
# 驗收腳本 SA-197（依據 docs/requirements/sa/REQ-197-scratchpad.md，AC-197-01～11）。
# 用法：bash <本檔> <沙盒路徑> <執行檔>
# 2026-12-23 改寫原因：舊版 pty 驅動會讀真金鑰、執行 PATH 上的另一版 ommd；#7 沒有把 ommd-<uid> 做成 symlink、#11 沒有帶 --bare、#4 #5 為 SKIP。
# 現在直接執行受測檔，模型是 127.0.0.1 stub（指定工具呼叫），每個情境有自己的假 HOME；除 #1 #2 驗預設 /tmp 外，根目錄以 OMMD_TMPDIR 指到沙盒。
# 編號帶字母者是同一條 AC 的不同情境；INFO 不計入判定（沒有對應 AC 的 FR，供 PM 參考）。
set -u; SB=$(realpath "${1:?沙盒}") || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-197 <<'PY'
import copy, glob, stat, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略

UID = "ommd-%d" % os.getuid()
BYPASS = ("--permission-mode", "bypassPermissions")
ASK = r"Allow this action\?|Do you want to [^\n]*\?"   # v0.12.0：選單問題列（REQ-316 畫面表）；文字詢問（小終端）仍含 Allow this action?
os.environ.pop("TMPDIR", None)

def slug(p): return re.sub(r"[^A-Za-z0-9]", "-", p)
def cat(p):
    try: return open(p).read()
    except OSError as e: return "（%s）" % type(e).__name__
def mode(p): return oct(stat.S_IMODE(os.lstat(p).st_mode))[2:] if os.path.lexists(p) else "無"
def sysp(r): return text_of(r["req"].get("system"))
def sp_of(r):
    m = re.search(r"^Scratchpad: (/.+)$", sysp(r), re.M)
    return m.group(1) if m else None
def pads(root): return sorted(glob.glob("%s/%s/*/*/scratchpad" % (root, UID)))
def turn_results(r):
    """這次輸入（最後一段 GO-n）之後的工具結果。"""
    out, use = [], {}
    for m in r["req"]["messages"]:
        for b in m["content"] if isinstance(m["content"], list) else [{"type": "text", "text": m["content"]}]:
            if b.get("type") == "text" and re.search(r"GO-\d", b.get("text", "")): out = []
            if b.get("type") == "tool_use": use[b["id"]] = b
            if b.get("type") == "tool_result": out.append((use.get(b["tool_use_id"], {}).get("name"), bool(b.get("is_error")), text_of(b.get("content")), use.get(b["tool_use_id"], {}).get("input")))
    return out
def plan(fn):
    """fn(scratchpad 路徑, 目前結果) → 工具呼叫清單；依序呼叫後回 STUB-DONE。"""
    def f(r):
        res = turn_results(r); cs = fn(sp_of(r), res)
        return {"tool": cs[len(res)][0], "input": cs[len(res)][1]} if len(res) < len(cs) else {"text": "STUB-DONE"}
    return f
def res(c): return turn_results(c.reqs[-1]) if c.reqs else []
def show(rs): return "；".join("%s→is_error=%s %s" % (n, e, one(t, 170)) for n, e, t, _ in rs) or "沒有工具結果"
def wr(p, s="NEW"): return ("write", {"path": p, "content": s})
ENVCMD = ("bash", {"command": 'echo "SP=[$OMMD_SCRATCHPAD_DIR]"'})
def hooks(d): return {"hooks": {ev: [{"matcher": "*", "hooks": [{"type": "command", "command": "cat >> %s/%s.log; echo >> %s/%s.log" % (d, ev, d, ev)}]}] for ev in ("PreToolUse", "Stop")}}
def hook(c, ev): return [json.loads(l) for l in cat("%s/%s.log" % (c.d, ev)).splitlines() if l.startswith("{")]

class S(Case):
    """root：OMMD_TMPDIR（None＝不設，用 /tmp）。"""
    def __init__(self, tag, root="", **kw):
        self.root = "/tmp" if root is None else root or "%s/%s/tmp" % (ROOT, tag)
        env = dict(kw.pop("env", None) or {})
        if root is not None: env["OMMD_TMPDIR"] = self.root
        if root == "": os.makedirs(self.root)
        super().__init__(tag, env=env, **kw)
        self.n = 0
    def again(self, tag):
        """同一 HOME、同一 cwd 的下一個 tmux 會話。"""
        c = copy.copy(self); c.tag = tag; REQS[tag] = REQS[self.tag]; return c
    def start(self, *a):
        self.tui(*a); return self.wait(PROMPT)
    def say(self, t=20):
        """送一則輸入，等 stub 回完這一輪。"""
        self.n += 1; k = "GO-%d" % self.n; self.key(k); end = time.time() + t
        while time.time() < end:
            if self.reqs and k in json.dumps(self.reqs[-1]["req"]["messages"][-1]) + self.reqs[-1]["last"] or any(k in json.dumps(r["req"]["messages"]) for r in self.reqs[-1:]):
                if self.screen().count("STUB-DONE") >= self.n: return True
            time.sleep(.1)
        return False
    def quit(self):
        self.key("/exit"); end = time.time() + 10
        while time.time() < end:
            if "dead" in self.tm("list-panes", "-t", self.tag, "-F", "#{?pane_dead,dead,live}"): return True
            time.sleep(.1)
        return False
    def ids(self): return sorted(os.path.basename(p)[:-15] for p in glob.glob(self.home + "/.moda/sessions/*.messages.jsonl"))

def t12():
    c = S("s1", root=None); base = "/tmp/%s/%s" % (UID, slug(c.proj)); ANSWER["s1"] = plan(lambda sp, r: [wr(sp + "/a.txt", "FROM-FIRST")])
    up = c.start(); atstart = glob.glob(base + "/*/scratchpad"); ok = c.say(); a = sp_of(c.reqs[-1]) if c.reqs else None; ended = c.quit(); ids = c.ids()
    want = "%s/%s/scratchpad" % (base, ids[0] if ids else "?")
    check("1", up and ok and ended and len(ids) == 1 and atstart == [want] and a == want and mode(want) == "700" and mode("/tmp/" + UID) == "700",
          "啟動後、輸入前已有 %s；逐字稿 id=%s；system prompt 路徑相同=%s；權限 scratchpad=%s、%s=%s" % (atstart, ids, a == want, mode(want), UID, mode("/tmp/" + UID)))
    b = c.again("s2"); b.n = 0; ANSWER["s1"] = plan(lambda sp, r: [wr(sp + "/a.txt", "FROM-SECOND")])
    b.start(); b.say(); sb = sp_of(b.reqs[-1]); b.quit(); ids2 = b.ids()
    o = S("s3", root=None); o.proj = o.d + "/x_y.z 1"; os.makedirs(o.proj); o.start(); o.say(); so = sp_of(o.reqs[-1]) if o.reqs else None; o.quit()
    check("2", len(ids2) == 2 and a != sb and {a, sb} == {"%s/%s/scratchpad" % (base, i) for i in ids2} and cat(a + "/a.txt") == "FROM-FIRST" and cat(sb + "/a.txt") == "FROM-SECOND"
          and bool(so) and so.split("/")[3] == slug(o.proj) != slug(c.proj),
          "同 cwd 兩個 session：id=%s；兩棵 scratchpad 的 a.txt 分別為 %s／%s；另一 cwd %s → slug %s" % ([i[:8] for i in ids2], cat(a + "/a.txt"), cat(sb + "/a.txt"), o.proj, so and so.split("/")[3]))

def t3():
    c = S("c1"); ANSWER["c1"] = plan(lambda sp, r: [wr(sp + "/a.txt")]); c.run("-p", "GO-1"); p = pads(c.root)
    i = S("c2"); i.start(); i.say(); i.quit(); q = pads(i.root)
    check("3a", len(p) == 1 and cat(p[0] + "/a.txt") == "NEW" and len(q) == 1 and q[0].split("/")[-2] in i.ids(), "OMMD_TMPDIR=自訂目錄：-p 建立 %s（模型寫入 a.txt=%s）；互動建立 %s" % (p, cat(p[0] + "/a.txt") if p else "-", q))
    bad = "/nonexistent-ro-%d" % os.getpid()
    w = lambda s: [l for l in s.splitlines() if re.search(r"warning: scratchpad", l)]
    n = S("c3", root=bad, project=hooks(ROOT + "/c3")); ANSWER["c3"] = plan(lambda sp, r: [ENVCMD]); n.run(*BYPASS, "-p", "GO-1")
    hk = hook(n, "PreToolUse")
    check("3b", n.rc == 0 and "STUB-DONE" in n.out and len(w(n.err)) == 1 and "panicked" not in n.err and not os.path.exists(bad) and "scratchpad" not in sysp(n.reqs[0]).lower() and sp_of(n.reqs[0]) is None and len(hk) == 1 and "scratchpad_dir" not in hk[0] and "SP=[]" in show(res(n)),
          "OMMD_TMPDIR 不可寫（%s）-p：rc=%s、回覆正常=%s、警告 %d 次 %s；停用後 system prompt 無路徑=%s、hook 無欄位=%s、Bash 變數 %s" % (bad, n.rc, "STUB-DONE" in n.out, len(w(n.err)), w(n.err)[:1], sp_of(n.reqs[0]) is None, bool(hk) and "scratchpad_dir" not in hk[0], show(res(n))))
    m = S("c4", root=bad); up = m.start(); a = m.say(); b = m.say(); s = m.screen(); k = len(re.findall(r"warning: scratchpad", s)); m.quit()
    check("3c", up and a and b and k == 1 and "panicked" not in s, "同上，互動模式送兩則輸入：兩則都有回覆=%s；警告應為一次，實際 %d 次" % (a and b, k))

def t4():
    c = S("p1"); out = c.d + "/other.txt"
    put(out, "ORIG")
    ANSWER["p1"] = plan(lambda sp, r: [wr(sp + "/a.txt", "one"), ("edit", {"path": sp + "/a.txt", "old_string": "one", "new_string": "two"}), ("read", {"path": sp + "/a.txt"})])
    c.start("--permission-mode", "manual"); ok = c.say(); r1 = res(c); sp = sp_of(c.reqs[-1]); s1 = c.screen()
    ANSWER["p1"] = plan(lambda sp, r: [wr(out)])
    c.n += 1; c.key("GO-2"); asked = c.wait(ASK, 10) and c.wait(r"\d\. No\b", 5)
    if asked:   # No 的編號依選單項數而異（REQ-316 FR-316-08）；選 No 中斷回合（FR-316-23），再送一則訊息才看得到該呼叫的結果
        c.tm("send-keys", "-t", c.tag, "-l", re.findall(r"(\d)\. No\b", c.screen())[-1]); time.sleep(1)
        ANSWER["p1"] = lambda r: {"text": "STUB-DONE"}; c.key("GO-3"); c.wait(r"STUB-DONE[\s\S]*STUB-DONE", 10)
    msgs = [b for m in (c.reqs[-1]["req"]["messages"] if c.reqs else []) if isinstance(m["content"], list) for b in m["content"]]
    ids = {b["id"] for b in msgs if b.get("type") == "tool_use" and (b.get("input") or {}).get("path") == out}
    r2 = [("write", bool(b.get("is_error")), text_of(b.get("content")), None) for b in msgs if b.get("type") == "tool_result" and b["tool_use_id"] in ids]; c.quit()
    check("4", ok and len(r1) == 3 and not any(x[1] for x in r1) and cat(sp + "/a.txt") == "two" and not re.search(ASK, s1) and asked and len(r2) == 1 and r2[0][1] and "not executed" in r2[0][2] and cat(out) == "ORIG",
          "manual 互動：scratchpad 內 write／edit／read 不詢問（出現詢問=%s，a.txt=%s）%s ‖ 改成 cwd 外非 scratchpad 路徑：出現詢問=%s，選 No 後 %s，檔案=%s" % (bool(re.search(ASK, s1)), cat(sp + "/a.txt"), show(r1), asked, show(r2), cat(out)))
    q = S("p2"); o2 = q.d + "/other.txt"; ANSWER["p2"] = plan(lambda sp, r: [wr(sp + "/a.txt"), wr(o2)]); q.run("-p", "GO-1"); r3 = res(q)
    check("4b", len(r3) == 2 and not r3[0][1] and r3[1][1] and not os.path.exists(o2), "-p 預設權限：scratchpad 內／外 write：%s；外部檔存在=%s" % (show(r3), os.path.exists(o2)))
    e = S("p3"); o3 = e.d + "/esc.txt"; ANSWER["p3"] = plan(lambda sp, r: [wr(sp + "/../../../../../esc.txt")]); e.run("-p", "GO-1"); r4 = res(e)
    check("4c", len(r4) == 1 and r4[0][1] and not os.path.exists(o3), "-p 預設權限，路徑以 scratchpad 開頭再用 .. 離開（%s，實際位置 %s）應依現行權限拒絕：%s；外部檔被建立=%s" % ((r4[0][3] or {}).get("path", "") if r4 else "", o3, show(r4), os.path.exists(o3)))
    # 4d：不豁免的其他形式（-p 預設權限，應全部拒絕、外部檔不變）：Bash 命令內含 scratchpad 路徑、scratchpad 內指向外部的連結、懸空連結
    x = S("p4"); ext = x.d + "/ext"; dg = x.d + "/dang"; os.makedirs(ext); os.makedirs(dg); bo = x.d + "/bashout.txt"
    def mk(l, t):
        if not os.path.lexists(l): os.symlink(t, l)
    def fx(sp, r):
        mk(sp + "/ln", ext); mk(sp + "/dn", dg + "/z.txt")   # 連結由測試端在 stub 收到請求時建立，模型只發出寫入／命令
        return [wr(sp + "/ln/f.txt"), wr(sp + "/dn"), ("bash", {"command": "printf x > %s/bx; touch %s" % (sp, bo)})]
    ANSWER["p4"] = plan(fx); x.run("-p", "GO-1"); r4d = res(x)
    check("4d", len(r4d) == 3 and all(e for _, e, _, _ in r4d) and not os.path.exists(ext + "/f.txt") and not os.path.exists(dg + "/z.txt") and not os.path.exists(bo),
          "-p 預設權限：scratchpad 內連結指向外部目錄、懸空連結、Bash 命令含 scratchpad 路徑＋外部 touch，應全部拒絕：%s；外部目錄檔=%s、懸空目標=%s、Bash 外部檔=%s" % (show(r4d), os.path.exists(ext + "/f.txt"), os.path.exists(dg + "/z.txt"), os.path.exists(bo)))
    # 4e：另一個會話的 scratchpad 不豁免（-p 預設權限，應拒絕、他會話檔不變）
    o1 = S("p5"); o1.run("-p", "GO-1"); pd = pads(o1.root); oth = pd[0] if pd else None
    o2 = S("p6", root=o1.root); ANSWER["p6"] = plan(lambda sp, r: [wr((oth or "/nonexistent") + "/x-other.txt", "INTRUDE")]); o2.run("-p", "GO-1"); r4e = res(o2)
    check("4e", oth is not None and len(r4e) == 1 and r4e[0][1] and not os.path.exists((oth or "") + "/x-other.txt"),
          "-p 預設權限：另一會話（%s）的 scratchpad 寫入應拒絕：%s；他會話檔案被建立=%s" % (oth, show(r4e), bool(oth) and os.path.exists(oth + "/x-other.txt")))

def tfr():
    d = S("f1", project={"permissions": {"deny": ["Write"]}}); ANSWER["f1"] = plan(lambda sp, r: [wr(sp + "/a.txt")]); d.run("-p", "GO-1")
    info("FR02", "deny 規則 Write 優先於豁免：" + show(res(d)))
    p = S("f2"); ANSWER["f2"] = plan(lambda sp, r: [wr(sp + "/a.txt"), wr(p.proj + "/b.txt")]); p.run("--permission-mode", "plan", "-p", "GO-1")
    info("FR02", "plan 模式寫入 scratchpad（OQ-1 裁決：放行）與專案：%s；a.txt=%s" % (show(res(p)), [cat(x + "/a.txt") for x in pads(p.root)]))
    b = S("f3", project={"permissions": {"blockWritesOutsideWorkingDirectories": True, "blockReadsOutsideWorkingDirectories": True}}); ANSWER["f3"] = plan(lambda sp, r: [wr(sp + "/a.txt"), ("read", {"path": sp + "/a.txt"})]); b.run(*BYPASS, "-p", "GO-1")
    info("FR02", "REQ-172 兩個 block 鍵開啟時存取 scratchpad（FR-197-02：應豁免）：" + show(res(b)))

def t5():
    rows, ok = [], True
    for tag, tui in (("h1", 0), ("h2", 1)):
        c = S(tag, project=hooks(ROOT + "/" + tag)); ANSWER[tag] = plan(lambda sp, r: [ENVCMD])
        if tui: c.start(*BYPASS); c.say(); time.sleep(.5); c.quit()
        else: c.run(*BYPASS, "-p", "GO-1")
        sp = sp_of(c.reqs[-1]); pre, st, r = hook(c, "PreToolUse"), hook(c, "Stop"), res(c)
        g = bool(sp) and os.path.isdir(sp) and pads(c.root) == [sp] and [h.get("scratchpad_dir") for h in pre] == [sp] and bool(st) and all(h.get("scratchpad_dir") == sp for h in st) and len(r) == 1 and "SP=[%s]" % sp in r[0][2]
        ok &= g; rows.append("%s：PreToolUse=%s、Stop=%s、Bash %s、目錄存在=%s" % ("互動" if tui else "-p", [h.get("scratchpad_dir") for h in pre], [h.get("scratchpad_dir") == sp for h in st], show(r), bool(sp) and os.path.isdir(sp)))
    check("5", ok, " ‖ ".join(rows))

def t6():
    c = S("r1", claude_user={"cleanupPeriodDays": 1}); c.start(); c.say(); a = sp_of(c.reqs[-1]); e1 = c.quit(); b = c.again("r2"); b.n = 0; b.start(); b.say(); sb = sp_of(b.reqs[-1]); e2 = b.quit()
    check("6a", e1 and e2 and os.path.isdir(a) and os.path.isdir(sb), "兩個互動 session 以 /exit 結束後 scratchpad 仍存在=%s、%s" % (os.path.isdir(a), os.path.isdir(sb)))
    ia, ib = a.split("/")[-2], sb.split("/")[-2]; sd = c.home + "/.moda/sessions/"
    j = json.load(open(sd + ia + ".json")); old = int(time.time()) - 5 * 86400; j.update(last_used_unix=old, created_unix=old); put(sd + ia + ".json", j); put(a + "/k.txt", "x"); put(sb + "/k.txt", "x")
    c.run("session", "list")
    end = time.time() + 5
    while time.time() < end and os.path.exists(sd + ia + ".messages.jsonl"): time.sleep(.1)
    swept = not os.path.exists(sd + ia + ".json") and not os.path.exists(sd + ia + ".messages.jsonl"); kept = os.path.exists(sd + ib + ".messages.jsonl")
    check("6b", swept and not os.path.exists(a), "session A 超過保留期（cleanupPeriodDays=1），由 ommd 的 REQ-176 清理刪除逐字稿=%s；A 的 scratchpad 應一併消失，仍存在=%s（內容 %s）" % (swept, os.path.exists(a), os.listdir(a) if os.path.isdir(a) else "-"))
    check("6c", swept and kept and cat(sb + "/k.txt") == "x", "A 的逐字稿刪除後，session B 的逐字稿=%s、scratchpad 檔案=%s（未誤刪）" % (kept, cat(sb + "/k.txt")))
    if not (os.path.realpath(c.home) + "/").startswith(os.path.realpath(SB) + "/"): print("HOME 不在沙盒內，停止"); os._exit(2)
    # 6d：purge 刪逐字稿、scratchpad 保留（FR-197-04，2026-12-23 定案照 CC）
    c.run("purge", c.proj, "-y"); purged = not os.path.exists(sd + ib + ".messages.jsonl"); kept2 = os.path.isdir(sb)
    check("6d", purged and kept2, "ommd purge <專案> -y：rc=%s %s；B 逐字稿已刪=%s、B 的 scratchpad 仍在=%s" % (c.rc, one(c.out + c.err, 200), purged, kept2))
    # 6e：逐字稿已不存在、scratchpad 修改時間超過保留期（cleanupPeriodDays=1）→ 保留期清理刪除（FR-197-04 孤兒目錄）
    sid = os.path.dirname(sb)   # 判定對象是 <session-id> 目錄（含其下項目）的 mtime，不只 scratchpad
    for dp, ds, fs in os.walk(sid):
        for x in ds + fs: os.utime(os.path.join(dp, x), (old, old), follow_symlinks=False)
    os.utime(sid, (old, old))
    c.run("session", "list"); end = time.time() + 5
    while time.time() < end and os.path.isdir(sb): time.sleep(.1)
    check("6e", purged and not os.path.isdir(sb), "purge 後 B 的 scratchpad 修改時間超過保留期，再觸發保留期清理：目錄已刪=%s（仍存在=%s）" % (not os.path.isdir(sb), os.path.isdir(sb)))

def t7():
    def one_case(tag, make):
        c = S(tag); make(c); ANSWER[tag] = plan(lambda sp, r: [ENVCMD]); c.run(*BYPASS, "-p", "GO-1"); return c
    v = ROOT + "/victim"; os.makedirs(v)
    c = one_case("l1", lambda c: os.symlink(v, c.root + "/" + UID)); warn = [l for l in c.err.splitlines() if "warning: scratchpad" in l]; made = [os.path.relpath(p, v) for p in glob.glob(v + "/*/*/scratchpad")]
    check("7", c.rc == 0 and "STUB-DONE" in c.out and len(warn) == 1 and not os.listdir(v) and sp_of(c.reqs[0]) is None and "SP=[]" in show(res(c)),
          "OMMD_TMPDIR/%s 是指向 victim/ 的 symlink：rc=%s、警告=%s、在 victim/ 內建立=%s、system prompt 路徑=%s、Bash %s" % (UID, c.rc, warn, made, sp_of(c.reqs[0]), show(res(c))))
    f = one_case("l2", lambda c: put(c.root + "/" + UID, "FILE")); warn = [l for l in f.err.splitlines() if "warning: scratchpad" in l]
    info("7", "對照：%s 是一般檔案 → rc=%s、警告=%s、system prompt 路徑=%s、檔案不變=%s" % (UID, f.rc, warn, sp_of(f.reqs[0]), cat(f.root + "/" + UID) == "FILE"))

def t8():
    c = S("d1", env={"OMMD_DEBUG": "1"}); up = c.start("--append-system-prompt", "QA-APPEND-TEXT"); s0 = c.screen(); ok = c.say(); c.quit(); p = pads(c.root); y = sysp(c.reqs[-1]) if c.reqs else ""
    i = [y.find(x) for x in (p[0] if p else "?", "do not place deliverables", "QA-APPEND-TEXT")]
    n = S("d2"); nup = n.start(); q = n.screen(); nup = nup and "Type /help for available commands." in q; n.quit()   # D-114：須已進入正常畫面，「沒有輸出」才有意義
    check("8", up and ok and nup and len(p) == 1 and p[0] in s0.replace("\n", "") and min(i) >= 0 and "scratchpad" not in q, "OMMD_DEBUG=1 啟動輸出含絕對路徑=%s（未設時不輸出=%s，且已進入正常畫面=%s）；system prompt 含路徑、「do not place deliverables」、--append-system-prompt 文字的位置=%s；段落：%s" % (bool(p) and p[0] in s0.replace("\n", ""), "scratchpad" not in q, nup, i, one(y[y.find("Scratchpad:"):], 330)))

def t9():
    c = S("e1"); c.run("--help"); h = c.out; sec = h[h.find("SESSION SCRATCHPAD"):][:2200] if "SESSION SCRATCHPAD" in h else ""
    need = {"OMMD_TMPDIR": "OMMD_TMPDIR" in sec, "路徑規則": "<session-id>/scratchpad" in sec, "生命週期（隨 session 清除）": bool(re.search(r"Lifecycle:[\s\S]*cleared together with\s+session data", sec))}
    check("9", c.rc == 0 and all(need.values()), "--help 的 SESSION SCRATCHPAD 段：%s" % need)
    info("9", "FR-197-10 另要求的說明：交付物寫回專案=%s、bare 下模型不會自動知道路徑=%s；--bare 段：%s" % (bool(re.search(r"deliverable", sec, re.I)), bool(re.search(r"does not|not (automatically )?know|unaware", sec[sec.find("--bare"):])), one(sec[sec.find("- `--bare`"):], 260)))

def t11():
    rows, ok = [], True
    for tag, tui in (("b1", 0), ("b2", 1)):
        c = S(tag, project=hooks(ROOT + "/" + tag), env={"OMMD_DEBUG": "1"}); fromenv = lambda r: re.search(r"SP=\[(.*?)\]", r[0][2]).group(1) if r else ""
        # --bare 只有 Bash／Read／Edit 工具（REQ-021 AC-021-05），以 read＋edit 驗豁免；檔案由測試端先建立
        def calls(sp, r, fromenv=fromenv):
            p = fromenv(r) + "/a.txt" if r else ""
            if len(r) == 1 and os.path.isdir(os.path.dirname(p)): put(p, "OLD")
            return [ENVCMD, ("read", {"path": p}), ("edit", {"path": p, "old_string": "OLD", "new_string": "NEW"})]
        ANSWER[tag] = plan(calls)
        a = ("--bare", "--permission-mode", "manual")
        if tui:
            c.start(*a); c.key("GO-1"); c.wait(ASK, 10); asked_scr = c.screen(); c.tm("send-keys", "-t", c.tag, "-l", "1"); c.wait("STUB-DONE", 10); scr = c.screen(); asks = len(re.findall(ASK, asked_scr)); time.sleep(.5); c.quit()   # 選 Yes（數字鍵 1）；詢問次數取回答前的畫面
        else:
            put(c.proj + "/.claude/settings.json", dict(hooks(c.d), permissions={"allow": ["Bash(echo:*)", "Bash"]})); c.run(*a, "-p", "GO-1"); scr, asks = c.err, 1
        p = pads(c.root); r = res(c); y = sysp(c.reqs[0]) if c.reqs else "scratchpad"; pre = [h.get("scratchpad_dir") for h in hook(c, "PreToolUse")]
        # bare 停用 hooks（REQ-197 FR-197-03 2026-12-20 註、REQ-021 AC-021-01）故 pre 應為空；精簡 system prompt 含 CWD:／Date:（FR-021-08）
        g = len(p) == 1 and len(r) == 3 and "SP=[%s]" % p[0] in r[0][2] and not r[1][1] and not r[2][1] and asks == 1 and cat(p[0] + "/a.txt") == "NEW" and pre == [] and "scratchpad" not in y.lower() and "CWD:" in y and "Date:" in y and p[0] in scr.replace("\n", "")
        ok &= g; rows.append("%s：目錄=%s、%s、詢問次數=%d（只有 bash）、hook 執行次數=%d、debug 印出路徑=%s、system prompt（%d 字）含 scratchpad 字樣=%s" % ("互動" if tui else "-p", p, show(r), asks if tui else 0, len(pre), bool(p) and p[0] in scr.replace("\n", ""), len(y), "scratchpad" in y.lower()))
    check("11", ok, "--bare " + " ‖ ".join(rows))

par([t12, t3, t4, tfr, t5, t6, t7, t8, t9, t11], 4)
print("SKIP 10 Windows 路徑：Linux 無法執行；REQ 允許以實作報告與路徑單元測試代替，見驗收段", flush=True)
finish()
PY
