#!/usr/bin/env bash
# 驗收腳本 SA-346 批次 4b（REQ：docs/requirements/sa/REQ-309-hook-events.md）。範圍只含 PR #1122：SessionEnd hook。
# 批次 4a（SessionStart，PR #1105）在 SA-346.sh；本檔另立，不覆蓋原案例。不在本批：SIGTERM／SIGHUP、prompt_id。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 2～3 分鐘（含 60／70 秒預算案例）。需要 tmux。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-346-4b <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

HOOK = ROOT + "/hook.py"
put(HOOK, r'''import json, os, sys, time
log, name, spec = sys.argv[1], sys.argv[2], json.loads(sys.argv[3])
data = json.loads(sys.stdin.read() or "{}")
def rec(ev):
    with open(log, "a") as f:
        f.write(json.dumps({"name": name, "ev": ev, "t": time.time(), "pid": os.getpid(), "in": data}) + "\n")
rec("start")
time.sleep(spec.get("sleep", 0))
sys.stdout.write(spec.get("out", ""))
sys.stderr.write(spec.get("err", ""))
rec("end")
sys.exit(spec.get("rc", 0))
''')
TRUST = {"OMMD_TRUST_WORKSPACE": "1"}


def cmd(tag, name, **spec):
    extra = {k: spec.pop(k) for k in ("timeout", "onFailure") if k in spec}
    return dict({"type": "command", "command": shlex.join(["python3", "-I", HOOK, "%s/%s/hook.log" % (ROOT, tag), name, json.dumps(spec)])}, **extra)


def hooks(events, matcher=None):
    out = {}
    for ev, hs in events.items():
        g = {"hooks": hs}
        if matcher is not None:
            g["matcher"] = matcher
        out[ev] = [g]
    return {"hooks": out}


def se(*hs, matcher=None):
    return hooks({"SessionEnd": list(hs)}, matcher)


def log(c, ev="start", event="SessionEnd"):
    try:
        return [r for r in map(json.loads, open(c.d + "/hook.log")) if r["ev"] == ev and (event is None or r["in"].get("hook_event_name") == event)]
    except FileNotFoundError:
        return []


def waitfor(f, t=20):
    end = time.time() + t
    while time.time() < end:
        if f():
            return True
        time.sleep(0.1)
    return False


def alive(pid):
    try:
        with open("/proc/%d/stat" % pid) as f:
            return f.read().split(")")[-1].split()[0] != "Z"
    except OSError:
        return False


def dead(c):
    return c.tm("display-message", "-p", "-t", c.tag, "#{pane_dead} #{pane_dead_status}").strip()


def screen(c):
    return c.tm("capture-pane", "-p", "-J", "-S", "-", "-t", c.tag)


# ---------- AC-309-13：-p ----------
def p_ok():
    c = Case("p1", user=se(cmd("p1", "h"))).run("-p", "go")
    st = log(c)
    i = st[0]["in"] if st else {}
    tp = i.get("transcript_path")
    check("AC-309-13-p", c.rc == 0 and len(st) == 1 and i.get("reason") == "other" and i.get("session_id") and os.path.realpath(i.get("cwd", "")) == os.path.realpath(c.proj) and tp and os.path.exists(tp),
          "-p 成功：執行 %d 次、reason=%s、輸入欄位=%s、transcript 存在=%s rc=%s" % (len(st), i.get("reason"), sorted(i), bool(tp and os.path.exists(tp)), c.rc))


class Err(http.server.BaseHTTPRequestHandler):
    hits = []

    def log_message(self, *a):
        pass

    def do_GET(self):
        self.send_response(404)
        self.send_header("content-length", "0")
        self.end_headers()

    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0))
        Err.hits.append(self.path)
        b = json.dumps({"type": "error", "error": {"type": "invalid_request_error", "message": "QA-API-ERROR"}}).encode()
        self.send_response(400)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b)))
        self.end_headers()
        self.wfile.write(b)


