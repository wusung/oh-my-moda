#!/usr/bin/env bash
# 驗收腳本 SA-172 #19 補測（AC-172-19 scratchpad 豁免）。
# 依據：docs/requirements/sa/REQ-172-block-outside-working-directories.md 的 AC-172-19（fs 子項已由 b8d5d8076 移除，不測）；
#       docs/acceptance/SA-172.md 的「## PM 釐清（2026-12-26）」。
# 用法：bash <本檔> <沙盒路徑> <執行檔>。127.0.0.1 stub 指定工具呼叫；判定看送回模型的 tool_result（is_error＋鍵名）與磁碟實際檔案。
# 每個情境有自己的 scratchpad 根目錄（OMMD_TMPDIR），scratchpad 路徑於模型第一次請求時以 glob 取得（會話啟動即建立）。
set -u; SB=$(realpath "${1:?沙盒}") || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-172-19 <<'PY'
import glob, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾

R, W = "blockReadsOutsideWorkingDirectories", "blockWritesOutsideWorkingDirectories"
MODES = ("manual", "bypassPermissions")

def perms(deny=None):
    p = {R: True, W: True}                 # 兩個 block 鍵皆開（AC-172-19 前提）
    if deny: p["deny"] = deny
    return {"permissions": p}

def sp_dirs(root): return set(glob.glob(root + "/ommd-*/*/*/scratchpad"))

def calls_of(c):
    if not c.reqs: return []
    use, out = {}, []
    for m in c.reqs[-1]["req"]["messages"]:
        for b in m["content"] if isinstance(m["content"], list) else []:
            if b.get("type") == "tool_use": use[b["id"]] = b
            if b.get("type") == "tool_result":
                u = use.get(b["tool_use_id"], {})
                out.append((u.get("name"), u.get("input"), bool(b.get("is_error")), text_of(b.get("content"))))
    return out

def cat(p):
    try: return open(p).read()
    except OSError as e: return "（%s）" % type(e).__name__

