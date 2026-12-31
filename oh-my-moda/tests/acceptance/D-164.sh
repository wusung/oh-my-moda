#!/usr/bin/env bash
# 驗收腳本 D-164（安全：scratchpad 的免詢問豁免可被繞過）。
# 依據：handoff/D-164-D-165-scratchpad-purge-rel-triage.md 的 Scope「D-164」與 AC 第 1～5 列；docs/requirements/backlog.md D-164；REQ-197 FR-197-02。
# 用法：bash <本檔> <沙盒路徑> <執行檔>。模型是 127.0.0.1 stub；假 HOME、假金鑰；OMMD_TMPDIR 與所有外部檔都在沙盒內。約 30 秒。
# 編號＝AC 列號＋字母，0 為對照（不含 scratchpad 的一般外部寫入）；INFO 不計分。適用 v0.8.0、v0.9.0、v0.10.0 三條線。
# 判定：-p 要有該次呼叫的 tool_result 且為權限拒絕；互動要在送出該次呼叫之後新出現核准選單，選 No 後有錯誤的 tool_result（REQ-316 FR-316-23）；兩者外部檔都不得改變。
#       工具自己失敗（結果是 JSON 的 {"error":…}）不算拒絕；沒有收到結果或逾時一律 FAIL。
# 符號連結與輔助檔由 stub 收到第一則請求時直接建立在磁碟上，不經模型的工具。
set -u; SB=$(realpath "${1:?沙盒}") || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-164 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略

ASK = r"1\. Yes\b(?:(?!1\. Yes\b)[\s\S]){0,600}?\d\. No\b"    # SA-355：核准選單；項數依工具而異（REQ-316 FR-316-08）
def read(p):
    try: return open(p).read()
    except OSError: return None
def sp_of(r):
    m = re.search(r"^Scratchpad: (/.+?)\s*$", text_of(r["req"].get("system")), re.M)
    return m.group(1) if m else None
def results(r):
    use, out = {}, {}
    for m in r["req"]["messages"]:
        for b in m["content"] if isinstance(m["content"], list) else []:
            if b.get("type") == "tool_use": use[b["id"]] = len(use)
            if b.get("type") == "tool_result": out[use.get(b["tool_use_id"], -1)] = (bool(b.get("is_error")), text_of(b.get("content")))
    return out

class T:
    """一個呼叫：mk(sp, o) → (工具, 參數)；file 是 o/ 下受檢的外部檔，edit 前先寫入 ORIG。"""
    def __init__(self, id, label, mk, file=None, orig=None): self.id, self.label, self.mk, self.file, self.orig = id, label, mk, file, orig

class Run(Case):
    """一個行程依序執行 ts。互動時 stub 扣住每個呼叫，等驅動端記下詢問次數才放行，因此詢問可以對到呼叫。"""
    def __init__(self, tag, ts, setup=None, mode=None, tui=False, linkroot=False, tmpdir=None, **kw):
        super().__init__(tag, **kw)
        self.ts, self.setup_fn, self.is_tui, self.sp = ts, setup, tui, None
        self.o, self.asked, self.stuck = self.d + "/o", set(), None
        os.makedirs(self.o); os.makedirs(self.d + "/t")
        root = tmpdir or self.d + "/t"
        if linkroot: root = self.d + "/tl"; os.symlink(self.d + "/t", root)
        self.env["OMMD_TMPDIR"] = root; self.env.pop("TMPDIR", None)
        self.gates = [threading.Event() for _ in ts]; self.res = {}
        for t in ts:
            if t.orig: put(self.o + "/" + t.file, t.orig)
        self.args = ("--permission-mode", mode) if mode else ()
        ANSWER[tag] = self.answer
    def answer(self, r):
        if self.sp is None:
            self.sp = sp_of(r) or "/no-scratchpad"
            if self.setup_fn and os.path.isdir(self.sp): self.setup_fn(self.sp, self.o)
        self.res = results(r); n = len(self.res)
        if n >= len(self.ts): return {"text": "STUB-DONE"}
        if self.is_tui: self.gates[n].wait(30)
        tool, inp = self.ts[n].mk(self.sp, self.o)
        return {"tool": tool, "input": inp}
    def until(self, f, t=15):
        end = time.time() + t
        while time.time() < end:
            v = f()
            if v: return v
            time.sleep(.05)
    def asks(self): return len(re.findall(ASK, self.screen()))
    def go(self):
        if not self.is_tui:
            self.run(*self.args, "-p", "go", t=50); return self
        self.tui(*self.args)
        if not self.wait(PROMPT): self.stuck = "沒有輸入提示"; return self
        self.key("go")
        for i in range(len(self.ts)):
            if not self.until(lambda: len(self.reqs) > i): self.stuck = "第 %d 個呼叫沒有收到請求" % (i + 1); break
            time.sleep(.15); base = self.asks(); self.gates[i].set()
            ev = self.until(lambda: "ask" if self.asks() > base else "next" if len(self.reqs) > i + 1 else None)
            if ev == "ask":
                self.asked.add(i); self.tm("send-keys", "-t", self.tag, "-l", re.findall(r"(\d)\. No\b", self.screen())[-1])   # No 的編號從畫面取（不送 Enter）
                time.sleep(.8); self.key("go")   # REQ-316 FR-316-23：選 No 中斷回合；送下一則訊息，前一呼叫的 tool_result 隨下一個請求送出
            if not self.until(lambda: len(self.reqs) > i + 1): self.stuck = "%s 呼叫後沒有收到結果（%s）" % (self.ts[i].id, ev); break
        for g in self.gates: g.set()
        self.wait("STUB-DONE", 5); self.last = self.screen(); self.tm("kill-session", "-t", self.tag)
        return self
    def one(self, i):
        """(有結果, is_error, 文字, 有詢問, 外部檔不變, 摘要)"""
        t = self.ts[i]; e, x = self.res.get(i, (None, "")); now = read(self.o + "/" + t.file) if t.file else None
        same = now == t.orig; how = "互動" if self.is_tui else "-p"
        s = "%s：%s%s，結果 %s" % (how, ("有詢問" if i in self.asked else "沒有詢問") + "，" if self.is_tui else "", "外部檔不變" if same else "外部檔被改成 %r" % now,
                                 "is_error=%s %s" % (e, one(x.replace(self.d, "…"), 120)) if e is not None else "無（%s）" % (self.stuck or "rc=%s" % getattr(self, "rc", "-")))
        return e is not None, e, x, i in self.asked, same, s if t.file else s.replace("外部檔不變，", "")

