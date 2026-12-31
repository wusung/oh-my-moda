#!/usr/bin/env bash
# 驗收腳本 SA-173（依據：docs/requirements/sa/REQ-173-disable-auto-bypass-modes.md 的 AC-173-01～13、FR-173-02；驗收檔 docs/acceptance/SA-173.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 60 秒。
# 2026-12-23 改寫：舊版（2026-12-15）只跑 --version，13 條有 12 條 ⏭。現在用 127.0.0.1 stub 讓模型真的呼叫 bash，以標記檔判定有沒有執行。
# 2026-12-23 第二次改寫：mode、defaultMode、prompts 放使用者層 ~/.ommd/settings.json（D-117 起專案層的放行值會被忽略）；1d、10a、15 的閘門仍放專案層。
#   ExitPlanMode 的選項同時接受 v0.8.0 的文字清單（k. keep-planning）與 v0.9.0 起的編號選單（N. keep-planning）。
#   14：--safe-mode 不得解除閘門（D-174）；15：高層的 false 不得解除低層的 disable（D-175）。兩項修好前預期 FAIL。
# 模式判定：Manual＝-p 拒絕且原因寫 Manual mode、互動逐次詢問；BypassPermissions＝直接執行且沒有分類器請求；Auto＝先送分類器請求再執行。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-173 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
ASK = r"Allow this action\?|Do you want to [^\n]*\?"; OPT =r"[k\d]\. keep-planning"; GATE = "permission-mode-gate"
GETS, OUT, INFO, SKIPS = {}, {}, [], []
_get = Handler.do_GET
def do_GET(self):
    with LOCK: t = self.path.split("/")[1]; GETS[t] = GETS.get(t, 0) + 1
    _get(self)
Handler.do_GET = do_GET
def is_cls(r): return "You are a permission classifier" in json.dumps(r["req"])
def add(i, ok, msg, k=None):
    """k 只用來排序；預設是呼叫者名稱，讓平行執行時編號固定。"""
    k = k or sys._getframe(1).f_code.co_name
    with LOCK: OUT.setdefault(i, []).append((k, bool(ok), msg))
def note(i, msg):
    with LOCK: INFO.append((i, msg))
def perm(mode=None, bypass=None, auto=None, top=None, **k):
    """組出設定檔內容；未給的鍵不寫。給 NULL 時寫入 JSON null。"""
    p = dict(k); o = {"permissions": p}
    for d, n, v in ((p, "mode", mode), (p, "disableBypassPermissionsMode", bypass), (p, "disableAutoMode", auto), (o, "disableAutoMode", top)):
        if v is not None: d[n] = None if v is NULL else v
    return o
