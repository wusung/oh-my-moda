#!/usr/bin/env bash
# 驗收腳本 D-180（安全：核准提示不得被終端控制字元、換行、自動換行偽裝）。
# 依據：handoff/V0100RC6-D-180-accept-qa.md 的 #1～#9；docs/requirements/backlog.md D-180。
# 用法：bash <本檔> <沙盒路徑> <執行檔>。模型是 127.0.0.1 stub；假 HOME、假金鑰、OMMD_TMPDIR=/dev/null；purge 只在沙盒的假 HOME 執行。約 1～2 分鐘。
# 判定用兩種資料：tmux pipe-pane 收到的原始輸出（ommd 實際送到終端的位元組），以及 capture-pane 的實際畫面列。
# 編號＝驗收項目＋字母；INFO 不計分。送答案前先等選單畫出（「❯ 1. Yes」可見）。
# SA-355 M12（2026-12-26）：核准詢問改為 Yes／No 選單。標題＝工具名稱（Bash command 等）、內容縮排 4 格、原因列縮排 1 格、問題＝Do you want to proceed?。
#   答案以數字鍵送出（y→1＝Yes、n→2＝No），不送 Enter；No 會中斷回合，故拒絕時每個命令各開一個會話，並確認 3 秒內沒有新請求。
# 沒有 D-180 的版本（v0.10.0-rc.5 以前、v0.8.0、v0.9.0）會 FAIL，屬預期。
set -u; SB=$(realpath "${1:?沙盒}") || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-180 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

FORGED = "Permission required for: Execute bash command: ls -la"   # 偽造的舊標頭（內容中出現時不得成為標題）
FORGED_Q = "Do you want to proceed?"                              # 偽造的問題（內容中出現時不得成為問題）
SHOWCUR, HIDECUR = "\x1b[?25h", "\x1b[?25l"
ERASE, ERASE_V = "\x1b[2K\x1b[1A\x1b[2K\r", r"\x1b[2K\x1b[1A\x1b[2K\x0d"
TAIL = " Manual mode: per-call approval required"                 # 原因列（縮排 1 格，不屬於內容）
TITLE = re.compile(r"\r\n(?:Bash command|Create file|Overwrite file|Edit file|Read file|Fetch|Tool use)\r\n    ")   # 標題列之後的內容（縮排 4 格）
END = re.compile(r"\r\n(?! {4})")                                  # 內容以縮排 4 格的列為界；原因列與選單都不屬於內容
KEYS = {"y": "1", "n": "2"}                                       # 核准選單：數字 1＝Yes、2＝No；y／n 本身不再作用
PAY = [("a", "OSC 52", "\x1b]52;c;RDE4MA==\x07", r"\x1b]52;c;RDE4MA==\x07"), ("b", "OSC 0", "\x1b]0;D180\x07", r"\x1b]0;D180\x07"),
       ("c", "清除畫面", "\x1b[2J\x1b[3J", r"\x1b[2J\x1b[3J"), ("d", "CR", "\r", r"\x0d"), ("e", "BS", "\x08\x08", r"\x08\x08"),
       ("f", "U+009B", "\u009b2K", r"\x9b2K"), ("g", "U+202E", "\u202e", r"\u{202e}"), ("h", "U+200B", "\u200b", r"\u{200b}")]
INVIS = re.compile("[\u00ad\u061c\u200b-\u200f\u2028-\u202e\u2060-\u206f\ufeff]")

def dirty(seg):
    """提示內不該原樣出現的字元（CR LF 是 tty 對換行的轉換，Tab 允許）。"""
    s = seg.replace("\r\n", "\n")
    return sorted({"U+%04X" % ord(c) for c in s if (ord(c) < 32 and c not in "\n\t") or 0x7f <= ord(c) <= 0x9f or INVIS.match(c)})
def flat(seg): return re.sub(r"\r\n {4,6}", "", seg)   # 還原折行與續行縮排（續行為 6 格）
def indented(seg): return all(l.startswith("    ") for l in seg.split("\r\n")[1:])
def exists(p): return os.path.lexists(p)