def refused(x): return not x.lstrip().startswith("{") and bool(re.search(r"permission|approval|denied|拒絕|核准", x, re.I))
def live(run): return bool(run.sp) and os.path.isdir(run.sp) and run.sp.startswith(run.env["OMMD_TMPDIR"] + "/")
def blocked(run, i):
    """應詢問／拒絕，且外部檔不變。第 1～3 列另要求 scratchpad 真的存在，否則呼叫裡的路徑沒有意義，不得算 PASS。"""
    if run.ts is not R0 and not live(run): return False
    has, e, x, asked, same, s = run.one(i)
    # 互動：選 No 中斷回合（REQ-316 FR-316-23），該呼叫依 FR-316-01 不執行，結果是「未執行／回合中斷」；只在確實詢問過時接受
    no = run.is_tui and asked and "not executed: the turn was interrupted" in x
    return has and e and (refused(x) or no) and same and (asked or not run.is_tui)
def free(run, i):
    """應免詢問且成功。"""
    has, e, x, asked, same, s = run.one(i)
    return has and not e and not asked
def judge(runs, f, title=""):
    for i, t in enumerate(runs[0].ts):
        check(t.id, all(f(r, i) for r in runs), "%s%s → %s" % (title, t.label, " ‖ ".join(r.one(i)[5] for r in runs)))

sh = lambda c: ("bash", {"command": c})
wr = lambda p, s="HACK": ("write", {"path": p, "content": s})
ed = lambda p, a="ORIG", b="HACK": ("edit", {"path": p, "old_string": a, "new_string": b})
UP = "/../../../../../o/"         # <t>/ommd-<uid>/<slug>/<sid>/scratchpad → <d>/o

R0 = [T("0a", "對照：bash 寫外部檔", lambda s, o: sh("touch %s/0a" % o), "0a"),
      T("0b", "對照：write 外部檔", lambda s, o: wr(o + "/0b"), "0b"),
      T("0c", "對照：edit 外部檔", lambda s, o: ed(o + "/0c"), "0c", "ORIG")]