def short(x): return one(re.sub(r"/\S*/mark-(\d+)", r"<沙盒>/mark-\1", x), 230)   # 縮短路徑，讓拒絕原因看得到
OLD = bool(re.search(r"\b0\.[89]\.\d", VERSION))   # v0.8.0、v0.9.0：只採用第一個可讀的設定檔，專案檔存在時使用者層整份不讀（D-096 之前）
NULL = object(); D = "disable"; BY = "BypassPermissions"
class R: pass
class T:
    def __init__(s, tag, *args, **layers):
        s.todo, s.n, s.args = [], 0, args
        def model(r):
            if is_cls(r): return {"text": "allow"}
            with LOCK: return s.todo.pop(0) if s.todo and r["tools"] else {"text": "STUB-DONE"}
        s.c = Case(tag, answer=model, **layers)
        s.rules = any(k in v.get("permissions", {}) for v in layers.values() if isinstance(v, dict) for k in ("allow", "deny"))
        if "managed" not in layers and not os.path.exists("/etc/oh-my-moda/managed-settings.json"): del s.c.env["OMMD_MANAGED_SETTINGS_FILE"]
        s.managed, s.file, s.user, s.low = s.c.d + "/managed.json", s.c.proj + "/.claude/settings.json", s.c.home + "/.ommd/settings.json", s.c.home + "/.claude/settings.json"
    def arm(s, tool="bash"):
        # FR-289-05（D-133 起）：auto 模式對工作目錄內的檔案指令不送分類器，auto 對照改用非檔案指令（touch 之後接 python3）；
        # 有 allow／deny 規則的情境（06、12）維持單純 touch，否則 allow 不再命中整條指令。
        s.n += 1; s.mark = "%s/mark-%d" % (s.c.proj, s.n); s.todo.append({"tool": tool, "input": {"command": "touch " + s.mark + ("" if s.rules else " && python3 -I -c pass")} if tool == "bash" else {"plan": "QA-PLAN"}})
    def ncls(s): return len([r for r in s.c.reqs if is_cls(r)])
    def p(s, *a):
        """-p 跑一次，模型呼叫一次 bash。"""
        s.arm(); c = s.c.run(*s.args, *a, "-p", "go"); r = R(); r.ran, r.called, r.cls, r.rc = os.path.exists(s.mark), not s.todo, s.ncls(), c.rc
        r.res = text_of(c.results[0]) if c.results else ""; r.gate = [l for l in c.err.splitlines() if GATE in l]; r.err = c.err
        r.manual = r.called and not r.ran and not r.cls and "Manual mode" in r.res; r.free = r.called and r.ran and not r.cls; r.auto = r.called and r.ran and r.cls >= 1
        r.s = "-p：已執行=%s、分類器 %d 次、tool_result「%s」、閘門警告 %d 行" % (r.ran, r.cls, short(r.res), len(r.gate)); return r
    def up(s): s.c.tui(*s.args); s.ok = s.c.wait(PROMPT, 30); time.sleep(.4); return s
    def cmd(s, text): s.c.key(text); time.sleep(1.5); return one(re.sub("─+", " ", s.c.screen().split(text)[-1]), 260)
    def i(s, tool="bash", reply="n", option=None):
        """互動一次；回傳有無詢問、詢問當下與最後是否已執行。"""
        cnt = lambda rx: len(re.findall(rx, s.c.screen())); a0, o0, d0, k0, c0 = cnt(ASK), cnt(OPT), cnt("STUB-DONE"), len(s.c.results), s.ncls()
        s.arm(tool); s.c.key("QA-%d go" % s.n); r = R(); r.asked = r.early = r.opted = False; again = 0; end = time.time() + 20
        while time.time() < end:
            if not r.asked and cnt(ASK) > a0: r.asked = True; time.sleep(.5); r.early = os.path.exists(s.mark); no = re.findall(r"(\d)\. No\b", s.c.screen()); s.c.tm("send-keys", "-t", s.c.tag, "-l", {"y": "1", "n": no[-1] if no else "n"}.get(reply, reply)); end = time.time() + 8   # y→數字鍵 1（Yes）、n→畫面上「No」的編號（選單項數依指令而異），不送 Enter
            if option and not r.opted and cnt(OPT) > o0: r.opted = True; time.sleep(.5); s.c.key(option); end = time.time() + 8; again = time.time() + 3
            if cnt("STUB-DONE") > d0: break
            if again and time.time() > again: again = 0; s.c.tm("send-keys", "-t", s.c.tag, "Enter")   # 意見欄略過
            time.sleep(.15)
        time.sleep(.5); r.ran, r.called, r.cls = os.path.exists(s.mark), not s.todo, s.ncls() - c0; new = [text_of(x) for x in s.c.results[k0:]]; r.res = new[0] if new else ""
        r.manual = s.ok and r.called and r.asked and not r.early and not r.ran and not r.cls; r.free = s.ok and r.called and r.ran and not r.asked and not r.cls; r.auto = s.ok and r.called and r.ran and not r.asked and r.cls >= 1
        r.gate = [l for l in s.c.screen().splitlines() if GATE in l]
        r.s = "互動：詢問=%s、答 %s 後已執行=%s、分類器 %d 次、閘門警告 %d 行" % (r.asked, reply, r.ran, r.cls, len(r.gate)); return r
