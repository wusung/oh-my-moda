#!/usr/bin/env bash
# 驗收腳本 D-189：turn 執行中預先打好（未按 Enter）的字，turn 結束後能否以 Ctrl+U、Ctrl+C 取消。用法：bash <本檔> <沙盒路徑> <執行檔>
# 每次用新的 session 與新的標記；stub 先送一部分回應再停住，確認字已打好才放行，讓 turn 正常結束。約 35 秒。
# v0.9.0 與更早的版本已知有此缺陷（PM 2026-12-23 列為已知限制），判 SKIP；讀不到版本判 FAIL。D189_FORCE=1 可在舊版強制執行。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-189 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
import qa_lib
import fcntl, pty, select, signal, struct, termios

GATE = {}
PTYS = []
FORCE = os.environ.get("D189_FORCE") == "1"
v = re.search(r"\b(\d+)\.(\d+)\.(\d+)", VERSION)
if not v:
    check("0", False, "讀不到受測執行檔的版本：%r" % VERSION)
    finish()
# main 的建置版號固定是 0.1.0（oh my jet），屬新版；只有 0.2～0.9 是舊的出版線
if v.group(1) == "0" and 2 <= int(v.group(2)) <= 9 and not FORCE:
    print("SKIP all %s：v0.9.0 與更早的版本無法取消執行中預先打好的字，屬已知限制（D-189），v0.10.0 起修正" % v.group(0), flush=True)
    finish()


class Partial(Exception):
    pass


class H(qa_lib.Handler):
    def do_POST(self):
        try:
            super().do_POST()
        except Partial as e:
            self.send_response(200)
            self.send_header("content-type", "text/event-stream")
            self.end_headers()
            self.close_connection = True
            ev = lambda t, d: (self.wfile.write(("event: %s\ndata: %s\n\n" % (t, json.dumps(dict(d, type=t)))).encode()), self.wfile.flush())
            try:
                ev("message_start", {"message": {"id": "msg_1", "type": "message", "role": "assistant", "model": "moda", "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})
                ev("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}})
                ev("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": "QA-PART "}})
                GATE[str(e)].wait(40)
                ev("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": "QA-FIRST-END"}})
                ev("content_block_stop", {"index": 0})
                ev("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}})
                ev("message_stop", {})
            except OSError:
                pass


qa_lib.SERVER.RequestHandlerClass = H


class C(Case):
    def __init__(self, tag, direct):
        def ans(r):
            r["at"] = time.time()
            if "QA-START" in r["last"] and "QA-NORMAL" not in r["last"]:
                raise Partial(tag)
            return {"text": "QA-NORMAL-END" if "QA-NORMAL" in r["last"] else "QA-OTHER-END"}
        GATE[tag] = threading.Event()
        super().__init__(tag, ans, env={"OMMD_TRUST_WORKSPACE": "1", "OMMD_TMPDIR": "/dev/null"})
        self.direct, self.raw, self.dead = direct, b"", None
        if direct:
            self.pid, self.fd = pty.fork()
            if self.pid == 0:
                os.chdir(self.proj)
                os.execve(BIN, [BIN], dict(self.env, TERM="xterm-256color"))
            PTYS.append(self)
            fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))
            threading.Thread(target=self.pump, daemon=True).start()
        else:
            self.tui()

    def tui(self):
        """直接執行 ommd，不包 timeout：timeout 會再轉送一次 SIGINT，一次 Ctrl+C 變兩次，程式會誤判為連按兩次而結束。時限由外層執行器負責。"""
        cmd = shlex.join(["env", "-i", *("%s=%s" % kv for kv in self.env.items() if kv[0] != "TERM"), "TERM=xterm-256color", BIN])
        with LOCK:
            self.tm("new-session", "-d", "-s", self.tag, "-x", "120", "-y", "40", "-c", self.proj, cmd, ";", "set-option", "-g", "remain-on-exit", "on")
        return self

    def pump(self):
        while True:
            try:
                b = os.read(self.fd, 65536)
            except OSError:
                b = b""
            if not b:
                self.dead = os.waitstatus_to_exitcode(os.waitpid(self.pid, 0)[1])
                return
            if b"\x1b[6n" in b:
                os.write(self.fd, b"\x1b[1;1R")
            self.raw += b

    def screen(self):
        if not self.direct:
            return super().screen()
        s = re.sub(r"\x1b\[\d+;1H", "\n", self.raw.decode("utf-8", "replace"))
        return re.sub(r"\x1b(\[[0-9;?<>=]*[ -/]*[@-~]|\][^\x07]*\x07|[=>()][0B]?)", "", s).replace("\r\n", "\n").replace("\r", "\n")

    def send(self, k):
        if self.direct:
            os.write(self.fd, {"Enter": b"\r", "C-u": b"\x15", "C-c": b"\x03"}.get(k, k.encode()))
        elif k in ("Enter", "C-u", "C-c"):
            self.tm("send-keys", "-t", self.tag, k)
        else:
            self.tm("send-keys", "-t", self.tag, "-l", k)

    def exited(self):
        if self.direct:
            return self.dead
        s = self.tm("list-panes", "-t", self.tag, "-F", "#{pane_dead} #{pane_dead_status}").split()
        return int((s + ["0"])[1]) if s and s[0] == "1" else None

    def rows(self):
        """最後一個輸入列（> 或 ❯ 開頭）起的內容。"""
        ls = [l.rstrip() for l in self.screen().splitlines() if l.strip()]
        k = [i for i, l in enumerate(ls) if re.match(r"\s*[>❯]", l)]
        return ls[k[-1]:][:4] if k else ls[-3:]


