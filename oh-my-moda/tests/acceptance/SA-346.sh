#!/usr/bin/env bash
# 驗收腳本 SA-346（REQ：docs/requirements/sa/REQ-309-hook-events.md）。範圍只含 PR #1105：SessionStart hook。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 2 分鐘。需要 tmux、git。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-346 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
import glob, signal

HOOK = ROOT + "/hook.py"
put(HOOK, r'''import json, os, sys, time
log, name, spec = sys.argv[1], sys.argv[2], json.loads(sys.argv[3])
data = json.loads(sys.stdin.read() or "{}")
def rec(ev):
    with open(log, "a") as f:
        f.write(json.dumps({"name": name, "ev": ev, "t": time.time(), "pid": os.getpid(), "in": data}) + "\n")
rec("start")
time.sleep(spec.get("sleep", 0))
out = spec.get("out", "")
if spec.get("count"):
    out = out.replace("@N", str(sum(1 for l in open(log) if json.loads(l)["ev"] == "start")))
sys.stdout.write(out)
sys.stderr.write(spec.get("err", ""))
rec("end")
sys.exit(spec.get("rc", 0))
''')


def cmd(tag, name, **spec):
    extra = {}
    if "timeout" in spec:
        extra["timeout"] = spec.pop("timeout")
    if "onFailure" in spec:
        extra["onFailure"] = spec.pop("onFailure")
    return dict({"type": "command", "command": shlex.join(["python3", "-I", HOOK, "%s/%s/hook.log" % (ROOT, tag), name, json.dumps(spec)])}, **extra)


def ss(*hooks, matcher=None, event="SessionStart"):
    g = {"hooks": list(hooks)}
    if matcher is not None:
        g["matcher"] = matcher
    return {"hooks": {event: [g]}}


def log(c, ev="start"):
    try:
        return [r for r in map(json.loads, open(c.d + "/hook.log")) if r["ev"] == ev]
    except FileNotFoundError:
        return []


def users(req):
    return "\n".join(text_of(m.get("content")) for m in req["req"]["messages"] if m["role"] == "user")


def allt(c):
    return "\n".join(users(r) for r in c.reqs)


def ac(text):
    return json.dumps({"hookSpecificOutput": {"hookEventName": "SessionStart", "additionalContext": text}})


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


# ---------- 1 內容送達、排在使用者訊息之前 ----------
def c1(tag, i, label, spec, marker, want=True):
    c = Case(tag, user=ss(cmd(tag, "h", **spec))).run("-p", "USERPROMPT")
    t = users(c.reqs[0]) if c.reqs else ""
    got = marker in t
    order = got and t.index(marker) < t.index("USERPROMPT")
    wrapped = re.search(r"SessionStart:\w+ hook [^:\n]*: %s" % marker, t)
    check(i, c.rc == 0 and len(c.reqs) == 1 and (got and order if want else not got),
          "%s：rc=%s 請求 %d 次 含內容=%s 在使用者訊息之前=%s 標頭=%s" % (label, c.rc, len(c.reqs), got, order, wrapped and wrapped[0]))
    return c


c1("a1", "1a", "純文字 exit 0", {"out": "CTX-PLAIN"}, "CTX-PLAIN")
c1("a2", "1b", "additionalContext exit 0", {"out": ac("CTX-AC0")}, "CTX-AC0")
c1("a3", "1c", "additionalContext exit 1", {"out": ac("CTX-AC1"), "rc": 1}, "CTX-AC1")
c1("a4", "1d", "純文字 exit 1（失敗，不採用；對照 1a）", {"out": "CTX-FAIL1", "rc": 1}, "CTX-FAIL1", want=False)

