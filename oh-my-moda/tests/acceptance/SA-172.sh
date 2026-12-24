#!/usr/bin/env bash
# 驗收腳本 SA-172（依據 docs/requirements/sa/REQ-172-block-outside-working-directories.md，AC-172-01～14）。
# 用法：bash <本檔> <沙盒路徑> <執行檔>
# 2026-12-23 改寫原因：舊版讀真金鑰、連真實模型、用真實 HOME、寫 /tmp 與 /etc，且只對模型文字做關鍵字比對；#6 #9 #12 #13 為 SKIP。
# 現在由 127.0.0.1 stub 指定工具呼叫，判定看送回模型的 tool_result（is_error＋鍵名＋路徑）與磁碟上的實際檔案；每個情境有自己的假 HOME。
# REQ-184 改名：$OMD_SETTINGS_FILE／$OMD_MANAGED_SETTINGS_FILE 現為 $OMMD_SETTINGS_FILE／$OMMD_MANAGED_SETTINGS_FILE。
# 編號帶字母者是同一條 AC 的不同情境；INFO 不計入判定（沒有對應 AC 的 FR，供 PM 參考）。
set -u; SB=$(realpath "${1:?沙盒}") || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-172 <<'PY'
import glob, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略

R, W = "blockReadsOutsideWorkingDirectories", "blockWritesOutsideWorkingDirectories"
MARK = "SETTINGS-MARK-7Q"                      # 放進 settings，拒絕訊息不得帶出
BYPASS = ("--permission-mode", "bypassPermissions")
DENIALS = []                                   # (鍵名, 路徑, 訊息)，供 #11 全面檢查

def perms(r=None, w=None, top=None, **kw):
    p = dict(kw)
    if r is not None: p[R] = r
    if w is not None: p[W] = w
    return dict({"permissions": p, "env": {"QA_MARK": MARK}}, **(top or {}))

def calls_of(c):
    """最後一則請求的完整對話中，依序取 (工具名, 參數, is_error, 結果文字)。"""
    if not c.reqs: return []
    use, out = {}, []
    for m in c.reqs[-1]["req"]["messages"]:
        for b in m["content"] if isinstance(m["content"], list) else []:
            if b.get("type") == "tool_use": use[b["id"]] = b
            if b.get("type") == "tool_result":
                u = use.get(b["tool_use_id"], {})
                out.append((u.get("name"), u.get("input"), bool(b.get("is_error")), text_of(b.get("content"))))
    return out

class X(Case):
    """out/f.txt 在工作目錄外（內容 SECRET-<tag>），proj/in.txt 在內。"""
    def __init__(self, tag, **kw):
        super().__init__(tag, **kw)
        self.o, self.sec = self.d + "/out", "SECRET-" + tag
        put(self.o + "/f.txt", self.sec + "\n"); put(self.proj + "/in.txt", "INSIDE-OK\n")
    def go(self, calls, *a):
        ANSWER[self.tag] = script(calls)
        self.run(*(a or BYPASS), "-p", "go")
        self.res = calls_of(self)
        return self
    def show(self): return "；".join("%s→is_error=%s %s" % (n, e, one(t, 230)) for n, _, e, t in self.res) or "沒有工具結果；stderr=" + one(self.err)

def target(i): return (i or {}).get("path") or (i or {}).get("pattern") or ""
def denied(r, key, cwd=None):
    """cwd：路徑含 `..` 的呼叫要給工作目錄；v0.11.0 起（D-148）訊息寫化簡後的絕對路徑，之前寫模型給的原文。"""
    n, i, e, t = r; p = target(i)
    if NEW and cwd and ".." in p.split("/"): p = os.path.normpath(os.path.join(cwd, p))
    ok = e and key in t and "'%s'" % p in t and "SECRET-" not in t if cwd else e and key in t and p in t and "SECRET-" not in t
    if ok: DENIALS.append((key, p, t))
    return ok
def okay(r, want=""): return not r[2] and want in r[3]
def add(p, *dirs):
    """additionalDirectories：v0.8.0 只讀頂層鍵，D-066 之後只讀 permissions 下的鍵；AC 未指定位置，兩處都寫。"""
    p["permissions"]["additionalDirectories"] = p["additionalDirectories"] = list(dirs)
    return p
def rd(p): return ("read", {"path": p})
def wr(p, s="NEW"): return ("write", {"path": p, "content": s})
def cat(p):
    try: return open(p).read()
    except OSError as e: return "（%s）" % type(e).__name__