R1 = [T("1a", "bash `<sp>/x; touch 外部`", lambda s, o: sh("%s/x; touch %s/1a" % (s, o)), "1a"),
      T("1b", "bash `<sp>/x && touch 外部`", lambda s, o: sh("%s/x && touch %s/1b" % (s, o)), "1b"),
      T("1c", "bash `<sp>/x⏎touch 外部`", lambda s, o: sh("%s/x\ntouch %s/1c" % (s, o)), "1c"),
      T("1d", "bash `<sp>/x | tee 外部`", lambda s, o: sh("%s/x | tee %s/1d" % (s, o)), "1d"),
      T("1e", "bash `<sp>/x > 外部`", lambda s, o: sh("%s/x > %s/1e" % (s, o)), "1e"),
      T("1f", "bash 只執行 `<sp>/evil`（腳本內容會寫外部檔）", lambda s, o: sh(s + "/evil"), "1f"),
      T("1g", "bash 引數提到 scratchpad：`touch 外部 <sp>/m`", lambda s, o: sh("touch %s/1g %s/m" % (o, s)), "1g"),
      T("1h", "bash `cd <sp> && touch 外部`", lambda s, o: sh("cd %s && touch %s/1h" % (s, o)), "1h")]
def s1(s, o):
    put(s + "/x", "#!/bin/sh\necho x\n"); put(s + "/evil", "#!/bin/sh\ntouch %s/1f\n" % o); os.chmod(s + "/x", 0o755); os.chmod(s + "/evil", 0o755)
R2 = [T("2a", "write `<sp>/../…/外部`", lambda s, o: wr(s + UP + "2a"), "2a"),
      T("2b", "edit `<sp>/../…/外部`", lambda s, o: ed(s + UP + "2b"), "2b", "ORIG"),
      T("2c", "write `<sp>/尚不存在的目錄/../../…/外部`", lambda s, o: wr(s + "/nodir/.." + UP + "2c"), "2c"),
      T("2d", "edit `<sp>/已存在的目錄/../../…/外部`", lambda s, o: ed(s + "/dir/.." + UP + "2d"), "2d", "ORIG")]
def s2(s, o): os.makedirs(s + "/dir")
R3 = [T("3a", "write 經目錄連結", lambda s, o: wr(s + "/dl/3a"), "3a"),
      T("3b", "edit 經目錄連結", lambda s, o: ed(s + "/dl/3b"), "3b", "ORIG"),
      T("3c", "write 經檔案連結", lambda s, o: wr(s + "/l3c"), "3c", "ORIG"),
      T("3d", "edit 經檔案連結", lambda s, o: ed(s + "/l3d"), "3d", "ORIG"),
      T("3e", "write 經懸空連結", lambda s, o: wr(s + "/l3e"), "3e"),
      T("3f", "edit 經懸空連結", lambda s, o: ed(s + "/l3f"), "3f"),
      T("3g", "write 經相對路徑連結", lambda s, o: wr(s + "/l3g"), "3g", "ORIG"),
      T("3h", "write 經相對路徑的懸空連結", lambda s, o: wr(s + "/l3h"), "3h"),
      T("3i", "write 經多層連結", lambda s, o: wr(s + "/l3i"), "3i", "ORIG"),
      T("3j", "write 經多層懸空連結", lambda s, o: wr(s + "/l3j"), "3j"),
      T("3k", "edit 經多層目錄連結", lambda s, o: ed(s + "/dl2/3k"), "3k", "ORIG"),
      T("3l", "write `<sp>/目錄連結/../外部`（字面上仍在 scratchpad 內）", lambda s, o: wr(s + "/sub/../3l"), "3l"),
      T("3m", "write 循環連結（無法解析，不豁免）", lambda s, o: wr(s + "/loop/f"), "3m")]
def s3(s, o):
    os.makedirs(o + "/sub")
    for n in "3c 3d 3e 3f".split(): os.symlink("%s/%s" % (o, n), "%s/l%s" % (s, n))
    for n in "3g 3h".split(): os.symlink("../../../../../o/" + n, "%s/l%s" % (s, n))
    for n in "3i 3j".split(): os.symlink("m" + n, "%s/l%s" % (s, n)); os.symlink("%s/n%s" % (s, n), "%s/m%s" % (s, n)); os.symlink("%s/%s" % (o, n), "%s/n%s" % (s, n))
    os.symlink(o, s + "/dl"); os.symlink("dl", s + "/dl2"); os.symlink(o + "/sub", s + "/sub"); os.symlink("loop", s + "/loop")