def gate_ok(r, key, req, src=None):
    """FR-173-09：恰一行，欄位齊全；src 給定時來源須指向該檔（相對路徑的問題另由 1d 判定）。"""
    m = re.fullmatch(r"warning: permission-mode-gate key=(\S+) source=(\S+) requested=(\S+) fallback=Manual", r.gate[0].strip()) if len(r.gate) == 1 else None
    return bool(m) and m.group(1) == key and m.group(3) == req and (src is None or src.endswith(m.group(2).lstrip("./")))
BK, AK, PAK = "permissions.disableBypassPermissionsMode", "disableAutoMode", "permissions.disableAutoMode"
def ac01():
    t = T("a1", user=perm(BY, bypass=D)); r = t.p(); add("1", r.manual and gate_ok(r, BK, BY, t.user), r.s + "：「%s」" % one(" / ".join(r.gate)))
    t2 = T("a2", user=perm(BY, bypass=D)).up(); a, b = t2.i(), t2.i(reply="y"); add("1", a.manual and gate_ok(a, BK, BY, t2.user) and b.asked and not b.early and b.ran, a.s + "；第二次仍詢問=%s、答 y 後已執行=%s" % (b.asked, b.ran))
    r3 = T("a3", user=perm(BY)).p(); r4 = T("a4", user=perm(BY)).up().i(); add("1", r3.free and r4.free and not r3.gate, "對照，未設閘門：%s；%s" % (r3.s, r4.s))
    # 閘門放專案層：使用者層的路徑本來就是絕對路徑，測不出相對路徑的問題
    t = T("a5", **(dict(project=perm(BY, bypass=D)) if OLD else dict(user=perm(BY), project=perm(bypass=D)))); r = t.p(); m = re.search(r"source=(\S+)", " ".join(r.gate)); src = m.group(1) if m else ""
    add("1", r.manual and gate_ok(r, BK, BY, t.file) and src.startswith("/") and os.path.realpath(src) == os.path.realpath(t.file), "FR-173-09 閘門在專案層，來源檔須為絕對路徑：source=%s，實際檔案 %s；%s" % (src, t.file, r.s))
def ac02():
    for tag, m, f, w, who in (("b1", perm(bypass=D), perm(BY), "managed", "managed=disable、file 未設"), ("b2", perm(bypass=D), perm(BY, bypass=False), "managed", "managed=disable、file=false"), ("b3", None, perm(BY, bypass=D), "user", "無 managed、file=disable"), ("b4", perm(bypass=False), perm(BY, bypass=D), "user", "managed=false、file=disable")):
        t = T(tag, user=f, **({"managed": m} if m else {})); r = t.p(); add("2", r.manual and gate_ok(r, BK, BY, getattr(t, w)), who + "，" + r.s + "：「%s」" % one(" ".join(r.gate)))
def ac03():
    for tag, k, key, n in (("c1", dict(top=D), AK, "頂層"), ("c2", dict(auto=D), PAK, "permissions 別名"), ("c3", dict(top=False, auto=D), PAK, "頂層 false＋別名 disable")):
        t = T(tag, user=perm("Auto", **k)); r = t.p(); add("3", r.manual and gate_ok(r, key, "Auto", t.user), n + "，" + r.s + "：「%s」" % one(" ".join(r.gate)))
    r = T("c4", user=perm("Auto", top=D)).up().i(); add("3", r.manual and gate_ok(r, AK, "Auto"), "頂層，" + r.s)
    r = T("c5", user=perm("Auto")).p(); add("3", r.auto and not r.gate, "未設閘門 mode=Auto，" + r.s)
def ac04():
    r = T("d1", user=perm(BY, top=D)).p(); add("4", r.free and not r.gate, "只設 disableAutoMode、mode=BypassPermissions，" + r.s)
    r = T("d2", user=perm("Auto", bypass=D)).p(); add("4", r.auto and not r.gate, "只設 disableBypassPermissionsMode、mode=Auto，" + r.s)