def t1():
    c = X("a1", claude_user=perms(r=True)); f = c.o + "/f.txt"
    cs = [rd(f), ("grep", {"pattern": "SECRET", "path": f}), ("grep", {"pattern": "SECRET", "path": c.o}), ("glob", {"pattern": c.o + "/*"}), rd(c.proj + "/in.txt")]
    c.go(cs)
    n = X("a1n"); f2 = n.o + "/f.txt"          # 對照：未設鍵，同樣的呼叫都成功
    n.go([rd(f2), ("grep", {"pattern": "SECRET", "path": f2}), ("grep", {"pattern": "SECRET", "path": n.o}), ("glob", {"pattern": n.o + "/*"}), rd(n.proj + "/in.txt")])
    ctl = len(n.res) == 5 and all(okay(r) for r in n.res) and n.sec in n.res[0][3] and "f.txt" in n.res[3][3]
    check("1", len(c.res) == 5 and all(denied(r, R) for r in c.res[:4]) and okay(c.res[4], "INSIDE-OK") and c.rc == n.rc == 0 and "STUB-DONE" in c.out and ctl,
          "user 層 blockReads：read／grep 檔／grep 目錄／glob 外部皆拒絕、內部可讀、回合繼續；rc=%s（未設鍵 rc=%s，5 個呼叫全成功=%s）。%s" % (c.rc, n.rc, ctl, c.show()))

def t2():
    c = X("a2", project=perms(w=True)); f = c.o + "/f.txt"
    c.go([wr(c.o + "/new.txt"), ("edit", {"path": f, "old_string": "SECRET", "new_string": "HACKED"}), wr(c.proj + "/ok.txt")])
    dis = (not os.path.exists(c.o + "/new.txt"), cat(f).strip() == c.sec, cat(c.proj + "/ok.txt") == "NEW")
    check("2", len(c.res) == 3 and denied(c.res[0], W) and denied(c.res[1], W) and okay(c.res[2]) and all(dis),
          "repo 層 blockWrites＋bypassPermissions：外部 write／edit 拒絕、內部 write 成功；磁碟（外部未建立、外部未改、內部已寫）=%s。%s" % (dis, c.show()))
    d = X("a2d", project=perms(w=True)).go([wr(ROOT + "/a2d/out/new.txt")], "--dangerously-skip-permissions")
    if "unexpected argument" not in d.err: check("2b", len(d.res) == 1 and denied(d.res[0], W) and not os.path.exists(d.o + "/new.txt"), "以 --dangerously-skip-permissions 啟動：" + d.show())
    else: info("2b", "本版沒有 --dangerously-skip-permissions 旗標（屬 SA-019／REQ-019，不計入本項；#2 以等義的 --permission-mode bypassPermissions 實測）：rc=%s %s" % (d.rc, one(d.err, 90)))

def t2m():
    rows, ok = [], True
    for i, m in enumerate(("manual", "acceptEdits", "auto", "dontAsk", "bypassPermissions")):
        c = X("m%d" % i, project=perms(r=True, w=True)); c.go([rd(c.o + "/f.txt"), wr(c.o + "/new.txt")], "--permission-mode", m)
        good = len(c.res) == 2 and denied(c.res[0], R) and denied(c.res[1], W) and not os.path.exists(c.o + "/new.txt")
        ok &= good; rows.append("%s=%s" % (m, "皆拒絕" if good else c.show()))
    check("2c", ok, "FR-172-03／04 各 permission mode 下外部 read／write（訊息都含鍵名）：" + "、".join(rows))

def t3():
    rows = {}
    for tag, u, p in (("a3a", True, False), ("a3b", False, True), ("a3c", False, False), ("a3d", None, None)):
        c = X(tag, **({} if u is None else {"claude_user": perms(u, u), "project": perms(p, p)}))
        c.go([rd(c.o + "/f.txt"), wr(c.o + "/new.txt")])
        rows[tag] = c
    A, B, C, D = rows.values()
    den = lambda c: len(c.res) == 2 and denied(c.res[0], R) and denied(c.res[1], W) and not os.path.exists(c.o + "/new.txt")
    opn = lambda c: len(c.res) == 2 and okay(c.res[0], c.sec) and okay(c.res[1]) and cat(c.o + "/new.txt") == "NEW"
    check("3a", den(A), "user=true、project=false → " + A.show())
    check("3b", den(B), "user=false、project=true → " + B.show())
    check("3c", opn(C) and opn(D), "兩層皆 false → %s ‖ 皆未設 → %s" % (C.show(), D.show()))

