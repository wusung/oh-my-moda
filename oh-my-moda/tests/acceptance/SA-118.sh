#!/usr/bin/env bash
# 驗收腳本 SA-118（REQ-109 Interrupt hook）。用法：bash <本檔> <沙盒路徑> <執行檔>
# 編號＝AC-109-0N。以 tmux 實際中斷進行中的 turn；stub 只送一部分回應就停住，或讓 Bash 工具跑 sleep。
# hook 把每次收到的 payload 各寫一檔，次數＝檔案數。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
python3 -I - "$SB" "$BIN" "$HERE" SA-118 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
import qa_lib
import glob
import signal

CLOSE = threading.Event()


class Hang(Exception):
    pass


class H(qa_lib.Handler):
    def do_POST(self):
        try:
            super().do_POST()
        except Hang:
            # 先送一部分回應再停住
            self.send_response(200)
            self.send_header("content-type", "text/event-stream")
            self.end_headers()
            self.close_connection = True
            m = {"id": "msg_h", "type": "message", "role": "assistant", "model": "moda", "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}
            try:
                for e, d in [("message_start", {"message": m}), ("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}}),
                             ("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": "QA-PARTIAL "}})]:
                    self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode())
                self.wfile.flush()
            except OSError:
                pass
            CLOSE.wait(100)


qa_lib.SERVER.RequestHandlerClass = H
HOOK = """#!/bin/bash
f=$(mktemp "%s/tmp.XXXXXX"); cat > "$f"; g=${f/tmp./$1.}; date +%%H:%%M:%%S.%%3N > "$g.time"; mv "$f" "$g"; [ "$1" = int ] || exit 0; %s
"""


class C(Case):
    def __init__(self, tag, tail="exit 0", nap=None, stop_id=None, env=None, home=None):
        self.nap = nap or "7%d.%d" % (os.getpid() % 100, abs(hash(tag)) % 100000)
        self.bash = "sleep %s & sleep %s" % (self.nap, self.nap)
        super().__init__(tag, self.answer, env=dict({"OMMD_TRUST_WORKSPACE": "1"}, **(env or {})))
        self.cap = self.d + "/cap"
        os.makedirs(self.cap)
        put(self.d + "/hook.sh", HOOK % (self.cap, tail))
        h = lambda n: [{"matcher": "*", "hooks": [{"type": "command", "command": "bash %s/hook.sh %s" % (self.d, n)}]}]
        put(self.home + "/.claude/settings.json", {"hooks": {"Interrupt": h("int"), "Stop": h("stop")}, "permissions": {"allow": ["Bash", "bash"]}})
        if home:
            self.env["HOME"] = home

    def answer(self, r):
        r["at"] = time.strftime("%H:%M:%S") + ".%03d" % (time.time() % 1 * 1000)
        if r["results"]:
            return {"text": "QA-TOOL-DONE"}
        words = re.findall(r"QA-(?:HANG|BASH|STOP|SAY\d)", r["last"])
        r["word"] = words[-1] if words else "other"
        if r["word"] == "QA-HANG":
            raise Hang()
        if r["word"] in ("QA-BASH", "QA-STOP"):
            return {"tool": [t for t in r["tools"] if t.lower() == "bash"][0], "input": {"command": self.bash, "description": "qa"}}
        if r["word"] == "QA-SAY3":
            time.sleep(3)
        return {"text": "ANSWER-" + r["word"][3:]}

    def tui(self):
        """直接執行 ommd，不包 timeout：timeout 會把 SIGINT 再轉送一次，一次 Ctrl+C 變兩次。finish() 會關掉 tmux 伺服器與裡面的行程。"""
        cmd = shlex.join(["env", "-i", *("%s=%s" % kv for kv in self.env.items() if kv[0] != "TERM"), "TERM=xterm-256color", BIN])
        with LOCK:
            self.tm("new-session", "-d", "-s", self.tag, "-x", "120", "-y", "40", "-c", self.proj, cmd, ";", "set-option", "-g", "remain-on-exit", "on")
        return self

    def got(self, w):
        return [r for r in self.reqs if r.get("word") == w]

    def hooks(self, n="int"):
        return [json.load(open(f)) for f in sorted(glob.glob(self.cap + "/%s.??????" % n), key=os.path.getmtime)]

    def evid(self):
        ts = [open(f).read().strip() for f in sorted(glob.glob(self.cap + "/int.*.time"), key=os.path.getmtime)]
        return "hook 次數=%d 時間=%s payload=%s；stub 請求=%s" % (len(self.hooks()), ts, json.dumps(self.hooks(), ensure_ascii=False), ["%s %s" % (r.get("word", "tool_result"), r.get("at")) for r in self.reqs])

    def naps(self):
        return until(lambda: False, 0) or subprocess.run(["pgrep", "-f", "^sleep " + re.escape(self.nap)], stdout=subprocess.PIPE).stdout.decode().split()

    def running(self):
        return [os.path.basename(p)[:-8] for p in glob.glob(self.env["HOME"] + "/.moda/interrupts/*.running")]

    def ready(self):
        self.tui()
        return self.wait(PROMPT, 30)

    def begin(self, word):
        """送出一句並等到 turn 確實在進行。"""
        self.key(word)
        return until(lambda: self.naps() if word == "QA-BASH" else self.got(word), 20) and (time.sleep(0.8) or bool(self.running()))

    def raw(self, *k):
        self.tm("send-keys", "-t", self.tag, *k)

    def next_ok(self, w="QA-SAY1"):
        self.key(w)
        return self.wait("ANSWER-" + w[3:], 20) and len(self.got(w)) == 1