def p_err():
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Err)
    srv.daemon_threads = True
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    url = "http://127.0.0.1:%d" % srv.server_address[1]
    for tag, args, label in [("e1", ("-p", "go"), "text"), ("e2", ("-p", "--output-format", "json", "go"), "json"), ("e3", ("-p", "--output-format", "stream-json", "--verbose", "go"), "stream-json")]:
        Err.hits.clear()
        c = Case(tag, env={"OMMD_BASE_URL": url}, user=se(cmd(tag, "h")))
        c.run(*args)
        st = log(c)
        check("AC-309-13-API錯誤-" + label, c.rc != 0 and Err.hits and len(st) == 1 and st[0]["in"].get("reason") == "other",
              "-p %s 遇 400：端點收到 %d 次、SessionEnd %d 次、reason=%s、rc=%s 輸出=%s" % (label, len(Err.hits), len(st), st and st[0]["in"].get("reason"), c.rc, one(c.out + c.err, 150)))
    srv.shutdown()


def p_stream():
    c = Case("s1", user=se(cmd("s1", "h")))
    a, b = (json.dumps({"type": "user", "message": {"role": "user", "content": x}}) + "\n" for x in ("MSG-A", "MSG-B"))
    p = subprocess.Popen(["timeout", "60", BIN, "-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose"], cwd=c.proj, env=c.env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    p.stdin.write(a.encode()); p.stdin.flush()
    waitfor(lambda: len(c.reqs) >= 1)
    time.sleep(1)
    mid = len(log(c))
    p.stdin.write(b.encode()); p.stdin.flush()
    p.communicate(timeout=60)
    st = log(c)
    check("FR-309-18-stream-json", mid == 0 and len(st) == 1 and st[0]["in"]["reason"] == "other" and len(c.reqs) == 2, "兩則輸入：第 1 回合後執行 %d 次、結束後 %d 次、請求 %d" % (mid, len(st), len(c.reqs)))


def order():
    evs = ["SessionStart", "UserPromptSubmit", "PreToolUse", "PostToolUse", "Stop", "SessionEnd"]
    c = Case("o1", answer=script([("bash", {"command": "true", "description": "t"})]), user=hooks({e: [cmd("o1", e)] for e in evs}))
    c.run("--permission-mode", "bypassPermissions", "-p", "go")
    got = [r["name"] for r in log(c, event=None)]
    check("FR-309-順序", got == evs, "-p 一輪的事件順序=%s" % got)


def matcher():
    for tag, m, want in [("m1", "other", 1), ("m2", "prompt_input_exit|other", 1), ("m3", "prompt_input_exit", 0), ("m4", "oth", 0), ("m5", "^oth", 1), ("m6", "*", 1)]:
        c = Case(tag, user=se(cmd(tag, "h"), matcher=m)).run("-p", "go")
        check("FR-309-matcher-" + tag, c.rc == 0 and len(log(c)) == want, "matcher=%r 於 -p（reason=other）：執行 %d 次（預期 %d）" % (m, len(log(c)), want))
    c = Case("lc", user=se(cmd("lc", "h"))).run("-p", "/context")
    check("usage-本機指令", c.rc == 0 and not log(c) and not c.reqs, "-p /context：SessionEnd 執行 %d 次（對照 AC-309-13-p）" % len(log(c)))


# ---------- 輸出不採用、失敗訊息 ----------
def outputs():
    for tag, label, spec, shown in [("x1", "exit 2", {"err": "ERR-SE2", "rc": 2}, "ERR-SE2"), ("x2", "exit 1", {"err": "ERR-SE1", "rc": 1}, "ERR-SE1"),
                                    ("x3", "systemMessage／block／continue:false", {"out": json.dumps({"systemMessage": "SYSMSG-SE", "decision": "block", "reason": "NOPE-SE", "continue": False, "stopReason": "NOPE-SE"})}, None),
                                    ("x4", "exit 2＋onFailure block", {"err": "ERR-OF", "rc": 2, "onFailure": "block"}, "ERR-OF"), ("x5", "純文字", {"out": "PLAIN-SE"}, None)]:
        c = Case(tag, user=se(cmd(tag, "h", **spec))).run("-p", "go")
        both = c.out + c.err
        leak = [w for w in ("SYSMSG-SE", "NOPE-SE", "PLAIN-SE") if w in both]
        # 失敗訊息會回顯 hook 命令列，所以比對「exit code N: <原因>」而不是只找原因字串
        ok = c.rc == 0 and len(c.reqs) == 1 and len(log(c)) == 1 and "STUB-DONE" in c.out and not leak and (shown is None or (re.search(r"exit code \d+: " + shown, c.err) is not None and shown not in c.out))
        check("FR-309-18-輸出-" + tag, ok, "%s：rc=%s 請求 %d stdout=%s stderr=%s" % (label, c.rc, len(c.reqs), one(c.out, 60), one(c.err, 200)))
    REQS["h1end"] = []
    c = Case("h1", user={"hooks": {"SessionEnd": [{"hooks": [{"type": "http", "url": URL + "/h1end"}]}]}}).run("-p", "go")
    body = REQS["h1end"][0]["req"] if REQS["h1end"] else {}
    check("FR-309-07-HTTP", c.rc == 0 and len(REQS["h1end"]) == 1 and body.get("reason") == "other", "HTTP hook 收到 %d 次、reason=%s rc=%s stderr=%s" % (len(REQS["h1end"]), body.get("reason"), c.rc, one(c.err, 150)))


# ---------- 時間預算 ----------
def budget(tag, label, hs, want, env=None, extra=(), t=60):
    """want：{hook 名: (是否跑完, 終止時預期秒數)}。"""
    c = Case(tag, env=env, user=se(*hs))
    c.run(*extra, "-p", "go", t=120)
    t1 = time.time()
    st = {r["name"]: r for r in log(c)}
    en = {r["name"] for r in log(c, "end")}
    time.sleep(0.5)
    ok, parts = c.rc == 0, []
    for name, (finish_, secs) in want.items():
        if name not in st:
            ok = False
            parts.append("%s 未啟動" % name)
            continue
        el = t1 - st[name]["t"]
        left = alive(st[name]["pid"])
        ok = ok and (name in en) == finish_ and not left and (secs is None or secs[0] <= el <= secs[1])
        parts.append("%s 跑完=%s 啟動到 ommd 結束 %.1fs 殘留=%s" % (name, name in en, el, left))
    if not all(f for f, _ in want.values()):
        ok = ok and re.search(r"timed out|逾時", c.err) is not None
    check(tag, ok, "%s：%s rc=%s stderr=%s" % (label, "；".join(parts), c.rc, one(c.err, 200)))


def plugin_budget():
    tag = "AC-309-13-外掛timeout"
    plug = ROOT + "/plug-b"
    put(plug + "/.claude-plugin/plugin.json", {"name": "qaplug", "version": "1.0.0"})
    put(plug + "/hooks/hooks.json", se(cmd("pb", "plugin", sleep=3, timeout=5)))
    c = Case("pb", env=TRUST)
    c.run("--plugin-dir", plug, "-p", "go")
    t1 = time.time()
    st = log(c)
    el = t1 - st[0]["t"] if st else -1
    check(tag, c.rc == 0 and len(st) == 1 and not log(c, "end") and 1.2 <= el <= 2.8, "只有外掛 hook 設 timeout:5、sleep 3：有啟動=%s 跑完=%s %.1fs stderr=%s" % (bool(st), bool(log(c, "end")), el, one(c.err, 200)))


def budgets():
    E = "CLAUDE_CODE_SESSIONEND_HOOKS_TIMEOUT_MS"
    par([lambda: budget("B-預設", "sleep 3、無 timeout", [cmd("B-預設", "h", sleep=3)], {"h": (False, (1.2, 2.8))}),
         lambda: budget("B-timeout5", "sleep 3、timeout:5", [cmd("B-timeout5", "h", sleep=3, timeout=5)], {"h": (True, (2.9, 4.8))}),
         lambda: budget("B-env5000", "sleep 3、環境變數 5000", [cmd("B-env5000", "h", sleep=3)], {"h": (True, (2.9, 4.8))}, env={E: "5000"}),
         lambda: budget("B-env500", "sleep 1、環境變數 500（取代預設）", [cmd("B-env500", "h", sleep=1)], {"h": (False, (0.3, 1.4))}, env={E: "500"}),
         lambda: budget("B-env500對照", "sleep 1、未設環境變數", [cmd("B-env500對照", "h", sleep=1)], {"h": (True, None)}),
         lambda: budget("B-並行", "兩個各 1.2 秒", [cmd("B-並行", "a", sleep=1.2), cmd("B-並行", "b", sleep=1.2)], {"a": (True, None), "b": (True, None)}),
         lambda: budget("B-混合", "一個 timeout:5、一個沒有 timeout，皆 sleep 3", [cmd("B-混合", "with", sleep=3, timeout=5), cmd("B-混合", "without", sleep=3)], {"with": (True, None), "without": (False, None)}),
         plugin_budget,
         lambda: budget("B-90上限", "timeout:90、sleep 70（上限 60）", [cmd("B-90上限", "h", sleep=70, timeout=90)], {"h": (False, (59, 63))}),
         lambda: budget("B-env90000", "環境變數 90000、sleep 70", [cmd("B-env90000", "h", sleep=70)], {"h": (True, (69.5, 74))}, env={E: "90000"})], 10)


# ---------- 互動 ----------
def tui(tag, events, **env):
    c = Case(tag, env=dict(TRUST, **env), user=events)
    c.tui()
    assert c.wait(PROMPT, 30), c.screen()
    time.sleep(1.5)
    return c


def turn(c, text):
    n = len(c.reqs)
    c.key(text)
    waitfor(lambda: len(c.reqs) > n, 15)
    time.sleep(1.5)


def switches():
    both = lambda tag: hooks({"SessionStart": [cmd(tag, "start")], "SessionEnd": [cmd(tag, "end")]})
    c = tui("sw", both("sw"))
    waitfor(lambda: log(c, event="SessionStart"))
    turn(c, "one")
    ids = [log(c, event="SessionStart")[0]["in"]["session_id"]]
    for i, command in enumerate(("/clear", "/new", "/reset")):
        n_end, n_start = len(log(c)), len(log(c, event="SessionStart"))
        c.key(command)
        waitfor(lambda: len(log(c, event="SessionStart")) > n_start, 10)
        time.sleep(1)
        ends, starts = log(c), log(c, event="SessionStart")
        e, s = (ends[-1]["in"] if ends else {}), starts[-1]["in"]
        check("AC-309-13-" + command[1:], len(ends) == n_end + 1 and e.get("reason") == "clear" and e.get("session_id") == ids[-1] and s.get("source") == "clear" and s.get("session_id") != ids[-1] and ends[-1]["t"] <= starts[-1]["t"],
              "%s：SessionEnd +%d reason=%s 舊 id 相符=%s；SessionStart source=%s 新 id=%s；先 End 後 Start=%s" % (command, len(ends) - n_end, e.get("reason"), e.get("session_id") == ids[-1], s.get("source"), s.get("session_id") != ids[-1], ends[-1]["t"] <= starts[-1]["t"]))
        ids.append(s["session_id"])
        turn(c, "msg%d" % i)
    n_end = len(log(c))
    c.key("/resume " + ids[-1])
    time.sleep(3)
    check("usage-resume目前會話", len(log(c)) == n_end, "/resume 目前的會話：SessionEnd 增加 %d 次（對照下一項換到別的會話）" % (len(log(c)) - n_end))
    c.key("/resume " + ids[0])
    waitfor(lambda: len(log(c)) > n_end, 10)
    time.sleep(1.5)
    e = log(c)[-1]["in"]
    check("FR-309-18-resume", len(log(c)) == n_end + 1 and e.get("reason") == "resume" and e.get("session_id") == ids[-1], "/resume <舊 id>：+%d reason=%s session_id 為離開的會話=%s" % (len(log(c)) - n_end, e.get("reason"), e.get("session_id") == ids[-1]))
    n_end = len(log(c))
    c.key("/exit")
    waitfor(lambda: dead(c).startswith("1"), 20)
    e = log(c)[-1]["in"]
    total = [r["in"]["reason"] for r in log(c)]
    check("AC-309-13-exit", len(log(c)) == n_end + 1 and e.get("reason") == "prompt_input_exit" and e.get("session_id") == ids[0] and total == ["clear", "clear", "clear", "resume", "prompt_input_exit"],
          "/exit：+%d reason=%s；整段的 reason 序列=%s；程序=%s" % (len(log(c)) - n_end, e.get("reason"), total, dead(c)))


def double(tag, key, msg, gap=0.3):
    c = tui(tag, se(cmd(tag, "h")))
    if msg:
        turn(c, "one")
    c.tm("send-keys", "-t", c.tag, key)
    time.sleep(gap)
    c.tm("send-keys", "-t", c.tag, key)
    waitfor(lambda: dead(c).startswith("1"), 20)
    time.sleep(1)
    return c


def ctrl_c_repeat():
    # 兩次 Ctrl+C 的結果不固定，重複 20 次（第二次在提示出現後 0.3 秒送出）。
    rs = par([lambda i=i: double("cc%02d" % i, "C-c", i % 2 == 0) for i in range(20)], 4)
    bad = [c.tag for c in rs if not (len(log(c)) == 1 and log(c)[0]["in"]["reason"] == "prompt_input_exit")]
    codes = sorted({dead(c) for c in rs})
    check("AC-309-13-兩次CtrlC", not bad, "20 次中 SessionEnd 未執行或 reason 不符 %d 次（%s）；程序 (dead status)=%s" % (len(bad), bad, codes))


def ctrl_d_repeat():
    rs = par([lambda i=i: double("cd%02d" % i, "C-d", i % 2 == 0) for i in range(20)], 4)
    bad = [c.tag for c in rs if not (len(log(c)) == 1 and log(c)[0]["in"]["reason"] == "prompt_input_exit")]
    check("AC-309-13-兩次CtrlD", not bad, "對照（EOF，800ms 內按兩次）20 次中不符 %d 次" % len(bad))
    c = tui("cd1", se(cmd("cd1", "h")))
    c.tm("send-keys", "-t", c.tag, "C-d")
    time.sleep(3)
    check("usage-單次CtrlD", not log(c) and dead(c).startswith("0"), "只按一次 Ctrl+D：SessionEnd %d 次、程序仍在=%s" % (len(log(c)), dead(c).startswith("0")))
    c.key("/exit")


def exits():
    for tag, label, keys, msg in [("q3", "沒送過訊息就 /exit", None, False)]:
        c = tui(tag, se(cmd(tag, "h")))
        if msg:
            turn(c, "one")
        before = len(log(c))
        c.key("/exit")
        waitfor(lambda: dead(c).startswith("1"), 20)
        time.sleep(0.5)
        st = log(c)
        check("AC-309-13-" + tag, before == 0 and len(st) == 1 and st[0]["in"]["reason"] == "prompt_input_exit" and dead(c).startswith("1"),
              "%s：離開前 %d 次、離開後 %d 次、reason=%s、程序=%s" % (label, before, len(st), st and st[0]["in"]["reason"], dead(c)))


def interactive_output():
    # systemMessage 以 \u 跳脫寫出，命令列回顯不含解碼後的字串
    c = tui("io", se(cmd("io", "h", err="ERR-CLEAR", rc=2, out='{"systemMessage": "\\u0053YSMSG-I"}')))
    turn(c, "one")
    c.key("/clear")
    waitfor(lambda: log(c, "end"), 10)
    time.sleep(2)
    s = screen(c)
    check("usage-互動失敗訊息", re.search(r"exit code 2: ERR-CLEAR", s) is not None and "SYSMSG-I" not in s, "/clear 時 exit 2：畫面含原因=%s、含 systemMessage=%s；行=%s" % ("ERR-CLEAR" in s, "SYSMSG-I" in s, [l.strip() for l in s.split("\n") if "SessionEnd" in l or "ERR-CLEAR" in l][:3]))
    c.key("/exit")


def esc():
    both = hooks({"SessionStart": [cmd("es", "start")], "SessionEnd": [cmd("es", "end", sleep=30, timeout=60)]})
    c = tui("es", both)
    waitfor(lambda: log(c, event="SessionStart"))
    turn(c, "one")
    t0 = time.time()
    c.key("/clear")
    waitfor(lambda: log(c), 10)
    time.sleep(2)
    pid = log(c)[0]["pid"]
    pre = (alive(pid), len(log(c, event="SessionStart")))
    c.tm("send-keys", "-t", c.tag, "Escape")
    waitfor(lambda: len(log(c, event="SessionStart")) > 1, 8)
    el = time.time() - t0
    time.sleep(0.5)
    starts = log(c, event="SessionStart")
    check("usage-Esc終止hook", pre == (True, 1) and not alive(pid) and not log(c, "end") and len(starts) == 2 and starts[-1]["in"]["source"] == "clear" and el < 12,
          "按 Esc 前 (hook 存活, SessionStart 次數)=%s；按後 hook 存活=%s、跑完=%s、切換完成=%s（%.1fs，hook 原需 30s）" % (pre, alive(pid), bool(log(c, "end")), len(starts) == 2, el))
    turn(c, "after")
    check("usage-Esc後可用", len(c.reqs) >= 2 and "after" in c.reqs[-1]["last"], "切換後下一回合有送出=%s" % ("after" in c.reqs[-1]["last"]))


# ---------- AC-309-16／FR-309-21 ----------
def policy(tag, flags=(), user_extra=None, managed_extra=None):
    u = se(cmd(tag, "user"))
    u.update(user_extra or {})
    m = se(cmd(tag, "managed"))
    m.update(managed_extra or {})
    plug = "%s/plug-%s" % (ROOT, tag)
    put(plug + "/.claude-plugin/plugin.json", {"name": "qaplug", "version": "1.0.0"})
    put(plug + "/hooks/hooks.json", se(cmd(tag, "plugin")))
    c = Case(tag, user=u, managed=m, project=se(cmd(tag, "project")), env=TRUST).run(*flags, "--plugin-dir", plug, "-p", "go")
    return c, sorted(r["name"] for r in log(c))


def policies():
    ALL = ["managed", "plugin", "project", "user"]
    for tag, label, kw, want in [("g0", "無限制（對照）", {}, ALL), ("g1", "--bare", {"flags": ("--bare",)}, ["managed"]), ("g2", "--safe-mode", {"flags": ("--safe-mode",)}, ["managed"]),
                                 ("g3", "managed allowManagedHooksOnly", {"managed_extra": {"allowManagedHooksOnly": True}}, ["managed"]),
                                 ("g4", "user disableAllHooks", {"user_extra": {"disableAllHooks": True}}, ["managed"])]:
        c, got = policy(tag, **kw)
        check("AC-309-16-" + tag, c.rc == 0 and len(c.reqs) == 1 and got == want, "%s：執行的 hook=%s（預期 %s）rc=%s" % (label, got, want, c.rc))


def trust():
    def mk(tag):
        c = Case(tag, user=se(cmd(tag, "user")), project=se(cmd(tag, "project")))
        c.tui()
        shown = c.wait("Trust this folder", 30)
        time.sleep(3)
        return c, shown, len(log(c))
    c, shown, before = mk("tr")
    c.tm("send-keys", "-t", c.tag, "Escape")
    waitfor(lambda: dead(c).startswith("1"), 15)
    time.sleep(1)
    check("FR-309-21-拒絕信任", shown and before == 0 and dead(c).startswith("1") and not log(c), "按 Esc 拒絕：對話框期間 %d 次、結束後 %s、程序=%s" % (before, [r["name"] for r in log(c)], dead(c)))
    c, shown, before = mk("ta")
    c.tm("send-keys", "-t", c.tag, "Down")
    time.sleep(0.4)
    c.tm("send-keys", "-t", c.tag, "Enter")
    c.wait(PROMPT, 20)
    time.sleep(1.5)
    c.key("/exit")
    waitfor(lambda: len(log(c)) >= 2, 15)
    got = sorted(r["name"] for r in log(c))
    check("FR-309-21-接受信任對照", shown and before == 0 and got == ["project", "user"], "選 Yes 後 /exit：執行=%s" % got)
    c = Case("tp", user=se(cmd("tp", "user"))).run("-p", "go")
    check("FR-309-21-p未信任", c.rc == 0 and len(log(c)) == 1, "-p 未信任照常執行：%d 次" % len(log(c)))


def none():
    c = Case("n0").run("-p", "USERPROMPT")
    check("NFR-309-01-無hook", c.rc == 0 and len(c.reqs) == 1 and "SessionEnd" not in c.err + c.out, "沒設定 hook：stderr、stdout 沒有 SessionEnd")


par([p_ok, p_err, p_stream, order, matcher, outputs, switches, exits, interactive_output, esc, policies, trust, none], 6)
ctrl_c_repeat()
ctrl_d_repeat()
budgets()
finish()
PY