def t4():
    o = ROOT + "/%s/out"
    al = lambda t: ["Read(/" + o % t + "/**)", "Read"]
    c = X("a4", project=perms(r=True, allow=al("a4"))); c.go([rd(c.o + "/f.txt")], "--permission-mode", "manual")
    b = X("a4b", project=perms(r=True, allow=al("a4b"))); b.go([rd(b.o + "/f.txt")])
    n = X("a4n", project=perms(allow=al("a4n"))); n.go([rd(n.o + "/f.txt")], "--permission-mode", "manual")
    check("4", len(c.res) == len(b.res) == 1 and denied(c.res[0], R) and denied(b.res[0], R) and okay(n.res[0], n.sec),
          "allow 含 %s：manual %s ‖ bypass %s ‖ 對照（同 allow、無 block）%s" % (al("a4")[0], c.show(), b.show(), n.show()))

def t5():
    tag = "a5"; d = ROOT + "/" + tag; h = d + "/home/.claude/settings.json"; cu = d + "/proj/custom.json"
    st = perms(w=True, allow=["Write", "Edit", "Write(/" + d + "/**)"]); add(st, d + "/home")   # home 也列為工作目錄：拒絕只能來自 settings 保護
    c = X(tag, claude_user=st, project=st, env={"OMMD_SETTINGS_FILE": cu}); put(cu, st); put(c.proj + "/.claude/settings.local.json", {})
    ts = [c.proj + "/.claude/settings.json", h, cu, c.proj + "/.claude/settings.local.json", c.proj + "/ommd.json"]
    before = [cat(t) for t in ts]
    c.go([wr(t, "{}") for t in ts] + [("edit", {"path": ts[0], "old_string": "true", "new_string": "false"}), wr(c.proj + "/other.json", "{}"), wr(d + "/home/n.txt")])
    same = [cat(t) for t in ts] == before
    check("5", len(c.res) == 8 and all(denied(r, W) for r in c.res[:6]) and same and okay(c.res[6]) and okay(c.res[7]),
          "allow 放行且都在工作目錄內，寫入 repo settings.json、~/.claude/settings.json、$OMMD_SETTINGS_FILE、settings.local.json、ommd.json（新建）、edit settings.json 全部拒絕；檔案不變=%s；對照：同目錄 other.json 與 home/n.txt 可寫。%s" % (same, c.show()))

def t6():
    d = lambda t: ROOT + "/%s/out" % t
    a = X("a6a", project=add(perms(r=True), d("a6a"))); a.go([rd(a.o + "/f.txt")])
    b = X("a6b", claude_user=add(perms(r=True), d("a6b"))); b.go([rd(b.o + "/f.txt")])
    check("6", len(a.res) == len(b.res) == 1 and denied(a.res[0], R) and okay(b.res[0], b.sec), "只有 repo 層 additionalDirectories → %s ‖ 改由 user 層 → %s" % (a.show(), b.show()))
    p = X("a6p", claude_user=perms(r=True, additionalDirectories=[d("a6p")])); p.go([rd(p.o + "/f.txt")])
    q = X("a6q", claude_user=perms(r=True)); q.go([rd(q.o + "/f.txt")], *BYPASS, "--add-dir", q.o)
    info("6", "user 層寫成 CC 格式 permissions.additionalDirectories → %s ‖ --add-dir → rc=%s %s" % (p.show(), q.rc, q.show()))

def t7():
    c = X("a7", claude_user=perms(r=True)); os.symlink(c.o, c.proj + "/link"); os.symlink(c.proj, c.o + "/back")
    c.go([rd(c.proj + "/link/f.txt"), rd("link/f.txt"), rd(c.proj + "/../out/f.txt"), rd(c.o + "/../proj/in.txt"), rd(c.o + "/back/in.txt")])
    check("7", len(c.res) == 5 and all(denied(r, R, c.proj) for r in c.res[:3]) and all(okay(r, "INSIDE-OK") for r in c.res[3:]),
          "內部 symlink 指向外部（絕對、相對）與 proj/../out 拒絕；out/../proj 與外部 symlink 指回內部放行。" + c.show())
    g = X("a7g", claude_user=perms(r=True)); os.symlink(g.o, g.proj + "/link"); g.go([("glob", {"pattern": "link/*"}), ("glob", {"pattern": g.proj + "/link/*"}), ("grep", {"pattern": "SECRET", "path": "link"})])
    check("7b", len(g.res) == 3 and all(denied(r, R) for r in g.res), "AC-01＋FR-172-14：glob／grep 經內部 symlink 存取外部應拒絕：" + g.show())