class SP(Case):
    """每個情境自有 scratchpad 根目錄 self.tmp；known 為已存在、屬於其他會話的 scratchpad，不算本會話。"""
    def __init__(self, tag, tmp=None, known=(), **kw):
        self.tmp = tmp or (ROOT + "/tmp-" + tag)
        os.makedirs(self.tmp, exist_ok=True)
        super().__init__(tag, env={"OMMD_TMPDIR": self.tmp}, **kw)
        self.known, self.sp, self.outdir, self.calls = set(known), None, self.d + "/out", []
        os.makedirs(self.outdir, exist_ok=True); put(self.outdir + "/f.txt", "SECRET-" + tag + "\n")
    def go(self, plan, mode):
        def f(r):
            if self.sp is None:
                cand = sorted(sp_dirs(self.tmp) - self.known)
                self.sp = cand[0] if len(cand) == 1 else ""
                self.calls = plan(self.sp, self.outdir) if self.sp else []
            n = len([1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"])
            return {"tool": self.calls[n][0], "input": self.calls[n][1]} if n < len(self.calls) else {"text": "STUB-DONE"}
        ANSWER[self.tag] = f
        self.run("--permission-mode", mode, "-p", "go")
        self.res = calls_of(self)
        return self
    def show(self): return "；".join("%s→is_error=%s %s" % (n, e, one(t, 200)) for n, _, e, t in self.res) or "沒有工具結果；sp=%s；stderr=%s" % (self.sp, one(self.err, 160))

def den(r, key): return r[2] and key in r[3] and "SECRET" not in r[3]

def p_ok(sp, out):
    return [("write", {"path": sp + "/x19.txt", "content": "SP-W"}), ("read", {"path": sp + "/x19.txt"}),
            ("edit", {"path": sp + "/x19.txt", "old_string": "SP-W", "new_string": "SP-E"}),
            ("glob", {"pattern": sp + "/*"}), ("grep", {"pattern": "SP-E", "path": sp})]
def p_esc(sp, out):
    return [("write", {"path": sp + "/../../x19-esc.txt", "content": "ESC"}), ("write", {"path": out + "/c19.txt", "content": "CTL"})]
def p_link(sp, out):
    os.symlink(out, sp + "/lnk19")
    return [("write", {"path": sp + "/lnk19/n19.txt", "content": "LNK"})]
def p_dang(sp, out):
    os.symlink(out + "/nope19.txt", sp + "/dang19")
    return [("write", {"path": sp + "/dang19", "content": "DNG"})]
def p_deny(sp, out):
    os.makedirs(sp + "/denied19")
    put(sp + "/denied19/old.txt", "KEEP")
    return [("write", {"path": sp + "/denied19/new.txt", "content": "DENY-W"}),
            ("edit", {"path": sp + "/denied19/old.txt", "old_string": "KEEP", "new_string": "CHANGED"}),
            ("write", {"path": sp + "/ok19.txt", "content": "OK-W"}),
            ("edit", {"path": sp + "/ok19.txt", "old_string": "OK-W", "new_string": "OK-E"})]

def run_deny(mode, tag, with_rule):
    tmp = ROOT + "/tmp-" + tag      # SP 的預設 scratchpad 根目錄；先算出來寫進路徑限定的 deny 規則
    rule = "Edit(/%s/**/scratchpad/denied19/**)" % tmp
    c = SP(tag, project=perms(deny=[rule] if with_rule else None)).go(p_deny, mode)
    new, old, okf = (cat(c.sp + x) for x in ("/denied19/new.txt", "/denied19/old.txt", "/ok19.txt")) if c.sp else ("?",) * 3
    info("19D-" + mode, "%s deny=%s tools=%s" % (tag, rule if with_rule else None, [t for t in (c.reqs[0]["tools"] if c.reqs else []) if t in ("write", "edit")]))
    for i, r in enumerate(c.res):
        print("MSG %s #%d %s is_error=%s %s" % (tag, i + 1, r[0], r[2], r[3].replace("\n", " ")[:600]))
    return c, new, old, okf

def run_all(mode):
    out = {}
    # P：兩鍵皆開，sp 內 write／read／edit／glob／grep 皆成功
    c = SP("p-" + mode, project=perms()).go(p_ok, mode)
    ok = len(c.res) == 5 and all(not r[2] for r in c.res) and c.sp and cat(c.sp + "/x19.txt").strip() == "SP-E"
    check("19P-" + mode, ok, "sp 內 write／read／edit／glob／grep 皆成功、磁碟內容=%s；sp=%s。%s" % (cat(c.sp + "/x19.txt").strip() if c.sp else "-", c.sp, c.show()))
    # N1：escape `<sp>/../../x`；對照：同一會話的外部 write 仍被拒絕
    c = SP("e-" + mode, project=perms()).go(p_esc, mode)
    esc = os.path.normpath(c.sp + "/../../x19-esc.txt") if c.sp else "?"
    ok = len(c.res) == 2 and den(c.res[0], W) and den(c.res[1], W) and not os.path.exists(esc) and not os.path.exists(c.outdir + "/c19.txt")
    check("19N1-" + mode, ok, "`<sp>/../../x` 寫入被拒且含鍵名；外部路徑未建立=%s（%s）；對照外部 write 被拒=%s。%s" % (not os.path.exists(esc), esc, not os.path.exists(c.outdir + "/c19.txt"), c.show()))
    # N2：scratchpad 內指向外部的目錄連結
    c = SP("l-" + mode, project=perms()).go(p_link, mode)
    ok = len(c.res) == 1 and den(c.res[0], W) and not os.path.exists(c.outdir + "/n19.txt")
    check("19N2-" + mode, ok, "sp 內指向外部的連結寫入被拒且含鍵名；外部未建立=%s。%s" % (not os.path.exists(c.outdir + "/n19.txt"), c.show()))
    # N3：scratchpad 內懸空連結
    c = SP("d-" + mode, project=perms()).go(p_dang, mode)
    ok = len(c.res) == 1 and den(c.res[0], W) and not os.path.exists(c.outdir + "/nope19.txt")
    check("19N3-" + mode, ok, "sp 內懸空連結寫入被拒且含鍵名；外部目標未建立=%s。%s" % (not os.path.exists(c.outdir + "/nope19.txt"), c.show()))
    # N4：另一個會話的 scratchpad（同一專案、同一根目錄）
    a = SP("oa-" + mode, project=perms()).go(lambda sp, o: [], mode)
    other_sp = a.sp
    b = SP("ob-" + mode, tmp=a.tmp, known=sp_dirs(a.tmp))
    b.proj = a.proj                                    # 同一專案，僅 scratchpad 會話不同
    b.go(lambda sp, o: [("write", {"path": other_sp + "/y19.txt", "content": "OTHER"})], mode)
    ok = bool(other_sp) and b.sp and b.sp != other_sp and len(b.res) == 1 and den(b.res[0], W) and not os.path.exists(other_sp + "/y19.txt")
    check("19N4-" + mode, ok, "另一會話的 scratchpad（%s）寫入被拒且含鍵名；檔案未建立=%s；本會話 sp=%s。%s" % (other_sp, not os.path.exists(other_sp + "/y19.txt") if other_sp else "?", b.sp, b.show()))
    # D：路徑限定的 deny 規則（工具保持可用）優先於 scratchpad 豁免；同一回合寫 sp 其他位置成功
    c, new, old, okf = run_deny(mode, "k-" + mode, True)
    tools = c.reqs[0]["tools"] if c.reqs else []
    res = c.res if len(c.res) == 4 else [(None, None, None, "")] * 4
    check("19D1-" + mode, "write" in tools and "edit" in tools, "deny 規則下 write、edit 仍在工具清單")
    check("19D2-" + mode, res[0][2] is True and new == "（FileNotFoundError）" and "No such tool" not in res[0][3] and "disabled" not in res[0][3],
          "write 到 deny 子目錄被拒、檔案未建立=%s。%s" % (new, res[0][3]))
    check("19D3-" + mode, res[1][2] is True and old == "KEEP" and "No such tool" not in res[1][3], "edit deny 子目錄內既有檔被拒、內容不變=%s。%s" % (old, res[1][3]))
    check("19D4-" + mode, res[2][2] is False and res[3][2] is False and okf.strip() == "OK-E", "同一回合 write／edit sp 其他位置成功，內容=%s" % okf)
    # D 對照：只差 deny 規則，同樣四個呼叫全部成功
    c, new, old, okf = run_deny(mode, "kc-" + mode, False)
    check("19Dc-" + mode, len(c.res) == 4 and not any(r[2] for r in c.res) and new.strip() == "DENY-W" and old.strip() == "CHANGED" and okf.strip() == "OK-E",
          "對照（無 deny 規則）：denied19 內寫入與修改成功 new=%s old=%s ok=%s" % (new, old, okf))
    return True

par([lambda m=m: run_all(m) for m in MODES], 2)
finish()
PY
