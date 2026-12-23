#!/usr/bin/env bash
# 驗收腳本 D-020（defect；依據 backlog D-020 列的修法 (a)(b)(c) 與 /home/ubuntu/Workspace/oh-my-moda/handoff/ISSUE-3-utf8-input-defect.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。互動輸入遇到非法 UTF-8 不得結束工作階段。約 15 秒。
# 2026-12-23 改寫：原腳本沒有 stub 與模型，只看有沒有印出錯誤，也沒有驗 IUTF8 旗標與後續輸入能否送出；
#   改為 PTY＋127.0.0.1 stub，直接讀 termios，並以 strace 注入 tcsetattr 失敗（沒有 strace 時該條記 SKIP）。
# 3a、3b（-p 收到非 UTF-8 內容）只記錄、不計分：PM 裁決 2026-12-23 另立 D-167。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-020 <<'PY'
import fcntl, pty, select, shutil, struct, sys, termios
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
IUTF8 = 0o40000
class Pty:
    """有控制終端的 PTY；啟動前先關閉 IUTF8。"""
    def __init__(self, tag, pre=()):
        self.c = Case(tag); self.m, s = pty.openpty(); self.buf = b""
        fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0)); self.flag(False)
        self.before = self.iutf8()
        self.p = subprocess.Popen([*pre, BIN], cwd=self.c.proj, env=dict(self.c.env, TERM="xterm-256color"), stdin=s, stdout=s, stderr=s,
                                  start_new_session=True, preexec_fn=lambda: fcntl.ioctl(0, termios.TIOCSCTTY, 0)); os.close(s)
    def iutf8(self): return bool(termios.tcgetattr(self.m)[0] & IUTF8)
    def flag(self, on):
        t = termios.tcgetattr(self.m); t[0] = t[0] | IUTF8 if on else t[0] & ~IUTF8; termios.tcsetattr(self.m, termios.TCSANOW, t)
    def pump(self, t):
        end = time.time() + t
        while time.time() < end:
            if select.select([self.m], [], [], 0.05)[0]:
                try: self.buf += os.read(self.m, 65536)
                except OSError: return
    def text(self, n=0): return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", self.buf[n:].decode("utf-8", "replace")).replace("\r", "")
    def until(self, f, t=15):
        end = time.time() + t
        while time.time() < end:
            self.pump(0.1)
            if f(): return True
        return False
    def ready(self):
        """輸入提示在畫面某列的行首。SA-210 的版面用游標定位（CSI 列;1H）畫輸入列，先換成換行再找；只影響這裡，text() 不變。"""
        line = lambda: re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", re.sub(r"\x1b\[\d+;1H", "\n", self.buf.decode("utf-8", "replace"))).replace("\r", "")
        return self.until(lambda: re.search(r"^[>❯] ", line(), re.M), 25)
    def send(self, b): os.write(self.m, b)
    def said(self, mark):
        """送出一行正常文字，回傳 stub 收到的該則輸入；沒收到為 None。"""
        n = len(self.c.reqs); self.send(mark.encode() + b"\n")
        self.until(lambda: len(self.c.reqs) > n, 10); self.pump(1)
        return self.c.reqs[n]["last"].strip().split("\n")[-1] if len(self.c.reqs) > n else None
    def quit(self):
        if self.p.poll() is None:
            self.send(b"/exit\n"); self.until(lambda: self.p.poll() is not None, 8)
        rc = self.p.poll()
        if rc is None: self.p.kill()
        put(self.c.d + "/pty.txt", self.text()); return rc
WARN = "not valid UTF-8"
def bad_line(i, tag, data, off, warn=True):
    """warn=False：有沒有警告都可以。#1b 依 PM 裁決（2026-12-23，d2a67b9df）：v0.9.0 以前該行含壞位元組會警告；v0.10.0 起輸入列刪掉整個字，該行是空的。"""
    x = Pty(tag)
    if not x.ready(): return check(i, False, "沒有出現輸入提示：" + x.text()[-300:])
    if off: x.flag(False)
    pre = x.iutf8(); n = len(x.buf); r0 = len(x.c.reqs); x.send(data); x.pump(2)
    got = x.text(n); alive = x.p.poll() is None; sent = len(x.c.reqs) - r0
    after = x.said("QA-AFTER-" + tag) if alive else None; rc = x.quit()
    check(i, alive and (WARN in got or not warn) and "Error reading input" not in got and sent == 0 and after == "QA-AFTER-" + tag and rc == 0,
          "輸入 %s（當下 IUTF8=%s）→ 工作階段存活=%s、有警告=%s（%s）、該行送出請求 %d 則、之後輸入 stub 收到=%r、/exit rc=%s；輸出：%s" % (data.hex(), pre, alive, WARN in got, "必須有" if warn else "不計分", sent, after, rc, one(got, 260)))
def flags():
    x = Pty("flag"); ok = x.ready(); now = x.iutf8()
    check("2a", ok and not x.before and now, "啟動前 IUTF8=%s，出現提示後 IUTF8=%s" % (x.before, now))
    got = x.said("中\x7fQA-BS") if ok else None; rc = x.quit()
    check("1c", got == "QA-BS" and WARN not in x.text() and rc == 0, "issue #3 原步驟（啟動時無 IUTF8，輸入「中」、退格、再輸入 QA-BS）→ stub 收到=%r、rc=%s" % (got, rc))
def inject():
    if not shutil.which("strace"): return print("SKIP 2b 沒有 strace，無法讓 tcsetattr 失敗", flush=True)
    def calls(f):
        L = [l.split(None, 1) for l in open(f, errors="replace") if "ioctl(" in l]
        return [l[1] for l in L if l[0] == L[0][0]]
    a = Pty("tr1", ["strace", "-f", "-o", ROOT + "/tr1.log", "-e", "trace=ioctl"]); a.ready(); a.quit()
    k = next((i + 1 for i, l in enumerate(calls(ROOT + "/tr1.log")) if re.search(r"ioctl\(0, TCSETS", l)), 0)
    if not k: return check("2b", False, "strace 沒有看到對 stdin 的 tcsetattr（TCSETS）")
    b = Pty("tr2", ["strace", "-f", "-o", ROOT + "/tr2.log", "-e", "trace=ioctl", "-e", "inject=ioctl:error=EPERM:when=%d" % k])
    ok = b.ready(); now = b.iutf8(); got = b.said("QA-INJ") if ok else None; rc = b.quit()
    inj = [l.strip() for l in open(ROOT + "/tr2.log", errors="replace") if "INJECTED" in l and "TCSETS" in l]
    check("2b", bool(inj) and not now and got == "QA-INJ" and rc == 0, "tcsetattr 注入失敗（%s）→ IUTF8=%s，仍可輸入，stub 收到=%r、rc=%s" % (one(inj[:1], 120), now, got, rc))
def nontty():
    # 不可用 timeout 命令包住：uutils 的 timeout 自己就會拒絕非 UTF-8 參數（rc=125），ommd 根本沒有執行
    def go(tag, args, data):
        c = Case(tag); p = subprocess.run([BIN.encode(), *args], cwd=c.proj, env=c.env, input=data, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=30)
        return c, p.returncode, p.stdout.decode("utf-8", "replace"), p.stderr.decode("utf-8", "replace")
    for i, tag, args, data in [("3a", "arg", [b"-p", b"\xff\xfe\xe4\xb8\xad"], b""), ("3b", "pin", [b"-p"], b"QA \xe4\xb8\n"), ("3c", "int", [b"--interactive"], b"\xe4\xb8\nQA-NEXT\n")]:
        c, rc, out, err = go(tag, args, data)
        ok = bool(rc != 0 and re.search(r"utf-?8", err, re.I) and not c.reqs); f = (lambda n, ok, m: info(n, "（D-167，不計分）成立=%s；%s" % (ok, m))) if i in ("3a", "3b") else check
        f(i, ok, "非 TTY %s、stdin=%s → rc=%s、送出請求 %d 則；stderr：%s" % (" ".join(repr(x)[2:-1] for x in args), data.hex() or "空", rc, len(c.reqs), one(err, 220)))
    c, rc, out, err = go("ok", [b"-p"], "QA 中文\n".encode())
    check("3d", rc == 0 and len(c.reqs) == 1 and "QA 中文" in c.reqs[0]["last"], "對照：同一路徑輸入合法 UTF-8 → rc=%s、stub 收到=%r" % (rc, c.reqs[0]["last"][-40:] if c.reqs else None))
par([lambda: bad_line("1a", "raw", b"\xe4\xb8\n", False), lambda: bad_line("1b", "bs", "中\x7f\n".encode(), True, warn=False), flags, nontty], 4)
inject()
finish()
PY