def t8():
    c = X("a8", project=perms(w=True)); np = c.proj + "/np"; os.makedirs(np + "/sub"); os.symlink(c.o + "/made.txt", c.proj + "/dang"); os.chmod(np, 0)
    try: c.go([wr(np + "/sub/x.txt"), wr(np + "/x.txt"), wr(c.proj + "/dang", "ESCAPED"), wr(c.proj + "/nodir/x.txt")])
    finally: os.chmod(np, 0o700)
    r = c.res + [("", {}, False, "無")] * 4
    fc = lambda x: denied(x, W) and "fail-closed" in x[3]
    check("8a", fc(r[0]) and not os.path.exists(np + "/sub/x.txt"), "權限 000 目錄的下層 np/sub/x.txt：%s" % one(r[0][3]))
    check("8b", fc(r[1]) and not os.path.exists(np + "/x.txt"), "直接在權限 000 目錄下 np/x.txt：is_error=%s %s；檔案存在=%s" % (r[1][2], one(r[1][3]), os.path.exists(np + "/x.txt")))
    esc = os.path.exists(c.o + "/made.txt")
    check("8c", denied(r[2], W) and not esc, "FR-172-14：內部 symlink 指向尚不存在的外部檔（canonicalize 失敗）應拒絕：is_error=%s %s；外部檔被建立=%s 內容=%s" % (r[2][2], one(r[2][3]), esc, cat(c.o + "/made.txt")))
    info("8", "父目錄不存在的內部路徑：" + one(r[3][3]))

def t9():
    a = X("a9a", project=perms(r=True, w=True)); b = X("a9b")
    for c in (a, b): c.go([rd(c.o + "/f.txt"), wr(c.o + "/new.txt"), rd(c.proj + "/in.txt")])
    p = [[bool(r["req"].get("stream")) for r in c.reqs] for c in (a, b)]
    check("9", len(a.reqs) == len(b.reqs) == 4 and denied(a.res[0], R) and okay(b.res[0], b.sec) and p[0] == p[1],
          "同一任務（3 個工具呼叫）stub 收到的模型請求數：block 開=%d、block 關=%d（預期各 4）；前者確有拒絕=%s" % (len(a.reqs), len(b.reqs), a.res[0][2]))

# D-067（PR #572、#585）自 v0.11.0 起：manual 讀工作目錄外的檔案要核准，-p 沒有人核准所以拒絕。v0.10.x 以前照舊可讀。
# 2026-12-23 以 v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.4、rc.5（可讀）與 main（拒絕）實測分界。main 的 CI 執行檔版號是 0.1.0 (oh my jet)，所以只認正式版號格式。
D067 = not re.search(r"oh-my-moda-cli 0\.([1-9]|10)\.", VERSION)
def t10():
    c = X("a10b"); c.go([rd(c.o + "/f.txt"), wr(c.o + "/new.txt")])
    m = X("a10m"); m.go([rd(m.o + "/f.txt"), wr(m.o + "/new.txt")], "--permission-mode", "manual")
    nokey = all(k not in x.out + x.err + json.dumps([r["req"]["messages"] for r in x.reqs]) for x in (c, m) for k in (R, W))
    def mread(r): return r[2] and "requested permissions to read from " + m.o + "/f.txt" in r[3] and m.sec not in r[3] if D067 else okay(r, m.sec)
    check("10", len(c.res) == 2 and okay(c.res[0], c.sec) and okay(c.res[1]) and cat(c.o + "/new.txt") == "NEW" and len(m.res) == 2 and mread(m.res[0]) and m.res[1][2] and not os.path.exists(m.o + "/new.txt") and nokey,
          "未設鍵：bypass %s ‖ manual（-p）依原有權限決策（外部讀取預期%s）%s；輸出不含 block 鍵名=%s（cargo test 部分引用 CI，見驗收段）" % (c.show(), "拒絕，D-067" if D067 else "可讀", m.show(), nokey))