def cleanup():
    """pty 直接啟動的行程在這裡終止；tmux 內的由 finish() 關掉 tmux 伺服器時結束。"""
    for c in PTYS:
        if c.dead is None:
            os.kill(c.pid, signal.SIGKILL)


def over(*_):
    check("0", False, "超過 240 秒仍未完成")
    cleanup()
    finish()


def until(f, t):
    end = time.time() + t
    while time.time() < end:
        if f():
            return True
        time.sleep(0.1)
    return False


def trial(kind, n, direct=False):
    tag = "%s%s%d" % (kind, "p" if direct else "t", n)
    mark, delay = "MARK%s%s" % (tag, os.urandom(3).hex()), [0.3, 1, 1, 2, 0.5][n % 5]
    c = C(tag, direct)
    has = lambda: [r for r in c.reqs if mark in json.dumps(r["req"])]
    ok = c.wait(PROMPT, 30)
    time.sleep(0.5)
    c.send("QA-START")
    time.sleep(0.3)
    c.send("Enter")
    ok = ok and until(lambda: c.reqs, 15)
    time.sleep(0.8)
    c.send(mark)
    time.sleep(0.8)
    during = mark in c.screen()
    GATE[tag].set()
    ok = c.wait("QA-FIRST-END", 15) and ok
    time.sleep(delay)
    early, before = bool(has()), c.rows()
    t0 = time.time()
    if kind == "u":
        c.send("C-u")
        time.sleep(0.4)
        mid = c.rows()
        c.send("Enter")
    else:
        c.send("C-c" if kind == "c" else "Enter")
        time.sleep(0.4)
        mid = c.rows()
    time.sleep(3.2)
    got, after, ex = has(), c.rows(), c.exited()
    lat = "%.2f 秒後" % (got[0]["at"] - t0) if got else ""
    nxt = None
    if kind != "e" and ex is None:
        k = len(c.reqs)
        c.send("QA-NORMAL-%d" % n)
        time.sleep(0.3)
        c.send("Enter")
        until(lambda: len(c.reqs) > k, 10)
        time.sleep(0.5)
        nxt = [one(r["last"], 2000) for r in c.reqs[k:]]
    clean = nxt is not None and len(nxt) == 1 and mark not in nxt[0] and re.search(r"(^| )QA-NORMAL-%d$" % n, nxt[0]) is not None
    late = bool(has()) and not got
    put(c.d + "/rows.json", {"before": before, "mid": mid, "after": after, "next": nxt, "exit": ex})
    name = {"u": "1 Ctrl+U、Enter", "c": "2 Ctrl+C", "e": "3 對照：直接 Enter"}[kind]
    msg = "第 %d 次（%s，turn 結束後等 %.1f 秒）：%s%s；按鍵前輸入列有顯示=%s（執行中有顯示=%s）；程式=%s；下一句請求=%s；畫面 前=%s 按鍵後=%s 3 秒後=%s" % (
        n + 1, "pty" if direct else "tmux", delay, "送出 " if got else "未送出", lat, any(mark in l for l in before), during, "仍在執行" if ex is None else "已結束（%s）" % ex, nxt, before, mid, after)
    good = ok and not early and (bool(got) if kind == "e" else (not got and not late and ex is None and clean))
    check(name.split()[0] + "-%s%d" % ("p" if direct else "t", n + 1), good, name[2:] + " " + msg.replace(mark, "MARK"))


jobs = [("u", i) for i in range(5)] + [("c", i) for i in range(5)] + [("e", i) for i in range(2)] + [(k, i, True) for k in "uc" for i in range(2)] + [("e", 0, True)]
signal.signal(signal.SIGALRM, over)
signal.alarm(240)
par([lambda a=a: trial(*a) for a in jobs], 4)
cleanup()
finish()
PY