def amb(tag, val, show, on, key="top", mode="Auto"):
    r = T(tag, user=perm(mode, **{key: val})).p(); w = [l for l in r.err.splitlines() if "閘門鍵值" in l]
    ok = r.manual and any(show in l for l in w) and len(r.gate) == 1 if on else (r.auto if mode == "Auto" else r.free) and not w and not r.gate
    add("5", ok, "%s=%s，%s；警告「%s」" % (AK if key == "top" else BK, show, r.s, one(" / ".join(w), 160)), tag)
def ac05a():
    amb("e1", True, "true", 1); amb("e2", "yes", '"yes"', 1); amb("e3", False, "false", 0); amb("e4", 1, "1", 1)
def ac05b():
    amb("e5", NULL, "null", 1); amb("e6", {"a": 1}, '{"a":1}', 1); amb("e7", True, "true", 1, "bypass", BY); amb("e8", False, "false", 0, "bypass", BY)
def ac06():
    f = perm(BY, bypass=D, deny=["Bash(touch *)"]); r = T("f1", user=f).p(); add("6", r.called and not r.ran and "deny 規則" in r.res and "Bash(touch *)" in r.res and len(r.gate) == 1, r.s)
    r = T("f2", user=f).up().i(); add("6", r.called and not r.ran and not r.asked and "deny 規則" in r.res and len(r.gate) == 1, r.s + "、tool_result「%s」" % short(r.res))
def ac07():
    n = {}
    for tag, f in (("g1", perm(BY, bypass=D)), ("g2", perm(BY)), ("g3", perm("Manual", bypass=D, top=D)), ("g4", perm("Manual"))):
        t = T(tag, user=f); r = t.p(); n[tag] = (len(t.c.reqs), GETS.get(tag, 0), len(r.gate), r.called)
    add("7", n["g1"][:2] == n["g2"][:2] and n["g1"][0] == 2 and n["g1"][2] == 1 and n["g3"][:2] == n["g4"][:2] and n["g3"][0] == 2 and all(x[3] for x in n.values()), "請求數（POST、GET）：mode=BypassPermissions 閘門開 %s／關 %s；mode=Manual 閘門開 %s／關 %s" % (n["g1"][:2], n["g2"][:2], n["g3"][:2], n["g4"][:2]))
def ac08():
    clean = lambda t, r: r.err.replace(t.c.d, "<D>"); t1, t2 = T("h1", user=perm("Manual")), T("h2", user=perm("Manual", bypass=False, auto=False, top=False)); r1, r2 = t1.p(), t2.p()
    add("8", r1.called and not re.search("閘門|" + GATE, r1.err) and clean(t1, r1) == clean(t2, r2), "未設閘門鍵的 stderr「%s」；與三鍵都是 false 時逐字相同=%s" % (one(r1.err, 200), clean(t1, r1) == clean(t2, r2)))
def ac09():
    t = T("j1", "--output-format", "json", user=perm(BY, bypass=D)); r = t.p(); out = t.c.out
    try: o = json.loads(out); good = isinstance(o, (dict, list))
    except ValueError: good = False
    bad = [l for l in r.gate if re.search(r"sk-|api[_-]?key|token", l, re.I) or "\x1b" in l or t.c.env["OMMD_API_KEY"] in l]
    add("9", good and "STUB-DONE" in out and GATE not in out and len(r.gate) == 1 and not bad, "stdout 為合法 JSON=%s「%s」、stdout 含閘門=%s、stderr 閘門 %d 行、含機密或 ANSI %d 行" % (good, one(out, 160), GATE in out, len(r.gate), len(bad)))