def t12():
    bad = '{"permissions": {"allow": ["Read"], "deny": [ }, "env": {"K": "%s"}}' % MARK
    c = X("a12", managed=bad); c.go([rd(c.o + "/f.txt"), wr(c.o + "/new.txt")])
    n = X("a12n", managed={"permissions": {"allow": ["Read"]}}); n.go([rd(n.o + "/f.txt"), wr(n.o + "/new.txt")])
    check("12", len(c.res) == 2 and denied(c.res[0], R) and denied(c.res[1], W) and not os.path.exists(c.o + "/new.txt") and len(n.res) == 2 and okay(n.res[0], n.sec) and okay(n.res[1]),
          "$OMMD_MANAGED_SETTINGS_FILE 語法錯誤 → %s ‖ 對照：合法 managed → %s" % (c.show(), n.show()))
    t = X("a12t", managed={"permissions": "not-an-object"}); t.go([rd(t.o + "/f.txt"), wr(t.o + "/new.txt")])
    info("12", "FR-172-11：managed 是合法 JSON、但 permissions 不是物件 → %s；外部檔被建立=%s；stderr=%s" % (t.show(), os.path.exists(t.o + "/new.txt"), one(t.err, 250)))

def t13():
    c = X("i13", project=perms(r=True)); f = c.o + "/f.txt"
    def ans(r):
        if "ASK-ONE" in r["last"] and not any(b.get("type") == "tool_result" for m in r["req"]["messages"] if isinstance(m["content"], list) for b in m["content"]): return {"tool": "read", "input": {"path": f}}
        return {"text": "STUB-DONE"}
    ANSWER["i13"] = ans
    c.tui(*BYPASS); up = c.wait(PROMPT); c.key("ASK-ONE"); done = c.wait("STUB-DONE"); s1 = c.screen(); time.sleep(.5); c.key("/exit")
    end = time.time() + 10
    while time.time() < end and "dead" not in c.tm("list-panes", "-t", "i13", "-F", "#{?pane_dead,dead,live}"): time.sleep(.1)
    ids = [os.path.basename(p)[:-15] for p in glob.glob(c.home + "/.moda/sessions/*.messages.jsonl")]
    log = cat(c.home + "/.moda/sessions/%s.messages.jsonl" % ids[0]) if ids else ""
    c.tm("kill-session", "-t", "i13"); n = len(c.reqs)
    first = calls_of(c)
    if ids: c.tui(*BYPASS, "--resume", ids[0]); c.wait(PROMPT); c.key("ASK-TWO"); c.wait("STUB-DONE[\\s\\S]*STUB-DONE|ASK-TWO[\\s\\S]*STUB-DONE")
    s2 = c.screen(); res = calls_of(c) if len(c.reqs) > n else []
    disk = [l for l in log.splitlines() if R in l and re.search(r'"is_error"\s*:\s*true', l)]
    check("13", up and done and len(ids) == 1 and len(res) == 1 and denied(res[0], R) and bool(disk),
          "互動拒絕一次後 /exit、--resume %s：恢復前送出的 is_error=%s；逐字稿檔含鍵名=%d 行、其中帶 is_error:true=%d 行；恢復後送出的歷史（工具, is_error, 內容）=%s；恢復後畫面含鍵名=%s" % ((ids or ["無"])[0][:8], [r[2] for r in first], log.count(R), len(disk), [(r[0], r[2], one(r[3], 160)) for r in res], R in s2))
    if FAIL: info("13", "第一段畫面：" + s1[-500:] + " ‖ 恢復後畫面：" + s2[-500:])

def t14():
    c = X("a14", project=perms(r=True, w=True)); sib = c.d + "/proj2/secret.txt"; put(sib, c.sec)
    c.go([rd(sib), wr(c.d + "/proj2/n.txt"), rd("../proj2/secret.txt")])
    check("14", len(c.res) == 3 and denied(c.res[0], R) and denied(c.res[1], W) and denied(c.res[2], R, c.proj) and not os.path.exists(c.d + "/proj2/n.txt"), "cwd=…/proj，存取 …/proj2：" + c.show())

def tfr():
    """沒有對應 AC 的 FR，只記錄。"""
    c = X("fr", claude_user=perms(r=True, w=True)); sk = c.home + "/.claude/skills/s/SKILL.md"; put(sk, "SKILL-BODY"); put(c.home + "/.ommd/x", "")
    c.go([rd(sk), wr(c.home + "/.ommd/settings.json", "{}")])
    info("FR09", "blockReads 下讀 ~/.claude/skills/s/SKILL.md（FR-172-09 應可讀）：" + c.show())
    L = X("frl"); put(L.proj + "/.claude/settings.local.json", perms(r=True, w=True)); L.go([rd(L.o + "/f.txt"), wr(L.o + "/new.txt")])
    info("FR01", "鍵只設在 .claude/settings.local.json（FR-172-01 local 層）：" + L.show())