# ---------- 2 不能擋下會話 ----------
for tag, i, label, spec in [
        ("b1", "2a", "exit 2", {"out": "CTX-X", "err": "ERR-EXIT2", "rc": 2}),
        ("b2", "2b", "decision=block（合法 JSON 含 additionalContext 以外欄位）", {"out": json.dumps({"decision": "block", "reason": "NOPE"})}),
        ("b3", "2c", "continue=false", {"out": json.dumps({"continue": False, "stopReason": "NOPE"})})]:
    c = Case(tag, user=ss(cmd(tag, "h", **spec))).run("-p", "USERPROMPT")
    check(i, c.rc == 0 and len(c.reqs) == 1 and "STUB-DONE" in c.out and "CTX-X" not in allt(c) and "NOPE" not in allt(c) and "ERR-EXIT2" not in allt(c),
          "%s：會話照常，hook 執行 %d 次、請求 %d 次、rc=%s stdout=%s stderr=%s" % (label, len(log(c)), len(c.reqs), c.rc, one(c.out, 60), one(c.err, 200)))
    if tag == "b1":
        check("2d", "ERR-EXIT2" not in c.err + c.out and "hook failed" not in c.err + c.out, "-p 的 exit 2 不顯示原因（對照 9b 互動模式會顯示）；stderr=%s" % one(c.err, 200))

# ---------- 3 matcher 與 source ----------
for tag, i, m, want in [("m1", "3a", "resume", ["resume"]), ("m2", "3b", "startup", ["startup"]), ("m3", "3c", "startup|resume", ["startup", "resume"]),
                        ("m4", "3d", "start", []), ("m5", "3e", "^start", ["startup"]), ("m6", "3f", None, ["startup", "resume"]), ("m7", "3g", "*", ["startup", "resume"])]:
    c = Case(tag, user=ss(cmd(tag, "h", out="CTX-M"), matcher=m))
    c.run("-p", "one")
    n1 = [r["in"]["source"] for r in log(c)]
    c.run("-c", "-p", "two")
    got = [r["in"]["source"] for r in log(c)]
    check(i, got == want and c.rc == 0, "matcher=%r：啟動後 %s，再 -c 後 %s（預期 %s）" % (m, n1, got, want))

# ---------- 4 恢復會話：只送最後一次；resume、fork、輸入欄位 ----------
c = Case("r1", user=ss(cmd("r1", "h", out="RUN-@N-END", count=True)))
c.run("-p", "one")
i1 = log(c)[0]["in"]
c.run("-c", "-p", "two")
c.run("-c", "-p", "three")
t3 = users(c.reqs[-1])
found = re.findall(r"RUN-\d+-END", t3)
check("4a", found == ["RUN-3-END"] and len(c.reqs) == 3, "-c 恢復兩次，第三次請求的 hook 內容=%s（預期只有 RUN-3-END）；第一次=%s" % (found, re.findall(r"RUN-\d+-END", users(c.reqs[0]))))
c.run("--resume", i1["session_id"], "-p", "four")
last = log(c)[-1]["in"]
check("4b", last["source"] == "resume" and last["session_id"] == i1["session_id"] and re.findall(r"RUN-\d+-END", users(c.reqs[-1])) == ["RUN-4-END"],
      "--resume <id>：source=%s session_id 相同=%s 內容=%s rc=%s" % (last["source"], last["session_id"] == i1["session_id"], re.findall(r"RUN-\d+-END", users(c.reqs[-1])), c.rc))
c.run("--resume", i1["session_id"], "--fork-session", "-p", "five")
last = log(c)[-1]["in"]
check("4c", last["source"] == "fork" and last["session_id"] != i1["session_id"] and c.rc == 0,
      "--fork-session：source=%s session_id 換新=%s 內容=%s rc=%s" % (last["source"], last["session_id"] != i1["session_id"], re.findall(r"RUN-\d+-END", users(c.reqs[-1])), c.rc))
tp = i1.get("transcript_path")
check("4d", i1.get("hook_event_name") == "SessionStart" and i1.get("source") == "startup" and i1.get("session_id") and os.path.realpath(i1.get("cwd", "")) == os.path.realpath(c.proj)
      and tp and os.path.exists(tp) and "model" not in i1 and "session_title" not in i1,
      "-p 啟動輸入欄位=%s；transcript 存在=%s" % (sorted(i1), bool(tp and os.path.exists(tp))))