def until(f, t):
    end = time.time() + t
    while True:
        v = f()
        if v or time.time() >= end:
            return v
        time.sleep(0.1)


def src(c):
    return [p.get("source") for p in c.hooks()]


def person(i, word, keys, channel):
    c = C("t" + i)
    up = c.ready() and c.begin(word)
    c.raw(*keys)
    until(c.hooks, 15)
    seen = c.wait("Interrupted", 10)
    time.sleep(1.5)
    n = src(c)
    check(i, up and seen and n == [{"type": "person", "channel": channel}] and c.hooks()[0].get("hook_event_name") == "Interrupt",
          "%s 進行中按 %s：turn 進行中=%s 畫面有 Interrupted=%s；%s" % (word, keys[0], bool(up), seen, c.evid()))
    left = until(lambda: not c.naps(), 5)
    ok = c.next_ok()
    check(i + "n", ok and left and len(c.hooks()) == 1, "中斷後下一句正常=%s、sleep 子程序已結束=%s、hook 仍為 1 次" % (ok, left))


def bg_start(c, word="QA-BASH"):
    with open(c.d + "/bg.out", "wb") as f:  # 接管線會等到背景工作結束才返回
        subprocess.run(["timeout", "30", BIN, "--bg", "-p", word], cwd=c.proj, env=c.env, stdin=subprocess.DEVNULL, stdout=f, stderr=subprocess.STDOUT)
    out = open(c.d + "/bg.out").read()
    until(lambda: c.naps() and c.running(), 20)
    time.sleep(0.5)
    m = re.search(r"[0-9a-f]{8}(?:-[0-9a-f-]{27})?", out)
    return out, (m.group(0) if m else "")


def stopper(tag, target, home):
    """真的另開一個 ommd session，由它的 Bash 工具執行 ommd stop <id>。"""
    b = C(tag, home=home)
    b.bash = "printenv OMMD_SESSION_ID; %s stop %s" % (shlex.quote(BIN), target)
    b.run("-p", "QA-STOP", t=40)
    out = text_of([r.get("content") for r in b.results])
    sid = re.search(r"[0-9a-f]{8}-[0-9a-f-]{27}", out)
    return b, (sid.group(0) if sid else ""), out


