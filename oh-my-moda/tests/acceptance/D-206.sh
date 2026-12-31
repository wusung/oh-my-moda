#!/usr/bin/env bash
# 驗收腳本 D-206（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-096-rename-command.md 的 FR-096-02、NFR-096-01；
# 驗收取自 backlog D-206 列與 docs/usage.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。
# 只用本機 stub 與隔離 HOME。以 pty 收集原始輸出位元組，檢查 OSC 0 標題與整個畫面輸出。約 30 秒。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
export HOME="$SB/D-206-home"; mkdir -p "$HOME"
exec python3 -I - "$SB" "$BIN" "$HERE" D-206 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
import fcntl, pty, select, signal, struct, termios

os.environ["OMMD_TRUST_WORKSPACE"] = "1"
CSI = "[97;98H"


class Tty:
    def __init__(self, c, *a):
        m, s = pty.openpty()
        fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
        env = dict(c.env, TERM="xterm-256color", OMMD_TRUST_WORKSPACE="1")
        self.p = subprocess.Popen([BIN, *a], cwd=c.proj, env=env, stdin=s, stdout=s, stderr=s, start_new_session=True,
                                  preexec_fn=lambda: fcntl.ioctl(0, termios.TIOCSCTTY, 0))
        os.close(s)
        self.m, self.raw, self.log = m, b"", c.d + "/raw-%d.bin" % self.p.pid

    def pump(self, t=0.2):
        end = time.time() + t
        while time.time() < end:
            if select.select([self.m], [], [], 0.05)[0]:
                try:
                    b = os.read(self.m, 65536)
                except OSError:
                    return
                if b"\x1b[6n" in b:
                    os.write(self.m, b"\x1b[1;1R")
                self.raw += b

    def wait(self, cond, t=20):
        end = time.time() + t
        while time.time() < end:
            self.pump(0.1)
            if cond(self):
                return True
        return False

    def plain(self, since=0):
        s = self.raw[since:].decode("utf-8", "replace")
        s = re.sub(r"\x1b\][^\x07\x1b]*(\x07|\x1b\\)", "", s)
        return re.sub(r"\x1b\[[0-9;?>]*[ -/]*[@-~]|\x1b[78=>]", "", s)

    def send(self, s):
        for ch in s:
            os.write(self.m, ch.encode())
            self.pump(0.01)
        self.pump(0.4)
        os.write(self.m, b"\r")

    def ready(self):
        ok = self.wait(lambda x: re.search(r"[>❯] ", x.plain()), 20)
        self.pump(1.2)
        return ok

    def titles(self):
        """每個 OSC 0 標題的內容（到第一個 BEL 或 ST 為止，與終端相同）。"""
        return [m.decode("utf-8", "replace") for m in re.findall(rb"\x1b\][02];(.*?)(?:\x07|\x1b\\)", self.raw, re.S)]

    def close(self):
        put(self.log + ".txt", repr(self.raw))
        if self.p.poll() is None:
            self.p.send_signal(signal.SIGTERM)
            try:
                self.p.wait(5)
            except subprocess.TimeoutExpired:
                self.p.kill()
                self.p.wait()
        os.close(self.m)


def leaks(t, name):
    """輸出中出現的原樣序列（名稱裡的控制字元緊接標記文字）。"""
    found = []
    for bad in (b"\x1b" + CSI.encode(), b"\xc2\x9b" + b"97;98H", b"\x9b97;98H"):
        if bad in t.raw:
            found.append(repr(bad))
    for ch in "\x1b\x07\u009b\u202e\n\t":      # 控制序列與雙向控制；零寬字元在畫面上的殘留另記 INFO
        if ch in name:
            frag = ("Q" + ch + "Z").encode()
            if frag in t.raw:
                found.append(repr(frag))
    return found


def clean(title):
    return title is not None and not any(ord(c) < 32 or 127 <= ord(c) < 160 or c in "\u202e\u200b\u2066\u2069\u200f\ufeff" for c in title)


def single(tag, name, want):
    c = Case(tag)
    t = Tty(c, "--name", name)
    t.ready()
    ti = t.titles()
    info(tag, "標題=%r" % ti)
    if "\u200b" in name:
        info("疑點-" + tag, "畫面（上分隔線的會話名稱）仍含原樣 U+200B：%s" % (("Q\u200bZ").encode() in t.raw))
    check("1-" + tag, ti and ti[-1] == want and clean(ti[-1]) and not leaks(t, name), "--name %r：標題=%r（應 %r），原樣序列=%s" % (name, ti[-1] if ti else None, want, leaks(t, name)))
    t.close()