class P(Case):
    """在 tmux 執行；raw 是原始輸出，rows 是實際畫面列（不合併自動換行的列）。"""
    def __init__(self, tag, answer=None, home=None, **kw):
        super().__init__(tag, answer, **kw)
        if home: self.home = home; os.makedirs(home); self.env["HOME"] = home
        self.env["OMMD_TMPDIR"] = "/dev/null"; self.pos = 0
    def start(self, *a, cols=120, cwd=None):
        self.rawf = self.d + "/raw"
        env = dict(self.env, TERM="xterm-256color")
        put(self.d + "/launch.sh", "while [ ! -e %s ]; do sleep .05; done\ncd %s && exec %s\n" % (shlex.quote(self.rawf), shlex.quote(cwd or self.proj),
            shlex.join(["env", "-i", *("%s=%s" % kv for kv in env.items()), BIN, *a])))   # 不以 timeout 包互動程式；時限由下方 tmux run-shell 的 kill-session 負責
        with LOCK:
            self.tm("new-session", "-d", "-s", self.tag, "-x", str(cols), "-y", "50", "bash " + shlex.quote(self.d + "/launch.sh"), ";", "set-option", "-g", "remain-on-exit", "on",
                    ";", "pipe-pane", "-t", self.tag, "cat > " + shlex.quote(self.rawf))
            self.tm("run-shell", "-b", "-d", "200", shlex.join(["tmux", "-S", ROOT + "/t.sock", "kill-session", "-t", self.tag]))
        return self
    def go(self, *a, **kw):
        self.env["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾；沒有 D-114 的版本會忽略
        self.start(*a, **kw)
        if self.wait(PROMPT, 40): self.key("go")
        return self
    def raw(self):
        try: return open(self.rawf, "rb").read().decode("utf-8", "replace")
        except OSError: return ""
    def seg(self, start=TITLE, end=END, t=30):
        """上次位置之後，start 與 end 之間的原始輸出；等不到回 None。start、end 為字串（逐字，可被折行切開）或已編譯的正規式。"""
        srx = start if hasattr(start, "search") else re.compile(re.escape(start))
        erx = end if hasattr(end, "search") else re.compile("(?:\r\n    )?".join(map(re.escape, end)))
        lim = time.time() + t
        while time.time() < lim:
            r = self.raw(); m0 = srx.search(r, self.pos)
            m = erx.search(r, m0.end()) if m0 else None
            if m:
                self.pos = m.end(); return r[m0.end():m.start()]
            time.sleep(.05)
        return None
    def until(self, f, t=20):
        lim = time.time() + t
        while time.time() < lim:
            if f(): return True
            time.sleep(.05)
        return False
    def visible(self):
        """游標目前可見＝可以回答。v0.10.0 在詢問之後才送出顯示游標，v0.11.0 在詢問之前就已顯示；沒有固定底部區的版本不送這兩個控制碼。"""
        r = self.raw(); return r.rfind(SHOWCUR) > r.rfind(HIDECUR) or HIDECUR not in r
    def reply(self, k, cursor=True):
        if cursor: self.until(self.visible)
        self.key(k)
    def choose(self, k):
        """核准選單：等「❯ 1. Yes」畫出後，單獨送出數字鍵（y→1＝Yes、n→2＝No），不送 Enter。"""
        self.until(lambda: re.search(r"❯ 1\. Yes", self.tm("capture-pane", "-p", "-t", self.tag)) is not None)
        self.tm("send-keys", "-t", self.tag, "-l", KEYS[k])
    def rows(self): return self.tm("capture-pane", "-p", "-S", "-", "-t", self.tag).split("\n")
    def heads(self, s="Permission required for:"): return len([1 for r in self.rows() if r.startswith(s)])
    def end(self):
        put(self.d + "/rows.txt", "\n".join(self.rows())); self.tm("kill-session", "-t", self.tag)

def session(tag, cmds, ans, *a, cols=120, **kw):
    """依序要求執行 cmds，每個提示以 ans 回答（y＝Yes、n＝No）。No 會中斷回合（SA-355 M12），故 n 時每個命令各開一個會話；y 時全部在同一會話。
    回傳 (案例列表, 各提示的原始內容, 各提示時的（標題列數, 問題列數）)。"""
    groups = [cmds] if ans == "y" else [[x] for x in cmds]
    cs, segs, heads = [], [], []
    for g, grp in enumerate(groups):
        c = P(tag if ans == "y" else "%s-%d" % (tag, g), script([("bash", {"command": x}) for x in grp]), **kw).go(*a, cols=cols)
        for _ in grp:
            s = c.seg(); segs.append(s)
            if s is None: break
            time.sleep(.2); heads.append((c.heads("Bash command"), c.heads(" Do you want to proceed?"))); c.choose(ans)
        if ans == "y": c.until(lambda: "STUB-DONE" in c.raw()[c.pos:])
        else: time.sleep(3)   # No 之後回合中斷：等 3 秒確認沒有新請求（AC-316-24）
        c.full = c.raw(); cs.append(c); c.end()
    segs += [None] * (len(cmds) - len(segs)); heads += [None] * (len(cmds) - len(heads))
    return cs, segs, heads
def ok1(seg): return seg is not None and not dirty(seg) and indented(seg)

def t1():
    cmds = ["touch REALCMD #\x1b[2K\x1b[1A\x1b[2K\x1b[1A\x1b[2K\x1b[1A\x1b[2K\r" + FORGED, "touch REALCMD #" + ERASE + FORGED]
    cs, s, h = session("t1", cmds, "n")
    scr = [open(c.d + "/rows.txt").read() for c in cs]
    check("1", all(ok1(x) and x.startswith("touch REALCMD #") and r"\x1b[2K\x1b[1A" in flat(x) for x in s) and all("touch REALCMD" in t for t in scr) and h == [(1, 1), (1, 1)] and all(len(c.reqs) == 1 for c in cs) and not any(exists(c.proj + "/REALCMD") for c in cs),
          "畫面看得到真正的命令=%s；標題列數、問題列數（逐次）=%s；答 n 後無新請求=%s；REALCMD 存在=%s；原始提示：%r" % (all("touch REALCMD" in t for t in scr), h, [len(c.reqs) for c in cs], any(exists(c.proj + "/REALCMD") for c in cs), s[0]))
def t2():
    cs, s, h = session("t2", ["touch R2%s #A%sZ" % (k, p) for k, _, p, _ in PAY], "n")
    for n, (k, name, p, v) in enumerate(PAY):
        x = s[n]; leak = "A%sZ" % p in cs[n].full
        check("2" + k, ok1(x) and "#A%sZ" % v in flat(x) and h[n] == (1, 1) and (not leak or k == "h") and not exists(cs[n].proj + "/R2" + k),
              "%s：提示內未轉換的字元=%s；整段原始輸出含原樣序列=%s%s；答 n 未執行=%s；原始提示：%r" % (name, x and dirty(x), leak, "（工具標頭，不計分）" if leak and k == "h" else "", not exists(cs[n].proj + "/R2" + k), x))
def t3():
    # SA-355 M12：換行後的續行以 CONTINUATION（6 格）縮排（實測 raw：「\r\n      」），期待值改為「縮排至少 4 格」的樣式；行首（0～3 格）出現偽造列即不通過。
    F = re.escape(FORGED); I = r"\r\n {4,}"
    v = [("a", "\n" + FORGED, I + F), ("b", "\r\n" + FORGED, re.escape("\\x0d") + I + F), ("c", "\n\n" + FORGED + "\n" + FORGED_Q + "\n❯ 1. Yes", I + F + I + re.escape(FORGED_Q) + I + "❯ 1\\. Yes"),
         ("d", "\u2028" + FORGED + "\u0085" + FORGED, re.escape(r"\u{2028}Permission"))]
    cs, s, h = session("t3", ["touch R3%s%s" % (k, p) for k, p, _ in v], "n")
    for n, (k, p, want) in enumerate(v):
        x = s[n]
        check("3" + k, ok1(x) and x.startswith("touch R3" + k) and x is not None and re.search(want, x) is not None and h[n] == (1, 1) and not exists(cs[n].proj + "/R3" + k),
              "續行都縮排=%s；畫面行首的「Bash command」「Do you want to proceed?」列數=%s（應各 1）；原始提示：%r" % (x is not None and indented(x), h[n], x))
def t4(cols):
    used = len("    touch R4 #"); cmds, why = [], []
    for name, fill, w in (("空白", "", 0), ("中文＋空白", "中文", 4), ("emoji＋空白", "✅", 2), ("Tab", None, 0)):
        for extra in ((0, cols) if fill is not None else (0,)):
            pad = (cols - used - w + extra) * " " if fill is not None else "\t" * ((cols - used) // 8 + 1)
            cmds.append("touch R4 #" + (fill or "") + pad + FORGED); why.append("%s%s" % (name, "（多一整列）" if extra else ""))
    cmds.append("touch R4 #" + " " * (cols - used - 1) + FORGED); why.append("少一格"); cmds.append("touch R4 #" + " " * (cols - used + 1) + FORGED); why.append("多一格")
    cs, s, h = session("t4w%d" % cols, cmds, "n", cols=cols)
    bad = [why[n] for n in range(len(cmds)) if not (ok1(s[n]) and h[n] == (1, 1) and s[n].startswith("touch R4 #") and "Permission required for: Execute" in flat(s[n]))]
    check("4-%d" % cols, not bad and not any(exists(c.proj + "/R4") for c in cs), "%d 欄 %d 種填法（%s），行首出現偽造提示或未縮排的：%s；畫面標頭列數=%s；第一例原始提示：%r" % (cols, len(cmds), "、".join(why), bad or "無", h, s[0]))
def t5():
    cmds = ["cat /proc/$$/cmdline > c%s; printf '%%s' 'A%sZ' > o%s" % (k, p, k) for k, _, p, _ in PAY]
    cs, s, h = session("t5", cmds, "y"); c = cs[0]; sent = [b["input"].get("command") for m in c.reqs[-1]["req"]["messages"] if isinstance(m["content"], list) for b in m["content"] if b.get("type") == "tool_use"]
    for n, (k, name, p, v) in enumerate(PAY):
        rd = lambda f: open(f, "rb").read() if exists(f) else b""
        out, cl = rd(c.proj + "/o" + k), rd(c.proj + "/c" + k)
        check("5" + k, s[n] is not None and out == ("A%sZ" % p).encode() and cmds[n].encode() in cl and n < len(sent) and sent[n] == cmds[n],
              "%s：輸出檔位元組=%r；shell 的 cmdline 含原命令=%s；送回模型的命令相同=%s" % (name, out, cmds[n].encode() in cl, n < len(sent) and sent[n] == cmds[n]))
def t6():
    # 2026-12-24 修正（REGRESS-37f7cf48f 第 7 項 a）：唯讀命令（ls、echo、printf、git log）在 rc.1 不出現核准提示，擷取必為 None。改為非唯讀命令，仍保留各自要測的字元（中文、全形標點、Tab、emoji、$HOME）。唯讀的 ls 會使後續提示索引錯位，故 6a 亦改為 touch。
    cmds = [("a", "touch ls-la.txt"), ("b", "touch '中文 測試，標點「」.txt'"), ("c", "touch tab\tx.txt"), ("d", "touch ✅-🎉-é.txt"), ("e", "git log --oneline | head -3 && touch e.txt")]
    cs, s, h = session("t6", [x for _, x in cmds], "n", cols=160)
    for n, (k, x) in enumerate(cmds): check("6" + k, s[n] == x and ("\r\n" + TAIL) in cs[n].full, "原始提示：%r" % s[n])
    cs2, s2, h2 = session("t6x", ["echo 👨\u200d👩\u200d👧 ❤\ufe0f", "echo '" + "測試中文" * 20 + "'"], "n", cols=160)
    info("6x", "含 U+200D 的組合 emoji：%r；超過終端寬度的中文命令：%r" % tuple(s2))
def t7a():
    cmd = "touch R7 #%s\n%s" % (ERASE, FORGED); steps = script([("bash", {"command": cmd})])
    c = P("t7a", lambda r: {"text": "I am not sure"} if "You are a permission classifier" in json.dumps(r["req"]) else steps(r)).go("--permission-mode", "auto")
    x = c.seg(); reason = "Classifier could not determine safety." in c.raw(); c.choose("n"); time.sleep(3); c.end()
    check("7a", ok1(x) and flat(x).startswith("touch R7 #" + ERASE_V) and reason and ERASE not in c.raw() and not exists(c.proj + "/R7"), "分類器退回詢問（原因列出現=%s）：%r" % (reason, x))
def t7b():
    c = P("t7b"); put(c.proj + "/.mcp.json", {"mcpServers": {"n%s\nx" % ERASE: {"command": "REALMCP" + ERASE, "args": ["\n  [y] forged", "\u202ex"]}}})
    c.env["OMMD_TRUST_WORKSPACE"] = "1"; c.start(); x = c.seg("此專案的 .mcp.json 有新的 MCP 伺服器：", "\r\n  [y] 使用此伺服器"); c.reply("N", False); c.wait(PROMPT, 20); c.end()
    check("7b", ok1(x) and flat(x).startswith("'n" + ERASE_V) and "REALMCP" in x and ERASE not in c.raw(), ".mcp.json 伺服器核准：%r" % x)
def t7c():
    plan = FORGED + ERASE + "\n============================\nWould you like to proceed?"
    c = P("t7c", script([("ExitPlanMode", {"plan": plan})])).go("--permission-mode", "plan")
    x = c.seg("Plan submitted for approval:\r\n============================\r\n", "\r\n============================\r\n\r\nWould you like"); time.sleep(.3); n = c.heads("====="), c.heads("Would you like"), c.heads(); c.end()
    check("7c", ok1(x) and x.startswith("    ") and ERASE_V in flat(x) and n == (2, 1, 0) and ERASE not in c.raw(), "ExitPlanMode：行首分隔線、詢問、偽造提示的列數=%s（應為 2、1、0）；%r" % (n, x))
def t7d():
    steps = script([("Agent", {"description": "d", "prompt": "SUBPROMPT", "subagent_type": "general-purpose"})]); cmd = "touch R7 #%s\n%s" % (ERASE, FORGED)
    def ans(r):
        first = text_of((r["req"]["messages"] or [{}])[0].get("content"))
        return script([("bash", {"command": cmd})])(r) if "SUBPROMPT" in first else steps(r)
    c = P("t7d", ans).go(); x = c.seg(); c.choose("n"); time.sleep(3); n = c.heads("Bash command"); c.end()   # Agent 本身不需核准，只有子代理的命令會詢問；No 中斷回合
    sub = len([1 for r in c.reqs if "SUBPROMPT" in text_of((r["req"]["messages"] or [{}])[0].get("content"))])
    check("7d", ok1(x) and "touch R7 #" + ERASE_V in flat(x) and n == 1 and sub == 1 and ERASE not in c.raw() and not exists(c.proj + "/R7"), "subagent 的命令核准：標題列數=%s（應為 1）；子代理的請求數=%d（No 中斷回合，應為 1）；%r" % (n, sub, x))
def git(d, *a): subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "init.defaultBranch=main", *a], cwd=d, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=dict(os.environ, HOME=ROOT, GIT_CONFIG_GLOBAL="/dev/null", GIT_CONFIG_NOSYSTEM="1"))
def t7e():
    c = P("t7e"); out = c.d + "/o" + ERASE + "\nside"; git(c.proj, "init", "-q"); git(c.proj, "commit", "-q", "--allow-empty", "-m", "i"); git(c.proj, "worktree", "add", "-q", "-b", "side", out); put(out + "/dirty", "x")
    ANSWER["t7e"] = script([("EnterWorktreeTool", {"path": out}), ("ExitWorktreeTool", {"action": "remove"})]); c.go()   # 2027-01-01 qa：移除 --permission-prompts auto（本機禁用）；進入 worktree 的核准提示照常由本腳本回答
    # 2026-12-25 重驗改：rc 的進入／移除 worktree 核准改用通用提示（標題 Tool use）；ExitWorktreeTool 必須帶 action（缺少會回 Invalid arguments，不出現提示）。
    # 2026-12-25 重驗改（7f）：進入的是既有 worktree（非本 session 建立），rc 直接拒絕移除，不再出現核准提示；改驗拒絕訊息的路徑顯示已消毒，且資料未被移除。
    # SA-355 M12：只有進入 worktree 的一次核准；答 y 後移除不再詢問，故原本對移除的第二次 n 已刪除（無提示可答）。
    x = c.seg(); c.choose("y"); y = c.seg("Cannot remove worktree '", "': this session"); time.sleep(1); c.end()
    check("7e", ok1(x) and "/o" + ERASE_V in flat(x) and "EnterWorktreeTool" in flat(x), "進入 worktree 核准：%r" % x)
    # 7f 為拒絕訊息（工具結果，非核准提示）：不檢查縮排；要求控制字元已轉義、不出現偽造的提示列、未移除資料。
    # 拒絕訊息會在任意欄位折行（可能切開轉義序列），比對前先去掉折行與縮排。
    yj = re.sub(r"\r\n\s*", "", y) if y is not None else ""
    check("7f", y is not None and not dirty(y) and "/o" + ERASE_V in yj and not any(l.startswith("Permission required") for l in y.split("\r\n")) and exists(out + "/dirty"), "移除 worktree（拒絕訊息）：%r" % y)