def session_bg(i, real, by_turn=False):
    c = C("t" + i)
    out, bid = bg_start(c)
    run_ids = c.running()
    if by_turn and run_ids:
        bid = run_ids[0]
    if real:
        _, sid, sout = stopper("s" + i, bid, c.home)
    else:
        p = subprocess.run(["timeout", "30", BIN, "stop", bid], env=c.env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        sid, sout = "unknown", p.stdout.decode()
    until(c.hooks, 8)
    time.sleep(1)
    want = [{"type": "session", "source_session": sid}]
    check(i, bid and run_ids and sid and src(c) == want, "--bg 工作 %s（執行中登記=%s）由%s停止：stop 輸出=%s；預期來源=%s；%s；殘留子程序=%s" % (
        bid, run_ids, "另一個 ommd session " if real else "沒有 OMMD_SESSION_ID 的 shell ", one(sout, 160), want, c.evid(), c.naps()))


def session_fg(i):
    c = C("t" + i)
    up = c.ready() and c.begin("QA-HANG")
    ids = c.running()
    _, sid, sout = stopper("s" + i, ids[0] if ids else "none", c.home)
    until(c.hooks, 8)
    time.sleep(1)
    check(i, up and sid and src(c) == [{"type": "session", "source_session": sid}] and c.next_ok(), "互動 session 的 turn 由另一個 ommd session 停止：stop 輸出=%s；%s" % (one(sout, 160), c.evid()))


def system(i, word):
    c = C("t" + i, env={"OMMD_TURN_TIMEOUT_SECS": "4"})
    c.ready()
    c.key(word)
    until(c.hooks, 20)
    seen = c.wait("Interrupted", 5)
    time.sleep(1)
    left = until(lambda: not c.naps(), 5)
    check(i, seen and left and src(c) == [{"type": "system", "reason": "timeout"}] and c.next_ok(), "OMMD_TURN_TIMEOUT_SECS=4、%s：%s" % (word, c.evid()))


def sigterm():
    c = C("t3c")
    p = subprocess.Popen([BIN, "-p", "QA-HANG"], cwd=c.proj, env=c.env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    until(lambda: c.got("QA-HANG") and c.running(), 20)
    time.sleep(0.5)
    p.send_signal(signal.SIGTERM)
    try:
        p.communicate(timeout=20)
    except subprocess.TimeoutExpired:
        p.kill()
    check("3c", p.returncode not in (0, None) and src(c) == [{"type": "system", "reason": "shutdown"}], "-p 執行中收到 SIGTERM：rc=%s；%s" % (p.returncode, c.evid()))


def normal():
    c = C("t4a")
    c.ready()
    ok = c.next_ok("QA-SAY1")
    until(lambda: c.hooks("stop"), 8)
    time.sleep(1.5)
    check("4a", ok and len(c.hooks("stop")) >= 1 and not c.hooks(), "正常完成：Stop hook 有執行 %d 次（證明 hook 有載入），Interrupt hook 0 次；%s" % (len(c.hooks("stop")), c.evid()))
    # ommd 沒有 turn 佇列；最接近的是執行中先打好、還沒按 Enter 的下一句：turn 正常完成後關閉 session 取消它
    c.key("QA-SAY3")
    until(lambda: c.got("QA-SAY3"), 15)
    c.raw("-l", "QA-SAY2")
    shown = c.wait("ANSWER-SAY3", 15) and until(lambda: not c.running(), 10) is True
    time.sleep(1)
    c.tm("kill-session", "-t", c.tag)
    time.sleep(1.5)
    check("4b", shown and not c.got("QA-SAY2") and not c.hooks(), "執行中先打好、尚未開始的下一句，turn 正常完成後關閉 session 取消：沒有送出、Interrupt hook 0 次；%s" % c.evid())
    c.ready()
    # 停在提示列、沒有 turn 的 session 被 ommd stop
    k = len(c.hooks("stop"))
    c.key("QA-SAY5")
    until(lambda: len(c.hooks("stop")) > k and not c.running(), 15)
    ids = [p.get("session_id") for p in c.hooks("stop")][-1:]
    p = subprocess.run(["timeout", "30", BIN, "stop", ids[0] if ids and ids[0] else "none"], env=c.env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    time.sleep(1.5)
    check("4c", ids and not c.hooks(), "對停在提示列、沒有進行中 turn 的 session 執行 ommd stop：rc=%s %s；Interrupt hook 0 次" % (p.returncode, one(p.stdout.decode(), 160)))


def cancel_key(i, key):
    c = C("t" + i)
    c.ready()
    c.key("QA-SAY3")
    until(lambda: c.got("QA-SAY3"), 15)
    c.raw("-l", "QA-SAY2")
    c.wait("ANSWER-SAY3", 15)
    until(lambda: not c.running(), 10)
    time.sleep(1)
    c.raw(key)
    time.sleep(1.5)
    a = len(c.got("QA-SAY2"))
    c.raw("Enter")
    time.sleep(2)
    info(i, "執行中先打好的下一句，turn 結束後按 %s：%s；Interrupt hook %d 次" % (key, "按下後就被送出" if a else "再按 Enter 仍被送出" if c.got("QA-SAY2") else "沒有送出", len(c.hooks())))


def queued():
    c = C("t4d")
    c.ready()
    c.begin("QA-HANG")
    c.key("QA-SAY2")
    time.sleep(1)
    c.raw("Escape")
    until(c.hooks, 15)
    ran = until(lambda: c.got("QA-SAY2"), 6)
    time.sleep(1)
    check("4d", src(c) == [{"type": "person", "channel": "keyboard"}], "執行中已按 Enter 排入下一句，再按 Esc：只有進行中的 turn 觸發 1 次；排入的那句之後%s；%s" % ("照常執行" if ran else "沒有執行", c.evid()))


def bad(i, tail, note):
    c = C("t" + i, tail=tail)
    up = c.ready() and c.begin("QA-BASH")
    before = c.naps()
    c.raw("Escape")
    until(c.hooks, 15)
    warned = c.wait(r"Interrupt hook (failed|exited 2)", 8)
    left = until(lambda: not c.naps(), 5)
    lock = c.running()
    time.sleep(1)
    tool_back = [r for r in c.reqs if r["results"]]
    scr = [l.strip() for l in c.screen().splitlines() if "Interrupt" in l]
    ok = c.next_ok()
    check(i, up and len(before) >= 2 and len(c.hooks()) == 1 and warned and left and not lock and not tool_back and ok,
          "%s：中斷前 sleep=%d 個、中斷後=%d 個、登記檔殘留=%s、工具結果沒有再送給模型=%s、下一句正常=%s；畫面=%s；%s" % (note, len(before), len(c.naps()), lock, not tool_back, ok, scr, c.evid()))


def docs():
    c = C("t6")
    c.run("hooks")
    a = c.out
    check("6a", c.rc == 0 and re.search(r"^\s+Interrupt\s", a, re.M) and '"hook_event_name":"Interrupt"' in a and all(re.search(r"^\s+%s\s" % s, a, re.M) for s in ("person", "session", "system")),
          "ommd hooks 列出 Interrupt、payload 範例與三種來源：%s" % one(a[a.find("Interrupt payload"):], 420))
    c.run("hooks", "--help")
    info("6b", "ommd hooks --help %s Interrupt（REQ 允許「或等效說明」）：rc=%s %s" % ("列出" if re.search(r"^\s+Interrupt\s", c.out, re.M) else "沒有列出", c.rc, one(c.out, 200)))


only = os.environ.get("QA_ONLY")
jobs = [lambda: person("1a", "QA-HANG", ["Escape"], "keyboard"), lambda: person("1b", "QA-BASH", ["Escape"], "keyboard"), lambda: person("1c", "QA-HANG", ["C-c"], "signal"), lambda: person("1d", "QA-BASH", ["C-c"], "signal"),
        lambda: session_fg("2a"), lambda: session_bg("2b", True), lambda: session_bg("2c", False), lambda: session_bg("2d", True, True), lambda: system("3a", "QA-HANG"), lambda: system("3b", "QA-BASH"), sigterm, normal, queued, lambda: cancel_key("4u", "C-u"), lambda: cancel_key("4v", "C-c"),
        lambda: bad("5a", "echo QA-HOOK-BROKE >&2; exit 1", "hook 以 1 結束"), lambda: bad("5b", "echo QA-HOOK-BROKE >&2; exit 2", "hook 以 2 結束"), docs]
if only:
    jobs = [j for j, n in zip(jobs, "1a 1b 1c 1d 2a 2b 2c 2d 3a 3b 3c 4a 4d 4u 4v 5a 5b 6".split()) if n in only.split(",")]
par(jobs, 4)
CLOSE.set()
finish()
PY