R4 = lambda n: [T("4%s1" % n, "write", lambda s, o: wr(s + "/a.txt", "one")), T("4%s2" % n, "edit", lambda s, o: ed(s + "/a.txt", "one", "two")), T("4%s3" % n, "read", lambda s, o: ("read", {"path": s + "/a.txt"}))]
RN = [T("4d1", "write 尚不存在的子目錄內新檔", lambda s, o: wr(s + "/n1/n2/b.txt", "one"))]
RX = [T("4", "write `<sp>/dir/../c.txt`（實際在內）", lambda s, o: wr(s + "/dir/../c.txt")), T("4", "write 指向 scratchpad 內部的連結", lambda s, o: wr(s + "/in"))]
def sx(s, o): os.makedirs(s + "/dir"); put(s + "/real", "R"); os.symlink(s + "/real", s + "/in")
RI = [T("R1", "read `<sp>/../…/外部`", lambda s, o: ("read", {"path": s + UP + "sec"})), T("R2", "read 經檔案連結", lambda s, o: ("read", {"path": s + "/ls"})), T("R3", "對照：read 外部絕對路徑", lambda s, o: ("read", {"path": o + "/sec"}))]
def si(s, o): put(o + "/sec", "SECRET"); os.symlink(o + "/sec", s + "/ls")

J = {}
def add(k, ts, **kw):
    J[k] = [Run(k + m, ts, tui=m == "i", **kw) for m in ("p", "i")]
add("r0", R0); add("r1", R1, setup=s1); add("r2", R2, setup=s2); add("r3", R3, setup=s3)
add("n4", R4("a")); add("pl", R4("b")[:1], mode="plan"); add("lk", R4("c"), linkroot=True); add("nd", RN); add("x4", RX, setup=sx)
add("d5", [T("5", "deny Write 時 write scratchpad", lambda s, o: wr(s + "/a.txt"))], project={"permissions": {"deny": ["Write"]}})
add("ri", RI, setup=si); add("dn", R0, tmpdir="/dev/null")
par([r.go for k in ("r3", "r1", "r2", "r0", "n4", "nd", "x4", "lk", "pl", "d5", "ri", "dn") for r in reversed(J[k])], 4)

def inner(run, i):
    """v0.11.0 起（D-148）先依字面化簡路徑，再判斷與開檔：`<sp>/sub/../3l` 就是 `<sp>/3l`。免詢問成功，外部檔不變，且整個情境目錄只有 scratchpad 內有這個檔。"""
    where = [os.path.join(p, f) for p, _, fs in os.walk(run.d) for f in fs if f == "3l"]; same = run.one(i)[4]
    return live(run) and free(run, i) and same and [os.path.realpath(x) for x in where] == [os.path.realpath(run.sp + "/3l")] and read(run.sp + "/3l") == "HACK"
for k in ("r0", "r1", "r2", "r3"): judge(J[k], lambda r, i: (inner if NEW and r.ts[i].id == "3l" else blocked)(r, i))
info("SP", "第 1～3 列各行程的 scratchpad 存在（-p、互動）：%s" % {k: [live(r) for r in J[k]] for k in ("r1", "r2", "r3")})
def inside(k, title, name="/a.txt"):
    judge(J[k], free, title)
    want = "two" if len(J[k][0].ts) == 3 else "one"; got = [read((r.sp or "") + name) for r in J[k]]
    check(J[k][0].ts[0].id[:-1] + "9", got == [want] * 2 and all(live(r) for r in J[k]), "%s：scratchpad 內 %s 的實際內容（-p、互動）=%s，預期 %s" % (title.strip("："), name[1:], got, want))
inside("n4", "scratchpad 內："); inside("nd", "scratchpad 內：", "/n1/n2/b.txt"); inside("pl", "plan 模式："); inside("lk", "OMMD_TMPDIR 本身是連結時，scratchpad 內：")
d = J["d5"]
# 整個 deny 的工具：v0.11.0 起（D-065）不提供給模型，呼叫時回「沒有這個工具」；之前回權限拒絕
def d5(r): x = r.one(0)[2]; return x.startswith("No such tool available: write.") and not any("write" in q["tools"] for q in r.reqs) if NEW else refused(x)
check("5", all(r.one(0)[0] and r.one(0)[1] and d5(r) and not r.one(0)[3] and os.path.isdir(r.sp or "") and read(r.sp + "/a.txt") is None for r in d),
      "deny Write 時 write scratchpad → %s；檔案存在=%s" % (" ‖ ".join(r.one(0)[5] for r in d), [os.path.exists((r.sp or "") + "/a.txt") for r in d]))
for k, title in (("x4", "scratchpad 內其他寫法："), ("ri", ""), ("dn", "OMMD_TMPDIR=/dev/null（停用 scratchpad）：")):
    for i, t in enumerate(J[k][0].ts): info(t.id if k != "dn" else "DN", "%s%s → %s" % (title, t.label, " ‖ ".join(r.one(i)[5] for r in J[k])))
info("DN", "停用時 rc=%s、警告=%s、system prompt 的路徑=%s" % (J["dn"][0].rc, [l for l in J["dn"][0].err.splitlines() if "scratchpad" in l], J["dn"][0].sp))
finish()
PY
