"""REQ-200 互動模式工具呼叫呈現：D-023.sh 與 SA-200.sh 共用的假端點情境與判定（兩支只差主要的自動放行旗標）。

條號＝AC-200-0N：1 標頭、2 結果前 3 行、3 錯誤前 5 行、4 spinner、5 說明文字、6 -p、7 權限行、9 非 TTY。AC-200-08（cargo test）由 CI 驗，不在此。
假端點固定回傳工具呼叫、假金鑰，不依賴真實模型。互動畫面由 tmux 還原（qa_lib.py：120x40、capture-pane，含捲動紀錄）後才比對，
不直接刪控制碼：\\r、清除整行與游標移動都已生效；輸入以 send-keys 送出，沒有 stdin 結束的 ^D 回顯。
用法：from tool_render_lib import main; main(["--permission-mode", "bypassPermissions"])。環境變數 QA_ONLY="1 4" 只跑指定條號。
"""
from qa_lib import *

BASH = lambda cmd: ("bash", {"command": cmd, "description": "qa"})
MARKER = re.search(r"\b0\.[89]\.\d+", VERSION) is not None      # v0.8.0、v0.9.0：說明文字前印獨立的 assistant 標籤行；v0.10.0 起改為 ● 前綴（REQ-207 FR-207-02、07）
TEE, IND = ("  ⎿  ", " " * 5) if NEW else ("⎿ ", "  ")      # 結果區塊第一列與後續列的開頭：v0.11.0 起依 REQ-315 FR-315-09（D-215）
BAD = ["Manual 模式", "需逐次核准"]
ASK = "Allow this action?"      # 文字詢問的問題列（小終端退回 `Allow this action? [y/n]:`，REQ-316 FR-316-26～28）
ASK_MENU = re.compile(r"^ Do you want to .+\?\s*$", re.M)   # v0.12.0 選單的問題列（REQ-316 FR-316-08 縮排 1；標題與問題依 REQ-316 畫面表）
DECO = ["●", "⎿", "\x1b", "\r"] + list("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏")
INLINE = re.compile(r"^\s*[⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏] Bash \((\d+)s\)")                 # 工具執行中的 spinner 列（FR-200-04）
PROGRESS = re.compile(r"^\s*(?:[⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏] \S+ \(|[·✢*✶✻✽] \S+…)")      # 任何工作中的指示：spinner 列或 REQ-207 進度列


def count_asks(text):
    """畫面上可見的核准詢問數（選單問題列＋文字詢問問題列）。"""
    return text.count(ASK) + len(ASK_MENU.findall(text))


def asks(text):
    """畫面是否在等核准（選單或文字詢問）。"""
    return count_asks(text) > 0


def wait_asks(c, t=20):
    """等待畫面出現核准詢問（選單或文字詢問）；逾時回傳 False。"""
    end = time.time() + t
    while time.time() < end:
        if asks(c.screen()):
            return True
        time.sleep(0.15)
    return False


def pick_yes(c):
    """選 Yes：送數字鍵 1（選單的數字鍵即回答，不需 Enter）。"""
    c.tm("send-keys", "-t", c.tag, "-l", "1")
    time.sleep(0.3)


def pick_no(c):
    """選 No：送數字鍵 2。"""
    c.tm("send-keys", "-t", c.tag, "-l", "2")
    time.sleep(0.3)


def is_cls(r):
    return "You are a permission classifier" in json.dumps(r["req"])