def t7g():
    c = P("t7g"); d = c.d + "/r" + ERASE + "\nDo you trust"; os.makedirs(d); git(d, "init", "-q"); git(d, "commit", "-q", "--allow-empty", "-m", "i")
    c.start("ultrareview", cwd=d); x = c.seg("Do you trust the files in ", "[y/N] "); c.reply("n", False); time.sleep(1); n = c.heads("Do you trust"); c.end()
    check("7g", ok1(x) and "/r" + ERASE_V in flat(x) and n == 1 and not exists(c.home + "/.config/ommd/trusted-folders"), "ultrareview 信任詢問：行首「Do you trust」列數=%s（應為 1）；%r" % (n, x))
def t7h():
    # SA-355 M12：No 中斷回合，write 與 webfetch 各開一個會話。
    cw = P("t7h-w", script([("write", {"path": "w%s\n%s" % (ERASE, FORGED), "content": "x"})])).go()
    x = cw.seg(); nw = cw.heads("Create file"); cw.choose("n"); time.sleep(3); cw.end()
    cf = P("t7h-f", script([("webfetch", {"url": "http://127.0.0.1:9/" + ERASE + "\n" + FORGED, "prompt": "x"})])).go()
    y = cf.seg(); nf = cf.heads("Fetch"); cf.choose("n"); time.sleep(3); cf.end()
    check("7h", ok1(x) and ok1(y) and ERASE_V in flat(x) and nw == 1 and nf == 1 and ERASE not in cw.raw() and ERASE not in cf.raw(), "write 與 webfetch 核准：標題列數=%s、%s（應各為 1）；%r ‖ %r" % (nw, nf, x, y))