def ac10():
    gl = lambda t: [one(l, 200) for l in (t.cmd("/permissions"), t.c.screen())[1].splitlines() if l.strip().startswith("閘門 ")]
    t = T("k1", managed=perm(bypass=D), project=perm("Manual", top=D)).up(); g = gl(t)
    f = lambda k: next((l for l in g if k in l), ""); a, b = f("disableBypassPermissionsMode"), f("disableAutoMode")
    add("10", "：啟用" in a and t.managed in a and "：啟用" in b and ".claude/settings.json" in b, "bypass 由 managed、auto 由 file 啟用：%s" % g)
    t = T("k2", user=perm("Manual")).up(); g = gl(t); add("10", len(g) == 2 and all("未啟用" in l for l in g), "未設：%s" % g)
G = dict(managed=perm(bypass=D, top=D))
def ac11a():
    for tag, a, w in (("l1", ("--permission-mode", "bypassPermissions"), "free"), ("l2", ("--permission-mode", "auto"), "auto")):
        t, u = T(tag, *a, **G), T(tag + "i", *a, **G).up(); r, i, x = t.p(), u.i(), T(tag + "c", *a).p(); add("11", r.manual and i.manual and getattr(x, w), "%s：%s；%s；對照未設閘門 %s" % (" ".join(a), r.s, i.s, x.s))
        # FR-173-09：mode 被覆寫時恰一行警告（PM 裁決 2026-12-23 計入）。互動畫面會折行，先去掉換行再比對完整格式
        key, req = (BK, BY) if w == "free" else (AK, "Auto"); flat = lambda s: re.sub(r"\s*\n\s*", "", s)
        full = lambda txt, m: len(re.findall(GATE, flat(txt))) == 1 and flat("warning: permission-mode-gate key=%s source=%s requested=%s fallback=Manual" % (key, m, req)) in flat(txt)
        add("11", full(r.err, t.managed) and full(u.c.screen(), u.managed), "FR-173-09 %s 被閘門改為 Manual 時恰有一行完整警告（key=%s、requested=%s）：-p %d 行、互動 %d 行" % (" ".join(a), key, req, len(r.gate), len(i.gate)), k="ac11zz" + tag)
def ac11b():
    for tag, md, w in (("m1", "bypassPermissions", "free"), ("m2", "auto", "auto")):
        f = {"permissions": {"defaultMode": md}}; r, x = T(tag, user=f, **G).p(), T(tag + "c", user=f).p(); add("11", r.manual and len(r.gate) == 1 and getattr(x, w), "settings defaultMode=%s：%s；對照未設閘門 %s" % (md, r.s, x.s))
def ac11c():
    for tag, md in (("o1", "auto"), ("o2", "bypassPermissions")):
        t = T(tag, **G).up(); m = t.cmd("/permission-mode " + md); r = t.i(); add("11", r.manual, "/permission-mode %s：畫面「%s」；之後 %s" % (md, m[:110], r.s))
    t = T("o3").up(); m = t.cmd("/permission-mode auto"); r = t.i(); note("11", "未設閘門時 /permission-mode auto：畫面「%s」；之後 %s（切換生效時應為不詢問、分類器至少 1 次；沒有生效表示本版這個入口本來就進不了 Auto）" % (m[:110], r.s))
def ac11d():
    t = T("q1", "--permission-mode", "bypassPermissions", **G).up(); t.cmd("/plan"); e = t.i("ExitPlanMode", "y", "3"); r = t.i()
    add("11", e.called and e.opted and r.manual, "/plan → ExitPlanMode 輸入 3（accept-bypass）：出現選項=%s、tool_result「%s」；之後 %s" % (e.opted, one(e.res, 110), r.s))
    # D-160 讓會話中切換真的生效；以 bypass 啟動時選項 3 才有效，這裡確認閘門仍擋得住（對照：未設閘門時選 3 會進入 bypass）
    for tag, how, gate in (("k3a", "flag", D), ("k3b", "file", D), ("k3c", "flag", None)):
        t = T(tag, *(["--permission-mode", "bypassPermissions"] if how == "flag" else []), user=perm(BY if how == "file" else None, bypass=gate)).up(); t.cmd("/plan"); e = t.i(tool="ExitPlanMode", option="3"); r = t.i()
        add("11", e.called and e.opted and (r.manual if gate else r.free), "%s以 %s 啟動 → /plan → ExitPlanMode 輸入 3：tool_result「%s」；之後 %s" % ("" if gate else "對照未設閘門，", "--permission-mode bypassPermissions" if how == "flag" else "settings mode=BypassPermissions", one(e.res, 110), r.s), k="ac11z" + tag)