def answers(steps, delay=0):
    """steps 依序回傳，收到幾個工具結果就回第幾步；元素：(工具, 參數)、(工具, 參數, 說明文字) 或字串。delay：收到結果後延遲回應的秒數。"""
    def f(r):
        if is_cls(r):
            return {"text": "allow"}
        if not r["tools"]:
            return {"text": "STUB-SIDE"}
        n = sum(1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result")
        if n and delay:
            time.sleep(delay)
        s = steps[n] if n < len(steps) else "STUB-DONE"
        return {"text": s} if isinstance(s, str) else dict({"tool": s[0], "input": s[1]}, **({"text": s[2]} if len(s) > 2 else {}))
    return f


class T(Case):
    def __init__(self, tag, steps, delay=0, **kw):
        super().__init__("Q" + tag, answer=answers(steps, delay), **kw)
        self.env.update(OMMD_TRUST_WORKSPACE="1")   # D-114：視同已信任；舊版忽略

    def lines(self):
        return [x.rstrip() for x in self.screen().splitlines()]

    def go(self, *flags):
        """啟動互動模式、確認進入正常畫面後送出 go。"""
        self.tui(*flags)
        self.ready = self.wait(r"Type /help for available commands\.", 40) and self.wait(PROMPT, 20)
        time.sleep(0.5)
        self.base = len(self.lines())
        if self.ready:
            self.key("go")
        return self

    def end(self, t=40):
        self.done = self.ready and self.wait("STUB-DONE", t)
        time.sleep(0.5)
        return self.lines()

    def errors(self):
        """假端點收到的工具結果（去重）→ [is_error…]。"""
        seen = {}
        for b in self.results:
            seen[b["tool_use_id"]] = bool(b.get("is_error"))
        return list(seen.values())

    def verdict(self, i, cond, msg):
        ok = bool(self.ready and self.done and cond)
        check(i, ok, "進入畫面=%s、回合完成=%s；%s" % (self.ready, self.done, msg))
        if not ok:
            with LOCK:
                print("  還原後的畫面（%s）：\n" % i + "\n".join("  | " + x for x in self.lines() if x)[:3500], flush=True)


def heads(L, name="Bash"):
    return [i for i, x in enumerate(L) if x.startswith("● %s(" % name)]


def block(L, i):
    """標頭 i 之下的 ⎿ 區塊：下一行起，⎿ 行加上縮排（IND）的行。"""
    out = []
    for x in L[i + 1:]:
        if not x.startswith(IND if out else TEE):
            break
        out.append(x)
    return out


def c1(auto):
    first = "echo QA-OUT # " + "p" * 90
    c = T("hdr", [BASH(first + "\n: QA-SECOND")]).go(*auto)
    L = c.end(); h = heads(L); s = "\n".join(L)
    want = "● Bash(%s…)" % first[:79]      # FR-200-01：首行、最多 80 字元（含 …）
    got = [L[i] for i in h]
    c.verdict("1", got == [want] and block(L, h[0]) == [TEE + "QA-OUT"] and "QA-SECOND" not in s and not any(b in s for b in BAD) and c.errors() == [False],
              "標頭 %d 行 %s、下一行起 %s；含指令第二行=%s、含矛盾字串=%s" % (len(h), got, block(L, h[0]) if h else None, "QA-SECOND" in s, [b for b in BAD if b in s]))


def c2(auto):
    ns = [12, 3, 4]
    c = T("res", [BASH("seq -f QA-%dL%%g %d" % (n, n)) for n in ns]).go(*auto)
    L = c.end(); h = heads(L); got = [block(L, i) for i in h]
    want = [["%sQA-%dL%d" % (TEE if k == 1 else IND, n, k) for k in (1, 2, 3)] + ([IND + "… +%d lines" % (n - 3)] if n > 3 else []) for n in ns]
    c.verdict("2", got == want, "輸出 12、3、4 行的 ⎿ 區塊：%s" % got)


def c3(auto):
    c = T("err", [BASH("for i in 1 2 3 4 5 6 7 8; do echo QA-E$i >&2; done; exit 3"), ("read", {"path": "/nonexistent/qa-missing.txt"})]).go(*auto)
    L = c.end(); h = heads(L); b = block(L, h[0]) if h else []; r = heads(L, "Read"); rb = block(L, r[0]) if r else []
    ok = len(h) == 1 and len(b) == 6 and re.match(TEE + r"(stderr: )?QA-E1$", b[0]) and b[1:5] == [IND + "QA-E%d" % k for k in range(2, 6)] and re.match(IND + r"… \+[34] lines$", b[5])   # 其餘 3 行，另可能有 exit code 一行
    c.verdict("3", ok and len(r) == 1 and rb and rb[0].startswith(TEE) and "(no output)" not in rb[0] and c.errors() == [True, True],
              "失敗指令（8 行錯誤）的區塊 %s；讀不存在的檔 %s；假端點收到的 is_error=%s" % (b, rb, c.errors()))


def c4(auto):
    c = T("spin", [BASH("sleep 4; echo QA-SLOW")], delay=3).go(*auto)
    run, after = [], []                     # 執行中（標頭已出現、結果未出現）與結果出現後、模型回應前的畫面
    end = time.time() + 40
    while c.ready and time.time() < end:
        L = c.lines()
        if any("STUB-DONE" in x for x in L):
            break
        if any(x.startswith(TEE) for x in L):
            after.append(L)
        elif heads(L):
            run.append(L)
        time.sleep(0.2)
    L = c.end()
    secs = [int(m[1]) for s in run for x in s for m in [INLINE.match(x)] if m]
    left = [x for s in after[1:] for x in s if INLINE.match(x)]      # 第一張可能正好在重畫途中，從第二張起算
    final = [x for x in L if PROGRESS.match(x)]
    c.verdict("4", len(run) >= 5 and len(secs) >= len(run) // 2 and secs == sorted(secs) and len(set(secs)) >= 3 and len(after) >= 3 and not left and not final and TEE + "QA-SLOW" in L,
              "執行中取樣 %d 張，其中 %d 張有 Bash spinner，秒數 %s；結果出現後取樣 %d 張，仍有 Bash spinner：%s；回合結束後的進度列：%s" % (len(run), len(secs), sorted(set(secs)), len(after), left[:2], final))
    if run and after:
        info("4", "執行中的進度指示：%s；結果出現後：%s" % ([x for x in run[-1] if PROGRESS.match(x)], [x for x in after[-1] if PROGRESS.match(x)]))


def c5(auto):
    n1, n2 = "QA-NOTE-ONE 先建立資料再檢查。", "QA-NOTE-TWO 第一步完成，接著第二步。"
    c = T("note", [BASH("echo QA-A") + (n1,), BASH("echo QA-B") + (n2,)]).go(*auto)
    L = c.end()
    note = lambda n: ["assistant", n] if MARKER else ["● " + n]
    want = [*note(n1), "● Bash(echo QA-A)", TEE + "QA-A", *note(n2), "● Bash(echo QA-B)", TEE + "QA-B", "● STUB-DONE"]
    got = [x for x in L if x.startswith(("●", TEE)) or "QA-NOTE" in x or x == "assistant"]
    c.verdict("5", got == want, "說明文字與工具的順序：%s" % got)


def c6(auto):
    c = T("print", [BASH("echo QA-OUT")])
    c.run(*auto, "-p", "go")
    check("6", c.rc == 0 and c.out == "STUB-DONE\n" and c.errors() == [False], "-p 有工具呼叫時 stdout 應只有 'STUB-DONE\\n'：rc=%s stdout=%r 工具已執行=%s" % (c.rc, c.out[:200], c.errors() == [False]))
    for f in ("json", "stream-json"):
        c = T("print" + f[:3], [BASH("echo QA-OUT")])
        c.run(*auto, "-p", "go", "--output-format", f)
        try:
            objs = [json.loads(x) for x in c.out.splitlines() if x.strip()]
        except ValueError:
            objs = None
        check("6-" + f, c.rc == 0 and objs and "STUB-DONE" in c.out and not [d for d in DECO if d in c.out] and c.errors() == [False],
              "rc=%s、每行都是 JSON=%s、含裝飾字元=%s、工具已執行=%s" % (c.rc, bool(objs), [d for d in DECO if d in c.out], c.errors() == [False]))


def c7auto(name, flags, tool="bash", **kw):
    def f():
        c = T("p" + name, [BASH("echo QA-P%d" % k) if tool == "bash" else ("write", {"path": "w%d.txt" % k, "content": "QA"}) for k in (1, 2, 3)], **kw).go(*flags)
        L = c.end(); turn = "\n".join(L[max(0, next((i for i, x in enumerate(L) if re.match(r"^[>❯] go$", x)), 0)):])
        hit = [w for w in BAD + ["auto-approved", ASK, "Permission required"] if w in turn] + (["Do you want to …?（選單）"] if ASK_MENU.search(turn) else [])
        c.verdict("7-" + name, len(heads(L, "Bash" if tool == "bash" else "Write")) == 3 and c.errors() == [False] * 3 and not hit,
                  "%s：標頭 %d 行、工具結果 is_error=%s、送出後的畫面含權限行=%s" % (" ".join(flags), len(heads(L, "Bash" if tool == "bash" else "Write")), c.errors(), hit))
        if "--permission-prompts" in flags:     # AC-200-07「輸出中不出現 auto-approved」：只看送出訊息之後，啟動警告不算（PM 裁決 2026-12-23）
            sent = any(re.match(r"^[>❯] go$", x) for x in L); bad = [x for x in turn.splitlines() if "auto-approved" in x]
            c.verdict("7-字面", sent and not bad, "找到送出的訊息=%s；之後的畫面含 auto-approved 的行：%s；啟動警告 %d 行（不計）" % (sent, [x[:150] for x in bad], sum("auto-approved" in x for x in L) - len(bad)))
    return f


def c7user():
    # REQ-304 FR-304-16：唯讀命令（echo）在互動模式免詢問；改用非唯讀的 touch 驗每次呼叫各顯示一個詢問
    c = T("puser", [BASH("touch QA-P%d" % k) for k in (1, 2, 3)]).go("--permission-prompts", "user")
    asked = []                              # 每次詢問：(畫面上可見的詢問數, 選單內容是否為本次的指令)；選單回答後即自畫面移除，故逐次判定而非累計
    for k in (1, 2, 3):
        wait_asks(c, 20) if c.ready else None
        time.sleep(1)                       # 多等 1 秒，重複詢問會在這裡出現
        scr = c.screen()
        seg = scr[scr.rfind("Bash command"):scr.rfind("Do you want to")] if "Bash command" in scr else ""
        asked.append((count_asks(scr), ("    touch QA-P%d" % k) in seg))
        pick_yes(c)                         # 選 Yes（數字鍵 1）；v0.12.0 起 y 不作用
    L = c.end(); s = "\n".join(L)
    hit = [w for w in BAD + ["auto-approved"] if w in s]
    c.verdict("7-user", asked == [(1, True)] * 3 and len(heads(L)) == 3 and c.errors() == [False] * 3 and not hit,
              "--permission-prompts user：三次呼叫各顯示一個詢問且內容為本次指令 %s（應為 [(1, True)]×3）、is_error=%s、矛盾字樣=%s" % (asked, c.errors(), hit))


def c9(auto):
    for i, extra in (("9", ["--interactive"]), ("9-空輸入", [])):
        c = T("pipe%d" % len(extra), [BASH("echo QA-OUT")])
        p = subprocess.run(["timeout", "60", BIN, *extra, *(auto if extra else [])], cwd=c.proj, env=c.env, input=b"go\n/exit\n" if extra else b"", stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        o = p.stdout.decode("utf-8", "replace"); put(c.d + "/run.log", o)
        hit = [d for d in DECO if d in o]
        want = "STUB-DONE" in o and c.errors() == [False] and p.returncode == 0 if extra else "no prompt given and stdin is not a terminal" in o
        check(i, want and not hit, "stdin=pipe %s：rc=%s、走到預期結尾=%s、含裝飾或控制字元=%s；輸出尾端 %s" % (" ".join(extra), p.returncode, bool(want), hit, one(o[-160:])))


def main(auto):
    only = os.environ.get("QA_ONLY", "").split()
    jobs = [("1", lambda: c1(auto)), ("2", lambda: c2(auto)), ("3", lambda: c3(auto)), ("4", lambda: c4(auto)), ("5", lambda: c5(auto)), ("6", lambda: c6(auto)),
            ("7", c7auto("promptsauto", ["--permission-prompts", "auto"])), ("7", c7auto("bypass", ["--permission-mode", "bypassPermissions"])),
            ("7", c7auto("auto", ["--permission-mode", "auto"])), ("7", c7auto("acceptEdits", ["--permission-mode", "acceptEdits"], "write")),
            ("7", c7auto("dontAsk", ["--permission-mode", "dontAsk"], user={"permissions": {"allow": ["Bash(echo:*)"]}})), ("7", c7user), ("9", lambda: c9(auto))]

    def safe(i, f):
        try:
            f()
        except Exception as e:
            check(i, False, "驅動程式例外：%r" % e)
    par([lambda i=i, f=f: safe(i, f) for i, f in jobs if not only or i in only], 4)
    finish()