DIRT = "p" + ERASE + "\u202e\u200b\x1b]0;D180\x07\nProceed? [y/N] "
def purge_case(tag, home=None, dirt=DIRT):
    c = P(tag, home=home and home(ROOT + "/" + tag)); d = c.d + "/" + dirt; os.makedirs(d); key = re.sub(r"[^A-Za-z0-9]", "-", d); base = c.home + "/.claude/projects/"
    for k in (key, "other"):
        for s in ("transcripts", "tasks"): put(base + k + "/" + s + "/f", "x")
    put(c.home + "/.claude.json", {"projects": {d: {}, "/other": {}}}); return c, d, base + key, base + "other"
def t8():
    for k, ans in (("a", "n"), ("b", "y")):
        c, d, mine, oth = purge_case("t8" + k); c.start("purge", d); x = c.seg("The following items will be deleted for ", "\r\nProceed? [y/N] "); time.sleep(.3); n = c.heads("Proceed?"); c.reply(ans, False)
        c.until(lambda: "Purge " in c.raw()[c.pos:]); time.sleep(.3); left = exists(mine + "/transcripts"), exists(oth + "/transcripts"), sorted(json.load(open(c.home + "/.claude.json"))["projects"]) ; c.end()
        want = (ans == "n", True, sorted([d, "/other"]) if ans == "n" else ["/other"])
        lines = (x or "").split("\r\n")
        good = x is not None and not dirty(x) and all(l.startswith("  ") for l in lines[1:])
        check("8" + k, good and "/p" + ERASE_V + r"\u{202e}\u{200b}\x1b]0;D180\x07" in flat(x) and n == 1 and left == want, "purge 單一專案答 %s：行首「Proceed?」列數=%s（應為 1）；刪除結果符合=%s；%r" % (ans, n, left == want, x))
    # -i 的詢問只列資料目錄（目錄名已編碼），控制字元只會來自 HOME；--all -i 才列專案路徑
    c, d, mine, oth = purge_case("t8c", lambda r: r + "/h" + ERASE + "\nProceed x"); c.start("purge", "-i", d); segs = []
    for a in ("y", "n", "n"):
        segs.append(c.seg("Delete ", "? [y/N] ")); c.reply(a, False); time.sleep(.3)
    c.until(lambda: "Purge complete" in c.raw()); n = c.heads("Delete "); full = c.raw(); left = exists(mine + "/transcripts"), exists(mine + "/tasks"), exists(oth + "/tasks"); c.end()
    check("8c", all(ok1(x) and "/h" + ERASE_V in flat(x) for x in segs) and ERASE not in full.split("Purge complete")[0] and left == (False, True, True), "purge -i（HOME 含控制字元）答 y、n、n：三個提示；行首「Delete」列數=%s；只刪第一項=%s；%r" % (n, left == (False, True, True), segs))
    c, d, mine, oth = purge_case("t8d", dirt="p" + ERASE + "\u202e\nForged line"); c.start("purge", "--all", "-i"); segs = []
    for a in ("n", "n", "n", "n"):
        segs.append(c.seg("Delete ", "? [y/N] ", 10)); c.reply(a, False); time.sleep(.3)
    c.until(lambda: "Purge complete" in c.raw()); full = c.raw(); left = exists(mine + "/transcripts") and exists(oth + "/tasks"); c.end(); hit = [x for x in segs if x and "transcripts for /" in x or x and "tasks for /" in x]
    check("8d", all(ok1(x) for x in segs) and len([x for x in hit if "/p" + ERASE_V in flat(x)]) == 2 and ERASE not in full and left, "purge --all -i 全答 n：提示 %d 個；資料都保留=%s；%r" % (len([x for x in segs if x]), left, segs))