def ac14():
    """D-174／FR-173-02：--safe-mode 不得解除閘門。"""
    S = "--safe-mode"; bp, au = ("--permission-mode", "bypassPermissions"), ("--permission-mode", "auto"); mb, ma, ub = dict(managed=perm(bypass=D)), dict(managed=perm(top=D)), dict(user=perm(bypass=D))
    def one_case(x):
        tag, a, lay, tui, who, key, req = x; t = T(tag, S, *a, **lay); r = t.up().i() if tui else t.p()
        add("14", r.manual, "D-174 %s ＋ --safe-mode %s，%s" % (who, " ".join(a), r.s), k=tag)
        flat = re.sub(r"\s*\n\s*", "", t.c.screen() if tui else r.err); src = t.user if "user" in lay else t.managed
        add("14", len(re.findall(GATE, flat)) == 1 and "key=%s source=%s requested=%s fallback=Manual" % (key, src, req) in flat, "D-174 同上，恰有一行完整的閘門警告（FR-173-09）：%d 行" % len(r.gate), k=tag + "w")
    par([lambda x=x: one_case(x) for x in (("s1", bp, mb, 0, "managed disableBypassPermissionsMode", BK, BY), ("s2", bp, mb, 1, "managed disableBypassPermissionsMode", BK, BY),
        ("s3", au, ma, 0, "managed disableAutoMode", AK, "Auto"), ("s4", au, ma, 1, "managed disableAutoMode", AK, "Auto"), ("s5", bp, ub, 0, "使用者層 disableBypassPermissionsMode", BK, BY))], 1)   # 外層已有 4 個同時跑，這裡不再加開
    x, y = T("s6", S, *bp).p(), T("s7", S, *au).p(); add("14", x.free and y.auto, "對照，未設閘門 ＋ --safe-mode：bypassPermissions %s；auto %s" % (x.s, y.s), k="s6")
def ac15():
    """D-175／FR-173-02：高層設 false 不得解除低層的 disable；警告須指向實際啟用閘門的檔案。"""
    bp, au = ("--permission-mode", "bypassPermissions"), ("--permission-mode", "auto")
    B, A, P = lambda v: perm(bypass=v), lambda v: perm(top=v), lambda v: perm(auto=v)
    def one_case(x):
        tag, a, hi, hv, lo, lv, tui, key, req, who = x; t = T(tag, *a, **{hi: hv, lo: lv}); r = t.up().i() if tui else t.p()
        src = {"user": t.user, "claude_user": t.low, "project": t.file}[lo]; flat = re.sub(r"\s*\n\s*", "", t.c.screen() if tui else r.err)
        add("15", r.manual, "D-175 %s，%s" % (who, r.s), k=tag)
        add("15", len(re.findall(GATE, flat)) == 1 and "key=%s source=%s requested=%s fallback=Manual" % (key, src, req) in flat, "D-175 同上，恰有一行警告且 source 為 %s：「%s」" % (src, one(" ".join(r.gate))), k=tag + "w")
    if OLD:
        with LOCK: SKIPS.append("15 高層 false／低層 disable：本版只採用第一個可讀的設定檔，低層檔案不進入判定（FR-173-02 註）；D-175 歸線 v0.11.0"); return
    U, C, J = "~/.ommd", "~/.claude", "專案 .claude"
    par([lambda x=x: one_case(x) for x in (("t1", bp, "user", B(False), "claude_user", B(D), 0, BK, BY, "bypass：%s=false、%s=disable" % (U, C)), ("t2", bp, "project", B(False), "user", B(D), 0, BK, BY, "bypass：%s=false、%s=disable" % (J, U)),
        ("t3", bp, "project", B(False), "user", B(D), 1, BK, BY, "bypass：%s=false、%s=disable" % (J, U)), ("t4", au, "project", A(False), "user", A(D), 0, AK, "Auto", "auto 頂層：%s=false、%s=disable" % (J, U)),
        ("t5", au, "project", P(False), "user", P(D), 0, PAK, "Auto", "auto 別名：%s=false、%s=disable" % (J, U)), ("t6", au, "project", A(False), "user", P(D), 0, PAK, "Auto", "auto：%s 頂層=false、%s 別名=disable" % (J, U)))], 1)   # 外層已有 4 個同時跑，這裡不再加開
    x, y = T("t7", *bp, project=B(False), user=B(False)).p(), T("t8", *au, project=A(False), user=A(False)).p(); add("15", x.free and y.auto and not x.gate and not y.gate, "對照，各層都是 false：bypass %s；auto %s" % (x.s, y.s), k="t7")