c = Case("r2", user=ss(cmd("r2", "h", out="x")))
c.run("--name", "qa-title", "-p", "one")
c.run("-c", "-p", "two")
got = [r["in"].get("session_title") for r in log(c)]
check("4e", got[-1:] == ["qa-title"], "--name qa-title 後：啟動與 -c 時的 session_title=%s（有命名時提供）" % got)

# ---------- 5 -p 只執行一次（stream-json 多則輸入） ----------
c = Case("s1", user=ss(cmd("s1", "h", out="CTX-SJ")))
msgs = "".join(json.dumps({"type": "user", "message": {"role": "user", "content": x}}) + "\n" for x in ("MSG-A", "MSG-B"))
p = subprocess.Popen(["timeout", "60", BIN, "-p", "--input-format", "stream-json", "--output-format", "stream-json"], cwd=c.proj, env=c.env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
a, b = msgs.splitlines(True)
p.stdin.write(a.encode()); p.stdin.flush()
waitfor(lambda: len(c.reqs) >= 1)
time.sleep(1.5)
p.stdin.write(b.encode()); p.stdin.flush()
o, e = p.communicate(timeout=60)
results = o.decode().count('"type":"result"')
check("5", len(log(c)) == 1 and len(c.reqs) == 2 and results == 2 and "CTX-SJ" in users(c.reqs[0]),
      "stream-json 兩則訊息：hook 執行 %d 次、請求 %d 次、result %d 筆、rc=%s stderr=%s" % (len(log(c)), len(c.reqs), results, p.returncode, one(e.decode(), 150)))

# ---------- 6 合併順序、並行、systemMessage、長度上限 ----------
c = Case("p1", user=ss(cmd("p1", "first", out="ORDER-FIRST", sleep=2), cmd("p1", "second", out="ORDER-SECOND", sleep=1))).run("-p", "USERPROMPT")
starts, ends = log(c), log(c, "end")
t = users(c.reqs[0])
check("6a", len(starts) == 2 and abs(starts[0]["t"] - starts[1]["t"]) < 0.8 and [r["name"] for r in ends] == ["second", "first"] and 0 <= t.find("ORDER-FIRST") < t.find("ORDER-SECOND"),
      "兩個 hook：開始差 %.2fs、完成順序 %s、請求內順序依設定=%s" % (abs(starts[0]["t"] - starts[1]["t"]), [r["name"] for r in ends], t.find("ORDER-FIRST") < t.find("ORDER-SECOND")))
SM = json.dumps({"systemMessage": "SYSMSG-QA"})
c = Case("p2", user=ss(cmd("p2", "h", out=SM))).run("-p", "go")
check("6b", "SYSMSG-QA" not in c.err + c.out and "SYSMSG-QA" not in allt(c), "systemMessage：-p text 不輸出、不送模型（usage.md）：stdout=%s stderr=%s" % (one(c.out, 60), one(c.err, 100)))
c = Case("p3", user=ss(cmd("p3", "h", out=SM))).run("-p", "--output-format", "stream-json", "--verbose", "go")
ev_ = [l for l in c.out.split("\n") if "SYSMSG-QA" in l]
check("6b-2", len(ev_) == 1 and '"informational"' in ev_[0] and "SessionStart says: SYSMSG-QA" in ev_[0] and "SYSMSG-QA" not in allt(c), "stream-json 事件：%s" % one(ev_, 250))


def longcase(tag, i, n, kind, event="SessionStart", head="SessionStart:"):
    body = "Q" * (n - 8) + "TAILMARK"
    spec = body if kind == "plain" else json.dumps({"hookSpecificOutput": {"hookEventName": event, "additionalContext": body}})
    c = Case(tag, user=ss(cmd(tag, "h", out=spec), event=event)).run("-p", "go")
    t = users(c.reqs[0])
    seg = t[t.find(head):] if head in t else ""
    path = next((p for p in (x.rstrip(".,:)") for x in re.findall(r"/[^\s\"'<>]+", seg)) if os.path.isfile(p)), None)
    nq = len(max(re.findall(r"Q+", t) or [""], key=len))
    full = bool(path and open(path).read().strip() == body)
    cond = ("TAILMARK" in t and nq == n - 8) if n == 10000 else ("TAILMARK" not in t and nq <= 2000 and full)
    note = re.search(r"The content is too long[^\n]*", seg)
    check(i, cond, "%s %s %d 字元：請求內最長 Q 段 %d、含結尾=%s、存檔=%s 完整=%s；說明=%s" % (event, kind, n, nq, "TAILMARK" in t, path, full, note and note[0]))


longcase("l1", "6c", 10000, "plain")
longcase("l2", "6d", 10001, "plain")
longcase("l3", "6e", 10001, "ac")
longcase("l4", "6e-對照", 10001, "ac", event="UserPromptSubmit", head="UserPromptSubmit")
c = Case("l5", env={"OMMD_TRUST_WORKSPACE": "1"}, user=ss(cmd("l5", "h", out="Q" * 9993 + "TAILMARK")))
c.tui()
c.wait(PROMPT, 30)
c.key("go")
c.wait("STUB-DONE")
note = re.search(r"The content is too long[^\n]*", allt(c))
check("6f", "could not be saved" not in allt(c) and "TAILMARK" not in allt(c) and bool(note), "互動模式 10001 字元：說明=%s" % (note and note[0]))

# ---------- 7 逾時、onFailure ----------
for tag, i, extra, want in [("t1", "7a", {"timeout": 1}, False), ("t2", "7b", {"timeout": 10}, True), ("t3", "7c", {"timeout": 1, "onFailure": "block"}, False)]:
    c = Case(tag, user=ss(cmd(tag, "h", out="CTX-SLOW", sleep=4, **extra)))
    t0 = time.time()
    c.run("-p", "go")
    el = time.time() - t0
    st = log(c)
    ran = st[0]["pid"] if st else 0
    check(i, c.rc == 0 and len(c.reqs) == 1 and (("CTX-SLOW" in allt(c)) == want) and not alive(ran) and (bool(log(c, "end")) == want),
          "%s sleep 4：rc=%s 請求 %d 含內容=%s 用時 %.1fs hook 跑完=%s 行程殘留=%s stderr=%s" % (extra, c.rc, len(c.reqs), "CTX-SLOW" in allt(c), el, bool(log(c, "end")), alive(ran), one(c.err, 150)))


# ---------- 8 -p 執行期間 SIGINT ----------
def sigint(tag, send):
    c = Case(tag, user=ss(cmd(tag, "h", out="x", sleep=30 if send else 2)))
    p = subprocess.Popen([BIN, "-p", "go"], cwd=c.proj, env=c.env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True)
    ok = waitfor(lambda: log(c))
    time.sleep(0.5)
    t0 = time.time()
    if send:
        p.send_signal(signal.SIGINT)
    try:
        p.communicate(timeout=20)
    except subprocess.TimeoutExpired:
        p.kill(); p.communicate()
    el = time.time() - t0
    time.sleep(0.5)
    return c, p.returncode, el, ok and alive(log(c)[0]["pid"])


c, rc, el, left = sigint("i1", True)
check("8a", el < 5 and rc != 0 and not c.reqs and not left, "hook sleep 30 時送 SIGINT：%.1fs 結束 rc=%s 請求 %d hook 行程殘留=%s" % (el, rc, len(c.reqs), left))
c, rc, el, left = sigint("i2", False)
check("8b", rc == 0 and len(c.reqs) == 1, "對照（不送 SIGINT、sleep 2）：rc=%s 請求 %d" % (rc, len(c.reqs)))


# ---------- 9 互動 ----------
def tui(tag, hook, **kw):
    c = Case(tag, env={"OMMD_TRUST_WORKSPACE": "1"}, user=hook, **kw)
    c.tui()
    return c, c.wait(PROMPT, 30)


c, up = tui("ia", ss(cmd("ia", "h", out="CTX-I-@N", count=True)))
ran = waitfor(lambda: log(c, "end"), 15)
inp = log(c)[0]["in"] if ran else {}
check("9a", up and ran and not c.reqs and inp.get("source") == "startup" and inp.get("model"),
      "啟動後不輸入任何訊息：hook 已執行=%s 請求 %d source=%s model=%s" % (ran, len(c.reqs), inp.get("source"), inp.get("model")))
c.key("FIRSTMSG")
c.wait("STUB-DONE")
t = users(c.reqs[0]) if c.reqs else ""
check("9a-2", "CTX-I-1" in t and t.find("CTX-I-1") < t.find("FIRSTMSG"), "第一個請求含內容且在使用者訊息之前")
sid0 = inp.get("session_id")
for i, command, tagname in [("9c", "/clear", "c"), ("9d", "/new", "n"), ("9e", "/reset", "r")]:
    before = len(log(c))
    time.sleep(1)
    c.key(command)
    ran = waitfor(lambda: len(log(c)) > before, 10)
    x = log(c)[-1]["in"]
    nreq = len(c.reqs)
    c.key("AFTER-" + tagname)
    waitfor(lambda: len(c.reqs) > nreq, 15)
    t = users(c.reqs[-1])
    check(i, ran and x["source"] == "clear" and x["session_id"] != sid0 and re.findall(r"CTX-I-\d+", t) == ["CTX-I-%d" % len(log(c))] and "FIRSTMSG" not in t,
          "%s：source=%s session_id 換新=%s 新會話請求含內容=%s" % (command, x["source"], x["session_id"] != sid0, re.findall(r"CTX-I-\d+", t)))
    prev, sid0 = sid0, x["session_id"]
    time.sleep(1)
before = len(log(c))
c.key("/resume " + prev)
ran = waitfor(lambda: len(log(c)) > before, 10)
x = log(c)[-1]["in"]
nreq = len(c.reqs)
time.sleep(1)
c.key("AFTER-RESUME")
waitfor(lambda: len(c.reqs) > nreq, 15)
t = users(c.reqs[-1])
check("9f", ran and x["source"] == "resume" and x["session_id"] == prev and re.findall(r"CTX-I-\d+", t) == ["CTX-I-%d" % len(log(c))] and "AFTER-n" in t,
      "/resume <id>：source=%s 目標 id 相符=%s 請求內 hook 內容=%s（只有最後一次）" % (x["source"], x["session_id"] == prev, re.findall(r"CTX-I-\d+", t)))

c, up = tui("ib", ss(cmd("ib", "h", err="ERR-INTER", rc=2)))
c.key("go")
c.wait("STUB-DONE")
s = c.screen()
check("9b", up and "SessionStart hook failed" in s and "ERR-INTER" in s and len(c.reqs) == 1, "互動 exit 2 有通知、會話照常：%s" % one(s[s.find("SessionStart") - 20:], 250))

c, up = tui("is", ss(cmd("is", "h", out=SM)))
c.key("go")
c.wait("STUB-DONE")
check("6b-3", "SessionStart says: SYSMSG-QA" in c.screen() and "SYSMSG-QA" not in allt(c), "互動顯示 SessionStart says:，不送模型")

c, up = tui("it", ss(cmd("it", "h", out="CTX-TO", sleep=4, timeout=1)))
c.key("go")
c.wait("STUB-DONE")
s = c.screen()
check("9g", up and re.search(r"timed out after 1", s) and len(c.reqs) == 1 and "CTX-TO" not in allt(c), "互動逾時顯示原因、會話照常：%s" % [l for l in s.split("\n") if "timed out" in l or "SessionStart" in l][:3])

c, up = tui("iw", ss(cmd("iw", "h", out="CTX-WAIT", sleep=4)))
waitfor(lambda: log(c))
c.key("WAITMSG")
time.sleep(1)
early = len(c.reqs)
c.wait("STUB-DONE")
end = log(c, "end")[0]["t"]
check("9h", up and early == 0 and len(c.reqs) == 1 and "CTX-WAIT" in users(c.reqs[0]), "hook 執行 4 秒時立即送出：1 秒後請求 %d 次、完成後請求 %d 次且含內容" % (early, len(c.reqs)))

c, up = tui("ie", ss(cmd("ie", "h", out="CTX-ESC", sleep=30)))
waitfor(lambda: log(c))
pid = log(c)[0]["pid"]
c.key("ESCMSG")
time.sleep(1.5)
pre = (len(c.reqs), alive(pid))
c.tm("send-keys", "-t", c.tag, "Escape")
time.sleep(2)
lines = [l for l in c.tm("capture-pane", "-p", "-J", "-t", c.tag).split("\n") if re.match(PROMPT, l)]
check("9i", up and pre == (0, True) and not c.reqs and not alive(pid) and lines and "ESCMSG" in lines[-1],
      "等待時按 Esc：按前(請求,hook 存活)=%s 按後請求 %d hook 存活=%s 輸入列=%s（對照 9h 不按 Esc 會送出）" % (pre, len(c.reqs), alive(pid), lines[-1:]))


# ---------- 10 政策：managed、disableAllHooks、--safe-mode、--bare、外掛 ----------
def policy(tag, flags=(), user_extra=None, managed_extra=None):
    u = ss(cmd(tag, "user", out="CTX-USER"))
    u.update(user_extra or {})
    m = ss(cmd(tag, "managed", out="CTX-MANAGED"))
    m.update(managed_extra or {})
    proj = ss(cmd(tag, "project", out="CTX-PROJ"))
    plug = "%s/%s/plug" % (ROOT, tag)
    put(plug + "/.claude-plugin/plugin.json", {"name": "qaplug", "version": "1.0.0"})
    put(plug + "/hooks/hooks.json", ss(cmd(tag, "plugin", out="CTX-PLUG")))
    c = Case(tag, user=u, managed=m, project=proj, env={"OMMD_TRUST_WORKSPACE": "1"}).run(*flags, "--plugin-dir", plug, "-p", "go")
    return c, sorted(r["name"] for r in log(c))


ALL = ["managed", "plugin", "project", "user"]
for tag, i, label, kw, want in [("g0", "10a", "無限制（對照）", {}, ALL), ("g1", "10b", "--bare", {"flags": ("--bare",)}, ["managed"]),
                                ("g2", "10c", "--safe-mode", {"flags": ("--safe-mode",)}, ["managed"]),
                                ("g3", "10d", "managed allowManagedHooksOnly", {"managed_extra": {"allowManagedHooksOnly": True}}, ["managed"]),
                                ("g4", "10e", "user disableAllHooks", {"user_extra": {"disableAllHooks": True}}, ["managed"])]:
    c, got = policy(tag, **kw)
    check(i, got == want and c.rc == 0 and len(c.reqs) == 1, "%s：執行的 hook=%s（預期 %s）rc=%s stderr=%s" % (label, got, want, c.rc, one(c.err, 120)))

# ---------- 11 HTTP hook 與非 command 類型 ----------
c = Case("h1", user={"hooks": {"SessionStart": [{"hooks": [{"type": "http", "url": URL + "/h1ss"}]}], "UserPromptSubmit": [{"hooks": [{"type": "http", "url": URL + "/h1up"}]}]}})
REQS["h1ss"], REQS["h1up"] = [], []
c.run("-p", "go")
check("11", c.rc == 0 and not REQS["h1ss"] and len(REQS["h1up"]) >= 1 and re.search(r"SessionStart.*command", c.err),
      "SessionStart HTTP hook：收到 %d 次（對照 UserPromptSubmit HTTP hook 收到 %d 次）stderr=%s" % (len(REQS["h1ss"]), len(REQS["h1up"]), one(c.err, 200)))

# ---------- 12 尚未支援的輸出欄位與 CLAUDE_ENV_FILE ----------
out = json.dumps({"hookSpecificOutput": {"hookEventName": "SessionStart", "watchPaths": ["/x"], "reloadSkills": True, "additionalContext": "CTX-W"}})
c = Case("w1", user=ss(cmd("w1", "h", out=out))).run("-p", "go")
w = [l for l in c.err.split("\n") if "not supported" in l]
check("12a", len(w) == 2 and any("watchPaths" in l for l in w) and any("reloadSkills" in l for l in w) and "CTX-W" in allt(c), "watchPaths、reloadSkills 各警告一次：%s" % w)
out = json.dumps({"hookSpecificOutput": {"hookEventName": "SessionStart", "sessionTitle": "T1", "initialUserMessage": "INIT-MSG"}})
c = Case("w2", user=ss(cmd("w2", "h", out=out))).run("-p", "go")
info("12b", "本 PR 範圍外：sessionTitle／initialUserMessage 的實際行為：請求 %d 次、含 INIT-MSG=%s stderr=%s" % (len(c.reqs), "INIT-MSG" in allt(c), one(c.err, 300)))
c = Case("w3", user={"hooks": {"SessionStart": [{"hooks": [{"type": "command", "command": "echo \"ENVFILE=[${CLAUDE_ENV_FILE:-unset}]\""}]}]}}).run("-p", "go")
info("12c", "本 PR 範圍外：CLAUDE_ENV_FILE：%s" % re.findall(r"ENVFILE=\[[^\]]*\]", allt(c)))


# ---------- 13 資料夾信任（互動；非 git 與 git repo） ----------
def trust(tag, git):
    u = ss(cmd(tag, "user", out="CTX-U"))
    c = Case(tag, user=u, project=ss(cmd(tag, "project", out="CTX-P")))
    if git:
        subprocess.run(["git", "init", "-q", c.proj], env=c.env, check=True)
    c.tui()
    shown = c.wait("Trust this folder", 30)
    time.sleep(5)
    before = sorted(r["name"] for r in log(c))
    c.tm("send-keys", "-t", c.tag, "Down")
    time.sleep(0.4)
    c.tm("send-keys", "-t", c.tag, "Enter")
    waitfor(lambda: len(log(c, "end")) >= 2, 15)
    after = sorted(r["name"] for r in log(c))
    return c, shown, before, after


for tag, i, git in [("tn", "13a", False), ("tg", "13b", True)]:
    c, shown, before, after = trust(tag, git)
    check(i, shown and before == [] and after == ["project", "user"] and not c.reqs,
          "%s 未信任：對話框=%s 停 5 秒時執行的 hook=%s；選 Yes 後=%s" % ("git repo" if git else "非 git 目錄", shown, before, after))
c = Case("tx", user=ss(cmd("tx", "user", out="CTX-U")), project=ss(cmd("tx", "project", out="CTX-P")))
c.tui()
shown = c.wait("Trust this folder", 30)
c.tm("send-keys", "-t", c.tag, "Escape")
time.sleep(3)
check("13c", shown and not log(c), "按 Esc 拒絕：執行的 hook=%s" % [r["name"] for r in log(c)])
c = Case("tp", user=ss(cmd("tp", "user", out="CTX-U"))).run("-p", "go")
check("13d", [r["name"] for r in log(c)] == ["user"] and c.rc == 0, "-p 未信任照常執行：%s rc=%s" % ([r["name"] for r in log(c)], c.rc))

# ---------- 14 沒有設定 hook ----------
c = Case("n0").run("-p", "USERPROMPT")
check("14", c.rc == 0 and len(c.reqs) == 1 and "SessionStart" not in allt(c) + c.err, "沒設定 hook：請求與 stderr 沒有 SessionStart（對照 1a）")
finish()
PY
