#!/usr/bin/env bash
# 驗收腳本 SA-118（REQ-109 Interrupt hook；D-188 修訂後的 payload）。用法：bash <本檔> <沙盒路徑> <執行檔>
# 編號＝AC-109-0N（02a～02e 為 AC-109-02 各分項；9x、13 是同一套情境順帶驗的 AC-109-09、13）。
# 以 tmux 實際中斷進行中的 turn；stub 只送一部分回應就停住，或讓 Bash 工具跑 sleep。
# hook 把每次收到的 payload 各寫一檔，次數＝檔案數。07、08、12、14、15（PM 2027-01-01 加驗）在後段。
# 4n、2d 的 turn session id 依 PM 2027-01-01 修訂後的 AC-109-04（回答 n 觸發 1 次）與 AC-109-02(d)（只用 id、前綴）。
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
    def __init__(self, tag, tail="exit 0", env=None, home=None, allow=True, args=(), matcher="*"):
        self.nap = "7%d.%d" % (os.getpid() % 100, abs(hash(tag)) % 100000)
        self.bash = "sleep %s & sleep %s" % (self.nap, self.nap)
        self.args = list(args)
        super().__init__(tag, self.answer, env=dict({"OMMD_TRUST_WORKSPACE": "1"}, **(env or {})))
        self.cap = self.d + "/cap"
        os.makedirs(self.cap)
        put(self.d + "/hook.sh", HOOK % (self.cap, tail))
        h = lambda n: [{"matcher": "*", "hooks": [{"type": "command", "command": "bash %s/hook.sh %s" % (self.d, n)}]}]
        s = {"hooks": {"Interrupt": h("int"), "Stop": h("stop")}}
        if matcher != "*":
            # 受測組換成指定 matcher（None＝省略）；另加一組 "*" 寫 ctl，證明中斷事件確實發生（兩組只差 matcher 與輸出檔名）
            g = s["hooks"]["Interrupt"][0]
            if matcher is None:
                del g["matcher"]
            else:
                g["matcher"] = matcher
            s["hooks"]["Interrupt"] = [g] + h("ctl")
        if allow:
            s["permissions"] = {"allow": ["Bash", "bash"]}
        put(self.home + "/.claude/settings.json", s)
        if home:
            self.env["HOME"] = home

    def answer(self, r):
        r["at"] = time.strftime("%H:%M:%S") + ".%03d" % (time.time() % 1 * 1000)
        # ommd 會把中斷後留下的 tool_result 與下一句併成同一則 user 訊息：有新的 QA-SAY 文字區塊時按新的一句處理
        last = r["req"]["messages"][-1].get("content")
        say = re.findall(r"QA-SAY\d", " ".join(b.get("text", "") for b in last if isinstance(b, dict) and b.get("type") == "text")) if isinstance(last, list) else []
        if r["results"]:
            if not say:
                return {"text": "QA-TOOL-DONE"}
            r["word"] = say[-1]
            return {"text": "ANSWER-" + r["word"][3:]}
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
        cmd = shlex.join(["env", "-i", *("%s=%s" % kv for kv in self.env.items() if kv[0] != "TERM"), "TERM=xterm-256color", BIN, *self.args])
        with LOCK:
            self.tm("new-session", "-d", "-s", self.tag, "-x", "120", "-y", "40", "-c", self.proj, cmd, ";", "set-option", "-g", "remain-on-exit", "on")
        return self

    def got(self, w):
        return [r for r in self.reqs if r.get("word") == w]

    def hooks(self, n="int"):
        return [json.load(open(f)) for f in sorted(glob.glob(self.cap + "/%s.??????" % n), key=os.path.getmtime)]

    def evid(self):
        return "hook 次數=%d payload=%s；stub 請求=%s" % (len(self.hooks()), json.dumps([core(p) for p in self.hooks()], ensure_ascii=False), [r.get("word", "tool_result") for r in self.reqs])

    def naps(self):
        return subprocess.run(["pgrep", "-f", "^sleep " + re.escape(self.nap)], stdout=subprocess.PIPE).stdout.decode().split()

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

    def cli(self, *a):
        p = subprocess.run(["timeout", "30", BIN, *a], cwd=self.proj, env=self.env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        return p.returncode, p.stdout.decode("utf-8", "replace")

    def status(self, bid):
        return next((one(l, 120) for l in self.cli("agents")[1].splitlines() if bid in l), "（agents 沒有此 ID）")


def core(p):
    """AC：「值為」指 JSON 欄位完全相等；只取 source／reason／via／ommd_*。"""
    return {k: v for k, v in p.items() if k in ("source", "reason", "via") or k.startswith("ommd_")}


def cores(c):
    return [core(p) for p in c.hooks()]


def until(f, t):
    end = time.time() + t
    while True:
        v = f()
        if v or time.time() >= end:
            return v
        time.sleep(0.1)


USER_KEY = {"source": "user", "reason": "stop", "via": "terminal"}


def person(i, word, keys):
    c = C("t" + i)
    up = c.ready() and c.begin(word)
    c.raw(*keys)
    until(c.hooks, 15)
    seen = c.wait("Interrupted", 10)
    time.sleep(1.5)
    stops = len(c.hooks("stop"))
    check(i, up and seen and cores(c) == [USER_KEY] and c.hooks()[0].get("hook_event_name") == "Interrupt" and stops == 0,
          "%s 進行中按 %s：turn 進行中=%s Interrupted=%s Stop hook=%d 次；%s" % (word, keys[0], bool(up), seen, stops, c.evid()))
    left = until(lambda: not c.naps(), 5)
    ok = c.next_ok()
    check(i + "n", ok and left and len(c.hooks()) == 1, "中斷後下一句正常=%s、sleep 子程序已結束=%s、Interrupt hook 仍為 1 次" % (ok, left))


def bg_start(c, word="QA-BASH", wait=True):
    with open(c.d + "/bg.out", "wb") as f:  # 接管線會等到背景工作結束才返回
        subprocess.run(["timeout", "30", BIN, "--bg", word], cwd=c.proj, env=c.env, stdin=subprocess.DEVNULL, stdout=f, stderr=subprocess.STDOUT)
    out = open(c.d + "/bg.out").read()
    if wait:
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


def stop_fg(i, by_session):
    c = C("t" + i)
    up = c.ready() and c.begin("QA-HANG")
    ids = c.running()
    tid = ids[0] if ids else "none"
    if by_session:
        _, sid, sout = stopper("s" + i, tid, c.home)
        want = {"source": "session", "reason": "stop", "ommd_source_session": sid}
    else:
        sid, sout = "-", c.cli("stop", tid)[1]
        want = {"source": "user", "reason": "stop"}
    until(c.hooks, 8)
    time.sleep(1)
    check(i, up and sid and cores(c) == [want] and c.next_ok(), "AC-109-02(%s) 停止互動 session 的 turn：stop 輸出=%s；預期=%s；%s" % ("a" if by_session else "b", one(sout, 120), want, c.evid()))


FORMS = ("id", "prefix", "turn")


def stop_bg(i, active, rounds=10):
    """AC-109-02(c)（turn 進行中）與 (d)（沒有進行中 turn）：要求方 session／shell × 三種 id，各 rounds 次。"""
    for req in ("session", "shell"):
        for form in FORMS if active else FORMS[:2]:
            bad_runs, sample = [], ""
            for n in range(rounds):
                tag = "%s%s%s%d" % (i, req[1], form[0], n)
                c = C("t" + tag)
                if active:
                    out, bid = bg_start(c)
                    ids = c.running()
                    tid = ids[0] if ids else ""
                    pre_ok = bool(bid and tid and c.naps())
                else:
                    out, bid = bg_start(c, "QA-SAY1", wait=False)
                    until(lambda: c.hooks("stop") and not c.running(), 20)
                    time.sleep(0.5)
                    tid = (c.hooks("stop") or [{}])[0].get("session_id", "")
                    pre_ok = bool(bid and tid and c.got("QA-SAY1") and not c.running())
                before = c.status(bid)
                target = {"id": bid, "prefix": bid[:5], "turn": tid}[form] or "none"
                if req == "session":
                    _, _, sout = stopper("s" + tag, target, c.home)
                else:
                    sout = c.cli("stop", target)[1]
                left = until(lambda: not c.naps(), 8)
                time.sleep(1.5)
                after = c.status(bid)
                good = pre_ok and not c.hooks() and left and re.search(r"\bstopped\b", after)
                sample = "stop 前=[%s] 後=[%s] stop 輸出=%s" % (before, after, one(sout, 100))
                if not good:
                    bad_runs.append("#%d 前置=%s hook=%d 子程序清空=%s %s" % (n, pre_ok, len(c.hooks()), left, sample))
                    if not left:
                        c.cli("stop", bid)
            check("%s-%s-%s" % (i, req, form), not bad_runs, "AC-109-02(%s) %s 以 %s 停止 --bg，%d 次：不符 %d 次；末次 %s；%s" % (
                "c" if active else "d", "另一個 session" if req == "session" else "shell", form, rounds, len(bad_runs), sample, bad_runs[:2]))


def bg_control():
    c = C("t2x", env={"OMMD_TURN_TIMEOUT_SECS": "4"})
    out, bid = bg_start(c)
    until(c.hooks, 20)
    time.sleep(1)
    check("2-對照", cores(c) == [{"source": "system", "reason": "other", "ommd_reason": "timeout"}], "同一設定的 --bg 工作改由逾時中斷：hook 有執行（證明背景工作載入 hook、偵測有效）；%s" % c.evid())
    c.cli("stop", bid)


def respawn(i, rounds=3):
    res = []
    for n in range(rounds):
        c = C("t%s%d" % (i, n))
        out, bid = bg_start(c)
        old, nreq = set(c.naps()), len(c.reqs)
        pid0 = c.status(bid)
        rc, rout = c.cli("respawn", bid)
        gone = until(lambda: not (old & set(c.naps())), 8)
        again = until(lambda: len(c.reqs) > nreq, 15)
        time.sleep(1)
        st = c.status(bid)
        res.append((bool(old) and rc == 0 and gone and not c.hooks() and st != pid0,
                    "rc=%s「%s」舊 sleep %d 個、已清=%s、重啟後新請求=%s、hook=%d、前=[%s] 後=[%s]" % (rc, one(rout, 80), len(old), gone, bool(again), len(c.hooks()), pid0, st)))
        c.cli("stop", bid)
        until(lambda: not c.naps(), 8)
    check(i, all(a for a, _ in res), "AC-109-02(e) respawn %d 次；%s" % (rounds, [b for _, b in res]))


TIMEOUT = {"source": "system", "reason": "other", "ommd_reason": "timeout"}


def system(i, word):
    c = C("t" + i, env={"OMMD_TURN_TIMEOUT_SECS": "4"})
    c.ready()
    c.key(word)
    until(c.hooks, 20)
    seen = c.wait("Interrupted", 5)
    time.sleep(1)
    left = until(lambda: not c.naps(), 5)
    check(i, seen and left and cores(c) == [TIMEOUT] and c.next_ok(), "互動 OMMD_TURN_TIMEOUT_SECS=4、%s：%s" % (word, c.evid()))


def system_p():
    c = C("t3p", env={"OMMD_TURN_TIMEOUT_SECS": "4"})
    c.run("-p", "QA-HANG", t=40)
    time.sleep(1)
    check("3p", c.got("QA-HANG") and cores(c) == [TIMEOUT], "-p OMMD_TURN_TIMEOUT_SECS=4：rc=%s；%s" % (c.rc, c.evid()))


def signal_p(i, sig):
    c = C("t" + i)
    p = subprocess.Popen([BIN, "-p", "QA-BASH"], cwd=c.proj, env=c.env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True)
    up = until(lambda: c.naps() and c.running(), 20)
    time.sleep(0.5)
    p.send_signal(sig)
    try:
        p.communicate(timeout=20)
        ended = True
    except subprocess.TimeoutExpired:
        p.kill()
        ended = False
    left = until(lambda: not c.naps(), 5)
    check(i, up and ended and left and not c.hooks(), "AC-109-09 -p 送 %s：rc=%s 結束=%s 子程序清空=%s；%s" % (sig.name, p.returncode, ended, left, c.evid()))


def signal_tui(i, sig):
    c = C("t" + i)
    up = c.ready() and c.begin("QA-BASH")
    pid = c.tm("display-message", "-p", "-t", c.tag, "#{pane_pid}").strip()
    comm = open("/proc/%s/comm" % pid).read().strip()
    if comm.startswith("ommd"):
        os.kill(int(pid), sig)
    ended = until(lambda: c.tm("display-message", "-p", "-t", c.tag, "#{pane_dead}").strip() == "1", 20)
    left = until(lambda: not c.naps(), 5)
    time.sleep(1)
    check(i, up and comm.startswith("ommd") and ended and left and not c.hooks(), "AC-109-09 互動送 %s 給 %s：結束=%s 子程序清空=%s；%s" % (sig.name, comm, ended, left, c.evid()))


def normal():
    c = C("t4a")
    c.ready()
    ok = c.next_ok("QA-SAY1")
    until(lambda: c.hooks("stop"), 8)
    time.sleep(1.5)
    check("4a", ok and len(c.hooks("stop")) >= 1 and not c.hooks(), "正常完成：Stop hook %d 次（hook 有載入），Interrupt hook 0 次；%s" % (len(c.hooks("stop")), c.evid()))
    # 執行中先打好、還沒按 Enter 的下一句：turn 正常完成後關閉 session 取消它
    c.key("QA-SAY3")
    until(lambda: c.got("QA-SAY3"), 15)
    c.raw("-l", "QA-SAY2")
    shown = c.wait("ANSWER-SAY3", 15) and until(lambda: not c.running(), 10) is True
    time.sleep(1)
    c.tm("kill-session", "-t", c.tag)
    time.sleep(1.5)
    check("4b", shown and not c.got("QA-SAY2") and not c.hooks(), "尚未開始的下一句，turn 正常完成後關閉 session 取消：沒有送出、Interrupt hook 0 次；%s" % c.evid())
    c.ready()
    # 停在提示列、沒有 turn 的 session 被 ommd stop
    k = len(c.hooks("stop"))
    c.key("QA-SAY5")
    until(lambda: len(c.hooks("stop")) > k and not c.running(), 15)
    ids = [p.get("session_id") for p in c.hooks("stop")][-1:]
    rc, out = c.cli("stop", ids[0] if ids and ids[0] else "none")
    time.sleep(1.5)
    check("4c", ids and not c.hooks(), "停在提示列的 session 執行 ommd stop：rc=%s %s；Interrupt hook 0 次" % (rc, one(out, 160)))


def permission(i, keys):
    c = C("t" + i, allow=False)
    c.ready()
    c.key("QA-BASH")
    asked = c.wait(r"\[y/n\]|\d\. No\b", 20)
    time.sleep(1)
    s = c.screen()
    prompt = [l.strip() for l in s.splitlines() if re.search(r"\[y/n\]|\d\. |Allow|proceed", l)][-6:]
    if keys:
        c.raw(*keys)
        sent = keys[0]
    elif "[y/n]" in s:
        sent = "n"
        c.key("n")
    else:
        sent = re.findall(r"(\d)\. No\b", s)[-1]
        c.key(sent)
    time.sleep(4)
    ran = bool(c.naps())
    scr = [l.strip() for l in c.screen().splitlines() if "Interrupt" in l]
    if keys:
        check(i, asked and not ran and cores(c) == [{"source": "user", "reason": "permission_denied", "via": "terminal"}],
              "AC-109-13 權限提示按 %s：工具執行=%s；%s" % (sent, ran, c.evid()))
    else:
        check(i, asked and not ran and cores(c) == [{"source": "user", "reason": "permission_denied", "via": "terminal"}],
              "AC-109-04 權限提示回答 n（送 %s）：提示=%s；工具執行=%s 畫面=%s；%s" % (sent, prompt, ran, scr, c.evid()))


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
    check("4d", cores(c) == [USER_KEY], "執行中已按 Enter 排入下一句，再按 Esc：只有進行中的 turn 觸發 1 次；排入的那句之後%s；%s" % ("照常執行" if ran else "沒有執行", c.evid()))


def bad(i, tail, note):
    log = "%s/t%s.debug.log" % (ROOT, i)
    c = C("t" + i, tail=tail, args=["--debug-file", log])
    up = c.ready() and c.begin("QA-BASH")
    before = c.naps()
    c.raw("Escape")
    until(c.hooks, 15)
    time.sleep(3)
    s = c.screen()
    shown = [l.strip() for l in s.splitlines() if re.search(r"QA-HOOK|hook", l, re.I)]
    left = until(lambda: not c.naps(), 5)
    lock = c.running()
    tool_back = [r for r in c.reqs if r["results"]]
    ok = c.next_ok()
    dbg = [one(l, 220) for l in open(log).read().splitlines() if re.search(r"\[interrupt\]|Interrupt hook", l)] if os.path.exists(log) else []
    failed = any(re.search(r"fail|exit|code|QA-HOOK", l, re.I) for l in dbg)
    check(i, up and len(before) >= 2 and len(c.hooks()) == 1 and "Interrupted" in s and not shown and left and not lock and not tool_back and ok and failed,
          "AC-109-05 %s：中斷前 sleep=%d、後=%d、登記檔殘留=%s、工具結果沒有再送=%s、下一句正常=%s、畫面的 hook 訊息=%s；debug log=%s；%s" % (note, len(before), len(c.naps()), lock, not tool_back, ok, shown, dbg[:3], c.evid()))


def docs():
    c = C("t6")
    c.run("hooks")
    a = c.out
    need = [r"^\s+Interrupt\s", r'"hook_event_name":\s*"Interrupt"', r'"source":\s*"user"', r"\bsession\b", r"\bsystem\b", r'"reason":\s*"stop"', r"permission_denied", r"\bother\b", r"terminal", r"ommd_source_session", r"ommd_reason"]
    miss = [n for n in need if not re.search(n, a, re.M)]
    old = [l.strip() for l in a.splitlines() if re.search(r"\bperson\b|channel", l)]
    check("6", c.rc == 0 and not miss and not old, "ommd hooks：缺=%s 舊格式行=%s；%s" % (miss, old[:4], one(a[a.find("Interrupt"):], 500)))


def interrupt_with(i, matcher, run, warn=None, at_start=True, twice=False):
    """AC-109-07／08：warn＝警告行必須含的字串清單（None＝不得有警告）；at_start＝須在載入時就出現（AC-109-08）。
    twice：中斷兩次，確認警告仍只有一次（FR-109-09「警告一次」）。"""
    c = C("t" + i, matcher=matcher)
    up = c.ready()
    time.sleep(1)
    at_load = c.screen()
    up = up and c.begin("QA-HANG")
    c.raw("Escape")
    until(lambda: c.hooks("ctl") if matcher != "*" else c.hooks(), 15)
    c.wait("Interrupted", 8)
    time.sleep(3)
    rounds = 1
    if twice:
        rounds = 2
        c.key("again QA-HANG")
        until(lambda: len(c.got("QA-HANG")) == 2 and c.running(), 20)
        time.sleep(0.8)
        c.raw("Escape")
        until(lambda: len(c.hooks("ctl")) == 2, 15)
        time.sleep(3)
    n, ctl = len(c.hooks()), len(c.hooks("ctl")) if matcher != "*" else 1
    lines = lambda s: [l.strip() for l in s.splitlines() if re.search(r"matcher|regex|regular expression|正規", l, re.I)]
    w0, w1 = lines(at_load), lines(c.screen())
    good = up and ctl == rounds and n == (1 if run else 0)
    if warn is not None:
        good = good and len(w1) == 1 and all(x in w1[0] for x in warn) and (not at_start or len(w0) == 1)
    else:
        good = good and not w1
    check(i, good, "matcher=%s 預期%s：受測 hook %d 次、對照組 * %d 次；啟動時警告行數=%d、中斷 %d 次後的警告=%s" % (json.dumps(matcher), "執行" if run else "不執行", n, ctl, len(w0), rounds, [re.sub(r"^warning: \S+settings\.json: ", "", w) for w in w1]))


M7 = [("user", True, None), ("user|system", True, None), ("user, system", True, None), ("^us", True, None), ("*", True, None), ("", True, None),
      (None, True, None), ("us", False, ['"us"']), ("User", False, ['"User"']), ("session", False, None), ("[", False, ["["])]


def m7():
    # us、User 不是中斷來源，依 usage.md／FR-109-14 會有警告；"[" 只要求警告一次，不限時點（AC-109-07、FR-109-09）
    for k, (m, run, warn) in enumerate(M7):
        interrupt_with("7-%02d" % k, m, run, warn, at_start=False, twice=(m == "["))


def m8():
    interrupt_with("8a", "person", False, ["person", "user"])
    interrupt_with("8b", "person|user", True, ["person", "user"])


def no_wait(i="12", nap=7):
    """nap=0 是對照組：只差 hook 不 sleep，下一句應在 Esc 後約 1 秒就送達。"""
    c = C("t" + i, tail='sleep %d; date +%%s.%%N > "${g%%/*}/done"' % nap)
    orig = c.answer
    seen = {}

    def ans(r):
        if "QA-SAY1" in r["last"]:
            seen.setdefault("say", time.time())
        return orig(r)

    qa_lib.ANSWER[c.tag] = ans
    up = c.ready() and c.begin("QA-HANG")
    esc = time.time()
    c.raw("Escape")
    time.sleep(1)
    c.key("QA-SAY1")
    ok = c.wait("ANSWER-SAY1", 15)
    until(lambda: os.path.exists(c.cap + "/done"), 15)
    done = float(open(c.cap + "/done").read()) if os.path.exists(c.cap + "/done") else 0
    say = seen.get("say", 0)
    good = up and ok and say and done and len(c.hooks()) == 1 and (say < done and done - esc >= 7 if nap else say - esc < 3)
    check(i, good, "hook sleep %d：Esc 後 %.1f 秒 stub 收到下一句、%.1f 秒 hook 跑完；回覆顯示=%s hook=%d 次" % (nap, say - esc, done - esc, ok, len(c.hooks())))


def jq_compat():
    u = open("/home/ubuntu/Workspace/oh-my-moda/docs/usage.md").read()
    m = re.search(r"jq -r '(\.source \| if type[^']*)'", u)
    req = '.source | if type == "object" then (if .type == "person" then "user" else .type end) else . end'
    cases = [({"type": "person", "channel": "keyboard"}, "user"), ({"type": "session", "source_session": "x"}, "session"), ({"type": "system", "reason": "timeout"}, "system"),
             ("user", "user"), ("session", "session"), ("system", "system")]
    out = [subprocess.run(["jq", "-r", req], input=json.dumps({"source": s}).encode(), stdout=subprocess.PIPE).stdout.decode().strip() for s, _ in cases]
    # 對照：拿掉轉換（只取 .source）時，舊格式 person 不會變成 user
    ctl = subprocess.run(["jq", "-rc", ".source"], input=json.dumps({"source": cases[0][0]}).encode(), stdout=subprocess.PIPE).stdout.decode().strip()
    check("14", out == [w for _, w in cases] and ctl != "user" and m and m.group(1) == req,
          "FR-109-14 jq 指令（usage.md 與 REQ 一致=%s）：舊三種＋新三種輸出=%s；對照只取 .source=%s" % (bool(m and m.group(1) == req), out, ctl))


def cc_example():
    c = C("t15")
    cmd = "jq -c '{source, reason}'"
    put(c.home + "/.claude/settings.json", {"hooks": {"Interrupt": [{"matcher": "user", "hooks": [{"type": "command", "command": cmd}]}]}})
    # 指令字串不改；以 PATH 前置的 jq 包裝把它的 stdout 另存一份
    shim, log = c.d + "/bin/jq", c.d + "/jq.out"
    put(shim, '#!/bin/sh\n%s "$@" | tee -a %s\n' % (shutil.which("jq"), log))
    os.chmod(shim, 0o755)
    c.env["PATH"] = c.d + "/bin:" + c.env["PATH"]
    up = c.ready() and c.begin("QA-HANG")
    before = os.path.exists(log)
    c.raw("Escape")
    until(lambda: os.path.exists(log), 15)
    time.sleep(2)
    got = open(log).read().strip() if os.path.exists(log) else ""
    check("15", up and not before and got == '{"source":"user","reason":"stop"}', "CC 範例（matcher user、%s）：按 Esc 前有輸出=%s；按後輸出=%s" % (cmd, before, got))


only = os.environ.get("QA_ONLY")
table = [("1a", lambda: person("1a", "QA-HANG", ["Escape"])), ("1b", lambda: person("1b", "QA-BASH", ["Escape"])),
         ("1c", lambda: person("1c", "QA-HANG", ["C-c"])), ("1d", lambda: person("1d", "QA-BASH", ["C-c"])),
         ("2a", lambda: stop_fg("2a", True)), ("2b", lambda: stop_fg("2b", False)), ("2c", lambda: stop_bg("2c", True)), ("2d", lambda: stop_bg("2d", False)),
         ("2x", bg_control), ("2e", lambda: respawn("2e")),
         ("3a", lambda: system("3a", "QA-HANG")), ("3b", lambda: system("3b", "QA-BASH")), ("3p", system_p),
         ("9a", lambda: signal_p("9a", signal.SIGTERM)), ("9b", lambda: signal_p("9b", signal.SIGINT)),
         ("9c", lambda: signal_tui("9c", signal.SIGTERM)), ("9d", lambda: signal_tui("9d", signal.SIGHUP)),
         ("4a", normal), ("4n", lambda: permission("4n", None)), ("13", lambda: permission("13", ["C-c"])), ("4d", queued),
         ("5a", lambda: bad("5a", "echo QA-HOOK-BROKE >&2; echo QA-HOOK-OUT; exit 1", "hook 以 1 結束")),
         ("5b", lambda: bad("5b", "echo QA-HOOK-BROKE >&2; echo QA-HOOK-OUT; exit 2", "hook 以 2 結束")), ("6", docs),
         ("7", m7), ("8", m8), ("12", no_wait), ("12-ctl", lambda: no_wait("12ctl", 0)), ("14", jq_compat), ("15", cc_example)]
par([j for n, j in table if not only or n in only.split(",")], 4)
CLOSE.set()
finish()
PY