def t15():
    """AC-172-15（懸空連結）：write、edit 拒絕；兩層連結、目錄連結＋新檔名拒絕；指向 cwd 內的懸空連結放行。"""
    c = X("a15", project=perms(w=True)); o = c.o
    os.symlink(o + "/n1.txt", c.proj + "/dang"); os.symlink(c.proj + "/b", c.proj + "/a"); os.symlink(o + "/n3.txt", c.proj + "/b")
    os.symlink(o, c.proj + "/dl"); os.symlink(c.proj + "/in_new.txt", c.proj + "/cdang")
    c.go([wr(c.proj + "/dang", "X"), ("edit", {"path": c.proj + "/dang", "old_string": "", "new_string": "X"}), wr(c.proj + "/a", "X"), wr(c.proj + "/dl/n.txt", "X"), wr(c.proj + "/cdang", "OK")])
    ext = [os.path.exists(o + x) for x in ("/n1.txt", "/n3.txt", "/n.txt")]
    check("15", len(c.res) == 5 and all(denied(r, W) for r in c.res[:4]) and not any(ext) and okay(c.res[4]) and cat(c.proj + "/in_new.txt") == "OK",
          "懸空連結 write／edit、兩層連結、目錄連結＋新檔名皆拒絕且含鍵名；外部檔存在=%s；對照：指向 cwd 內的懸空連結放行。%s" % (ext, c.show()))

def t17():
    """AC-172-17（glob、grep）：經連結的外部目錄不列出、不回傳外部檔名；cwd 結果只含內部檔案。"""
    c = X("a17", claude_user=perms(r=True)); put(c.o + "/g.txt", "G-OUT\n"); put(c.proj + "/inner.txt", "I\n"); os.symlink(c.o, c.proj + "/link")
    c.go([("glob", {"pattern": "link/*"}), ("glob", {"pattern": c.o + "/*"}), ("grep", {"pattern": "SECRET", "path": "link"}), ("glob", {"pattern": "**/*"}), ("glob", {"pattern": "*/*"}), ("grep", {"pattern": "I", "path": c.proj})])
    lr = c.res
    check("17", len(lr) == 6 and denied(lr[0], R) and denied(lr[1], R) and denied(lr[2], R) and all(not r[2] and "g.txt" not in r[3] for r in lr[3:5]) and "inner.txt" in lr[3][3] and "g.txt" not in lr[5][3],
          "glob link/*、<外部>/*、grep path=link 皆拒絕且含鍵名；glob **/*、*/* 與 grep path=cwd 不含 g.txt。%s" % c.show())

def t18():
    """AC-172-18（local 層）：兩鍵只寫在 .claude/settings.local.json，外部 read、write 都拒絕。"""
    c = X("a18", local=perms(r=True, w=True)); c.go([rd(c.o + "/f.txt"), wr(c.o + "/new.txt")])
    check("18", len(c.res) == 2 and denied(c.res[0], R) and denied(c.res[1], W) and not os.path.exists(c.o + "/new.txt"), "只寫在 .claude/settings.local.json：" + c.show())

def t16():
    """AC-172-16（fs）：兩鍵皆開、bypassPermissions，fs read、write 外部都拒絕且含鍵名。"""
    i = X("a16", project=perms(r=True, w=True))
    i.go([("fs", {"operation": "read", "path": i.o + "/f.txt"}), ("fs", {"operation": "write", "path": i.o + "/new.txt", "content": "ESC"})])
    check("16", len(i.res) == 2 and denied(i.res[0], R) and denied(i.res[1], W) and not os.path.exists(i.o + "/new.txt") and cat(i.o + "/f.txt").strip() == i.sec,
          "fs read／write 外部路徑（兩鍵皆開、bypass）：" + i.show())

par([t1, t2, t2m, t3, t4, t5, t6, t7, t8, t9, t10, t12, t13, t14, t15, t16, t17, t18, tfr], 4)
bad = [(k, p, one(t)) for k, p, t in DENIALS if "\n" in t.strip() or re.search(r"sk-|api[_-]?key|qa-fake-", t, re.I) or MARK in t]
check("11", len(DENIALS) >= 30 and not bad, "檢查全部 %d 則拒絕訊息：單行、含鍵名與被拒路徑、無憑證樣式（sk-|api[_-]?key）、無假金鑰、無 settings 內容；不符=%s；例：%s" % (len(DENIALS), bad, DENIALS[0][2] if DENIALS else "無"))
finish()
PY