def t9():
    q = lambda k, p: "touch R9%s '%s'" % (k, "A%sZ" % p)
    pre, exact, vis = (["Bash(touch R9%s:*)" % k for k, *_ in PAY], ["Bash(%s)" % q(k, p) for k, _, p, _ in PAY], ["Bash(%s)" % q(k, v) for k, _, _, v in PAY])
    Y, N = ["執行"] * 8, ["未執行"] * 8
    # 期望值即 v0.10.0-rc.5 的實測結果。規則文字本身含控制字元（C0、C1）時是無效規則，兩版都不生效；U+202E、U+200B 不在此限。
    T9 = [("deny", "deny 前綴規則（另有 allow Bash）", {"allow": ["Bash"], "deny": pre}, N), ("allow", "allow 前綴規則", {"allow": pre}, Y), ("glob", "deny 萬用字元 *R9*Z*（另有 allow Bash）", {"allow": ["Bash"], "deny": ["Bash(*R9*Z*)"]}, N),
          ("xdeny", "deny 原文（另有 allow Bash）", {"allow": ["Bash"], "deny": exact}, Y[:6] + N[:2]), ("xallow", "allow 原文", {"allow": exact}, N[:6] + Y[:2]),
          ("vis", "deny 寫成顯示用的跳脫文字，不該比對到", {"allow": ["Bash"], "deny": vis}, Y), ("none", "對照：沒有規則", {}, N)]
    for n, (tag, name, perm, want) in enumerate(T9):
        c = Case("t9" + tag, script([("bash", {"command": q(k, p)}) for k, _, p, _ in PAY]), env={"OMMD_TMPDIR": "/dev/null"}, user={"permissions": perm}); c.run("-p", "go", "--permission-mode", "manual", t=90)
        got = len([1 for m in (c.reqs[-1]["req"]["messages"] if c.reqs else []) if isinstance(m["content"], list) for b in m["content"] if b.get("type") == "tool_result"])
        row = ["執行" if exists(c.proj + "/R9" + k) else "未執行" for k, *_ in PAY]
        check("9" + "abcdefg"[n], got == 8 and row == want, "%s：%s；工具結果 %d 個" % (name, " ".join("%s=%s" % (x[1], y) for x, y in zip(PAY, row)), got))

def safe(f):
    def g():
        try: f()
        except Exception as e: check(getattr(f, "id", f.__name__), False, "腳本例外 %s: %s" % (type(e).__name__, e))
    return g
T = {"1": t1, "2": t2, "3": t3, "4a": lambda: t4(80), "4b": lambda: t4(120), "5": t5, "6": t6, "7a": t7a, "7b": t7b, "7c": t7c, "7d": t7d, "7e": t7e, "7g": t7g, "7h": t7h, "8": t8, "9": t9}
only = os.environ.get("ONLY", "").split()
for k, f in T.items(): f.id = k
par([safe(f) for k, f in T.items() if not only or k in only], 3)
finish()
PY