NAME = "測試Q\x1bZQ\x07ZQ\x1b\\ZQ\u009bZ\x1b" + CSI + "\u009b97;98H尾"
WANT = "測試Q ZQ ZQ \\ZQ Z " + CSI + " 97;98H尾"


def paths():
    c = Case("paths")
    t = Tty(c, "--name", NAME)
    t.ready()
    ti = t.titles()
    check("2a", ti and ti[-1] == WANT and not leaks(t, NAME), "--name（ESC、BEL、ST、C1）：標題=%r，原樣序列=%s" % (ti[-1] if ti else None, leaks(t, NAME)))
    t.send("QA-HELLO")
    t.wait(lambda x: "STUB-DONE" in x.plain(), 20)
    t.pump(1.5)
    n, mark = len(t.titles()), len(t.raw)
    t.send("/clear")
    cleared = t.wait(lambda x: b"\x1b[2J" in x.raw[mark:], 10)
    t.pump(3)
    ti = t.titles()
    info("2b", "/clear 後新增標題=%r；上分隔線仍顯示名稱=%s" % (ti[n:], "測試" in t.plain(mark)))
    check("2b", cleared and "測試" in t.plain(mark) and ti[-1] == WANT and all(clean(x) for x in ti) and not leaks(t, NAME),
          "/clear（沿用 --name）：畫面清除、標題維持過濾後的值 %r，沒有原樣序列=%s" % (ti[-1], leaks(t, NAME)))
    n = len(ti)
    t.send("/clear done")
    got = t.wait(lambda x: len(x.titles()) > n, 10)
    t.pump(1)
    ti = t.titles()
    check("2b2", got and all(clean(x) for x in ti) and not leaks(t, NAME), "/clear <name>：這條路徑有輸出標題 %r，沒有原樣序列=%s" % (ti[n:], leaks(t, NAME)))
    t.close()
    # /resume 選單：另一次啟動不帶 --name，選回剛才的會話
    t = Tty(c)
    t.ready()
    n, mark = len(t.titles()), len(t.raw)
    t.send("/resume")
    t.wait(lambda x: "測試" in x.plain(mark), 10)
    t.pump(1.5)
    menu = t.plain(mark)
    info("2c", "選單畫面=%s" % one(menu, 600))
    check("2c-menu", "測試" in menu and not leaks(t, NAME), "/resume 選單列出中文名稱，沒有原樣序列=%s" % leaks(t, NAME))
    rows = re.findall(r"\[(\d+)\] [^\[\r\n]*?測試", menu)
    if rows:
        t.send(rows[0])
    else:
        os.write(t.m, b"\r")
    got = t.wait(lambda x: len(x.titles()) > n, 10)
    t.pump(1)
    ti = t.titles()
    info("2c", "選取後畫面=%s" % one(t.plain(mark)[-600:], 600))
    check("2c", got and ti[-1] == WANT and not leaks(t, NAME), "/resume 選單選取：新增標題=%r，原樣序列=%s" % (ti[n:], leaks(t, NAME)))
    t.close()
    # 其他恢復路徑
    for tag, args in (("2d-c", ("-c",)), ):
        t = Tty(c, *args)
        t.ready()
        ti = t.titles()
        info(tag, "標題=%r" % ti)
        check(tag, all(clean(x) for x in ti) and not leaks(t, NAME), "-c：標題=%r，沒有原樣序列=%s" % (ti, leaks(t, NAME)))
        t.close()


def chinese():
    c = Case("zh")
    t = Tty(c, "--name", "修正登入 fix-auth")
    t.ready()
    check("3", t.titles()[-1:] == ["修正登入 fix-auth"], "中文名稱照常：%r" % t.titles())
    t.close()


par([lambda: single("esc", "AQ\x1bZB", "AQ ZB"), lambda: single("bel", "AQ\x07ZB", "AQ ZB"), lambda: single("st", "AQ\x1b\\ZB", "AQ \\ZB"),
     lambda: single("c1", "AQ\u009bZB", "AQ ZB"), lambda: single("bidi", "AQ\u202eZB", "AQ ZB"), lambda: single("zwsp", "AQ\u200bZB", "AQ ZB"),
     lambda: single("nl", "AQ\nZB", "AQ ZB"), lambda: single("tab", "AQ\tZB", "AQ ZB"), paths, chinese], 4)
finish()
PY