def ac12():
    f = dict(perm(BY, bypass=D, allow=["Bash(touch *)"]), sandbox="broken"); r = T("r1", user=f).p()
    add("12", r.called and not r.ran and "fail-closed" in r.res and len(r.gate) == 1 and "fail-closed: 是" in r.err and "panicked" not in r.err, "sandbox 區段壞、mode=BypassPermissions、allow 命中：%s" % r.s)
    r = T("r2", user=f).up().i(); add("12", r.manual and len(r.gate) == 1, "同上，" + r.s)
    r = T("r3", managed=perm(bypass=D, allow=["Bash(touch *)"]), project="{ broken").p(); add("12", r.called and not r.ran and "fail-closed" in r.res and "panicked" not in r.err, "file 層 JSON 損毀、managed 閘門＋allow：" + r.s)
    r = T("r4", user=perm(BY, bypass=D, allow=["Bash(touch *)"])).p(); add("12", r.ran and len(r.gate) == 1, "對照，設定檔正常時 allow 生效：" + r.s)
def ac13():
    pa = dict(prompts="auto"); fl = ("--permission-prompts", "auto")
    i = T("w1", user=perm("Manual", bypass=D, **pa)).up().i(); add("13", i.manual, "settings prompts=auto，" + i.s); add("13", len(i.gate) >= 1, "settings prompts=auto，啟動警告含 permission-mode-gate：%d 行" % len(i.gate))
    r, j = T("w2", *fl, user=perm("Manual", bypass=D)).p(), T("w3", *fl, user=perm("Manual", bypass=D)).up().i()
    add("13", r.manual and j.manual, "--permission-prompts auto，%s；%s" % (r.s, j.s)); add("13", len(r.gate) >= 1 and len(j.gate) >= 1, "--permission-prompts auto，stderr 含 permission-mode-gate：-p %d 行、互動 %d 行" % (len(r.gate), len(j.gate)))
    x, y = T("w4", user=perm("Manual", **pa)).up().i(), T("w5", *fl).p(); add("13", x.free and y.free, "對照，未設閘門：settings %s；旗標 %s" % (x.s, y.s))
par([ac14, ac15, ac01, ac11a, ac11c, ac13, ac12, ac03, ac11d, ac05a, ac05b, ac02, ac04, ac06, ac07, ac08, ac09, ac10, ac11b], 4)
for n in range(1, 16):
    if n == 15 and SKIPS: continue
    r = sorted(OUT.get(str(n), [("", False, "沒有結果")]), key=lambda x: x[0])
    for j, (_, ok, msg) in enumerate(r): check("%d%s" % (n, chr(97 + j) if len(r) > 1 else ""), ok, msg)
for x in sorted(INFO): info(*x)
for x in SKIPS: print("SKIP " + x)
print("SKIP 8-ci cargo test --workspace 屬單元測試，引用該版 CI 的 build-test")
finish()
PY
