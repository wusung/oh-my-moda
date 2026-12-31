#!/usr/bin/env bash
# 驗收腳本 CC-ALLTOOLS（REQ-250 AC-250-R03（2026-12-31 修訂）、R04（2026-12-20 修訂）、R05；停用工具的錯誤文字依 REQ-016 FR-016-07）。
# 用法：bash <本檔> <沙盒路徑> <執行檔>。以 127.0.0.1 stub 實跑 -p --output-format stream-json 與 tmux 互動。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
python3 -I - "$SB" "$BIN" "$HERE" CC-ALLTOOLS <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

TRUST = {"OMMD_TRUST_WORKSPACE": "1"}
P = ("-p", "--output-format", "stream-json", "--verbose", "hello")


def init_of(c):
    for l in c.out.splitlines():
        try:
            j = json.loads(l)
        except ValueError:
            continue
        if isinstance(j, dict) and j.get("subtype") == "init":
            return j.get("tools")


def sent_of(c):
    return next((r["tools"] for r in c.reqs if r["tools"]), c.reqs[0]["tools"] if c.reqs else None)


def errs(c):
    # 點名 --tools 或未知名稱、或 error 開頭的行（與本項無關的警告不算）
    return [l for l in c.err.splitlines() if re.search(r"--tools|bogus|unknown tool|未知工具|^error|panic", l, re.I)]


low = lambda x: None if x is None else sorted(str(t).lower() for t in x)


def r04(i, value, want):
    c = Case("r4" + i, env=TRUST)
    c.run("--tools", value, *P)
    init, sent, err = init_of(c), sent_of(c), errs(c)
    check("R04-" + i, c.rc == 0 and low(init) == want and low(sent) == want and not err,
          "--tools %r：結束碼=%s、init tools=%s、送模型的工具=%s、錯誤輸出=%s（應為 0、%s、%s、沒有）" % (value, c.rc, init, sent, err or "沒有", want, want))


par([lambda: r04("a", "", []), lambda: r04("b", "Bogus", []), lambda: r04("c", "Read,Bogus", ["read"])], 3)

# R03：預設集合
runs = {k: Case("r3" + k, env=TRUST).run(*a, *P) for k, a in (("none", ()), ("default", ("--tools", "default")), ("bash", ("--tools", "Bash")))}
i0, i1, i2 = (init_of(runs[k]) for k in ("none", "default", "bash"))
s0, s1, s2 = (sent_of(runs[k]) for k in ("none", "default", "bash"))
need = {"Read", "Write", "Edit", "Glob", "Grep", "Bash", "WebFetch"}
info("R03", "不給 --tools 的 init tools（%d 個）=%s" % (len(i0 or []), i0))
info("R03", "不給 --tools 送模型的工具（%d 個）=%s" % (len(s0 or []), s0))
# 名稱比對不分大小寫：usage.md「--tools 比對不分大小寫」；對外名稱改 CC 寫法屬 D-069（Pending），實際字串另列 INFO。
miss = sorted(x for x in need if x.lower() not in (low(i0) or []))
check("R03-a", runs["none"].rc == 0 and not miss, "不給 --tools：結束碼=%s、init 缺少=%s（應含 %s，不分大小寫）" % (runs["none"].rc, miss or "無", sorted(need)))
check("R03-b", runs["default"].rc == 0 and i0 is not None and i0 == i1 and s0 == s1, "--tools default 與不給：init 逐項相同=%s、送模型清單相同=%s、結束碼=%s" % (i0 == i1, s0 == s1, runs["default"].rc))
check("R03-c", runs["bash"].rc == 0 and low(i2) == ["bash"] and low(s2) == ["bash"], "對照 --tools Bash：init=%s、送模型=%s、結束碼=%s" % (i2, s2, runs["bash"].rc))


# R05：互動與 -p 一致
def tui(tag, args, answer=None, settings=None, prompt="QA-SAY hello"):
    c = Case(tag, env=TRUST, answer=answer, **({"user": settings} if settings else {}))
    c.tui(*args)
    ok = c.wait(PROMPT, 30)
    time.sleep(1)
    c.key(prompt)
    done = ok and c.wait("STUB-DONE", 30)
    return c, done


for k, a in (("default", ()), ("read", ("--tools", "Read")), ("bash", ("--tools", "Bash"))):
    pc = Case("r5p" + k, env=TRUST).run(*a, *P)
    ic, done = tui("r5i" + k, a)
    ps, its = sent_of(pc), sent_of(ic)
    # usage.md（D-065）：-p 不提供 EnterPlanMode、ExitPlanMode，預設集合在互動模式恰多這兩個；其餘須逐項相同。
    plan = {"EnterPlanMode", "ExitPlanMode"} if k == "default" else set()
    check("R05-list-" + k, done and ps is not None and set(its or []) - set(ps) == plan and [x for x in its if x not in plan] == ps,
          "%s：互動完成=%s；-p 送模型工具 %d 個、互動 %d 個；只在互動=%s、只在 -p=%s" % (" ".join(a) or "不給 --tools", done, len(ps or []), len(its or []),
                                                                        sorted(set(its or []) - set(ps or [])), sorted(set(ps or []) - set(its or []))))


ALLOW = {"permissions": {"allow": ["Bash(touch *)"]}}


def call(tag, tools, inter, name="bash"):   # 模型用的是送給它的工具名（本版為小寫 bash）
    mark = "%s/%s/probe.txt" % (ROOT, tag)
    ans = script([(name, {"command": "touch " + mark})])
    if inter:
        c, done = tui(tag, ("--tools", tools), answer=ans, settings=ALLOW)
        out = c.screen()
    else:
        c = Case(tag, env=TRUST, answer=ans, user=ALLOW).run("--tools", tools, *P)
        out, done = c.out + c.err, c.rc == 0 and "STUB-DONE" in c.out
    res = c.results
    return done, os.path.exists(mark), res[-1] if res else {}, re.search("panic", out, re.I) is not None


for n, inter in (("p", False), ("i", True)):
    done, ran, res, panic = call("r5d" + n, "Read", inter)
    txt = text_of(res.get("content"))
    check("R05-disabled-" + n, done and not ran and res.get("is_error") is True and "no such tool available: bash" in txt.lower() and not panic,
          "%s --tools Read 呼叫 bash：迴圈繼續到 STUB-DONE=%s、已執行=%s、is_error=%s、tool_result「%s」、panic=%s" % ("互動" if inter else "-p", done, ran, res.get("is_error"), one(txt, 200), panic))
    done, ran, res, panic = call("r5c" + n, "Bash", inter)
    check("R05-control-" + n, done and ran and not res.get("is_error") and not panic,
          "對照 %s --tools Bash 同一呼叫：完成=%s、已執行=%s、is_error=%s" % ("互動" if inter else "-p", done, ran, res.get("is_error")))

done, ran, res, panic = call("r5cc", "Bash", False, name="Bash")
info("R05", "-p --tools Bash，模型以 CC 寫法 Bash 呼叫（D-069 範圍）：已執行=%s、is_error=%s、tool_result「%s」" % (ran, res.get("is_error"), one(text_of(res.get("content")), 200)))

# R06 六件套（REQ-250 §5.1～5.6）：先列送給模型的參數名稱
sc = Case("r6s", env=TRUST).run(*P)
for t in next(r["req"]["tools"] for r in sc.reqs if r["tools"]):
    if t["name"] in ("read", "write", "edit", "bash", "glob", "grep"):
        info("R06-schema", "%s：%s 必填=%s" % (t["name"], sorted(t["input_schema"].get("properties", {})), t["input_schema"].get("required")))

BYPASS = ("--permission-mode", "bypassPermissions")


def use(tag, calls, files=None, args=(), git=False):
    """stub 依序呼叫 calls；回傳 (case, 每次呼叫的 (is_error, 文字), 各請求到達時間)。"""
    ts, inner = [], script(calls)
    def ans(r):
        ts.append(time.time())
        return inner(r)
    c = Case(tag, env=TRUST, answer=ans)
    for name, body in (files or {}).items():
        put(c.proj + "/" + name, body)
    if git:
        subprocess.run(["git", "init", "-q", c.proj], env=c.env, check=True)
    c.run(*BYPASS, *args, *P)
    return c, [(bool(b.get("is_error")), text_of(b.get("content"))) for b in c.results], ts


def body(c, name):
    p = c.proj + "/" + name
    return open(p, encoding="utf-8").read() if os.path.exists(p) else None


def ok(c, res, n):
    return c.rc == 0 and len(res) == n and "STUB-DONE" in c.out and "panicked" not in c.err


show = lambda res: "；".join("is_error=%s「%s」" % (e, one(t, 160)) for e, t in res)
L20 = "".join("L%02d\n" % i for i in range(1, 21))


def read_cases():
    c, r, _ = use("r611", [("read", {"path": "f.txt", "offset": 5, "limit": 10})], {"f.txt": L20})
    t = r[0][1] if r else ""
    if t.startswith("{"):   # tool_result 為 JSON 物件時取 content
        t = json.loads(t).get("content", t)
    nums = [(int(a), int(b)) for a, b in re.findall(r"^\s*(\d+)\t\s*L(\d\d)$", t, re.M)]
    check("01-01", ok(c, r, 1) and not r[0][0] and nums == [(i, i) for i in range(5, 15)] and "L04" not in t and "L15" not in t, "read offset=5 limit=10：(行號,內容) =%s；原文「%s」" % (nums, one(t, 200)))
    c, r, _ = use("r612", [("read", {"path": "no-such.txt"})])
    check("01-02", ok(c, r, 1) and r[0][0] and re.search(r"no-such|not found|No such|不存在", r[0][1]), "read 不存在的檔：" + show(r))
    a = init_of(Case("r613a", env=TRUST).run("--tools", "", *P))
    b = init_of(Case("r613b", env=TRUST).run("--tools", "Read", *P))
    check("01-03", a == [] and low(b) == ["read"], '--tools "" init=%s；--tools Read init=%s' % (a, b))


def write_cases():
    c, r, _ = use("r621", [("write", {"path": "f.txt", "content": "NEW\n"})], {"f.txt": "OLD\n"})
    check("02-01", ok(c, r, 1) and r[0][0] and body(c, "f.txt") == "OLD\n", "沒讀過就覆寫：%s；檔案內容=%r（應回錯誤、維持 OLD）" % (show(r), body(c, "f.txt")))
    c, r, _ = use("r621c", [("read", {"path": "f.txt"}), ("write", {"path": "f.txt", "content": "NEW\n"})], {"f.txt": "OLD\n"})
    check("02-01-對照", ok(c, r, 2) and not r[1][0] and body(c, "f.txt") == "NEW\n", "先 read 再覆寫：%s；檔案內容=%r" % (show(r[1:]), body(c, "f.txt")))
    text = "中文 line1\n\ttab line2\nno-eol"
    c, r, _ = use("r622", [("write", {"path": "new.txt", "content": text})])
    check("02-02", ok(c, r, 1) and not r[0][0] and body(c, "new.txt") == text, "寫新檔：%s；內容逐字相同=%s" % (show(r), body(c, "new.txt") == text))
    c, r, _ = use("r623", [("write", {"path": "nodir/sub/new.txt", "content": "x"})])
    check("02-03", ok(c, r, 1) and r[0][0] and body(c, "nodir/sub/new.txt") is None, "父目錄不存在：%s；檔案被建立=%s（REQ 要求明確錯誤）" % (show(r), body(c, "nodir/sub/new.txt") is not None))


def edit_cases():
    rd = ("read", {"path": "f.txt"})
    ed = lambda old, new, **k: ("edit", dict(path="f.txt", old_string=old, new_string=new, **k))
    for i, calls, src, want, err in (("03-01", [rd, ed("bbb", "BBB")], "aaa\nbbb\nccc\n", "aaa\nBBB\nccc\n", False),
                                     ("03-02", [rd, ed("x", "Y", replace_all=True)], "x\nm\nx\nx\n", "Y\nm\nY\nY\n", False),
                                     ("03-03", [rd, ed("zzz", "Y")], "aaa\n", "aaa\n", True),
                                     ("03-04", [ed("aaa", "Y")], "aaa\n", "aaa\n", True),
                                     ("03-04-對照read", [rd, ed("aaa", "Y")], "aaa\n", "Y\n", False),
                                     ("03-04-對照cat", [("bash", {"command": "cat f.txt"}), ed("aaa", "Y")], "aaa\n", "Y\n", False),
                                     ("03-04-cat管線", [("bash", {"command": "cat f.txt | head"}), ed("aaa", "Y")], "aaa\n", "aaa\n", True)):
        c, r, _ = use("r63-%d" % len(REQS), calls, {"f.txt": src})
        check(i, ok(c, r, len(calls)) and r[-1][0] == err and body(c, "f.txt") == want, "%s；檔案內容=%r（應 %r，is_error=%s）" % (show(r[-1:]), body(c, "f.txt"), want, err))


def bash_cases():
    c, r, ts = use("r641", [("bash", {"command": "sleep 60", "timeout": 5})])
    el = ts[1] - ts[0] if len(ts) > 1 else -1
    check("04-01", ok(c, r, 1) and r[0][0] and 4 <= el <= 15 and re.search(r"time(d)? ?out|逾時|超時", r[0][1], re.I), "timeout=5 跑 sleep 60：%.1f 秒後回結果；%s" % (el, show(r)))
    c, r, ts = use("r641c", [("bash", {"command": "sleep 1 && echo QA-OK", "timeout": 5})])
    check("04-01-對照", ok(c, r, 1) and not r[0][0] and "QA-OK" in r[0][1], "timeout=5 跑 sleep 1：" + show(r))
    c, r, ts = use("r642", [("bash", {"command": "sleep 8", "run_in_background": True})])
    el = ts[1] - ts[0] if len(ts) > 1 else -1
    c2, r2, ts2 = use("r642c", [("bash", {"command": "sleep 8"})])
    el2 = ts2[1] - ts2[0] if len(ts2) > 1 else -1
    check("04-02", ok(c, r, 1) and not r[0][0] and 0 <= el < 4 and el2 >= 7.5, "run_in_background=true：%.1f 秒回結果（對照不帶此參數 %.1f 秒）；%s" % (el, el2, show(r)))
    D = "QA-DESC-7431"
    call_ = ("bash", {"command": "true", "description": D})
    c = Case("r643", env=TRUST, answer=script([call_]))
    c.tui(*BYPASS)
    c.wait(PROMPT, 30); time.sleep(1); c.key("QA-SAY go")
    w = c.wait("STUB-DONE", 30)
    scr = c.screen()
    dbg_c, _, _ = use("r643d", [call_], args=("--debug-file", ROOT + "/r643d.debug"))
    dbg = open(ROOT + "/r643d.debug", errors="replace").read() if os.path.exists(ROOT + "/r643d.debug") else ""
    # 第二個顯示面：Manual 模式的權限詢問畫面
    ac = Case("r643a", env=TRUST, answer=script([("bash", {"command": "touch qa-probe.txt", "description": D})]))
    ac.tui()
    ac.wait(PROMPT, 30); time.sleep(1); ac.key("QA-SAY go")
    asked = ac.wait(r"Allow this action\?|Do you want to", 30)
    ask = ac.screen()
    saved = [p for p, _, fs in os.walk(c.home) for f in fs if D in open(os.path.join(p, f), errors="replace").read()]
    info("R06", "description 寫入假 HOME 下檔案（會話紀錄）的目錄數=%d" % len(saved))
    check("04-03", w and asked and (D in scr or D in dbg or D in ask), "description：執行畫面含=%s、debug log（%d 位元組）含=%s、權限詢問畫面含=%s；詢問畫面「%s」" % (D in scr, len(dbg), D in dbg, D in ask, one(ask[-700:], 300)))


def glob_cases():
    tree = {"src/a.rs": "", "src/b.txt": "", "other/c.rs": "", "top.rs": ""}
    c, r, _ = use("r651", [("glob", {"pattern": "*.rs", "path": "src"})], tree)
    t = r[0][1] if r else ""
    check("05-01", ok(c, r, 1) and not r[0][0] and "a.rs" in t and not any(x in t for x in ("b.txt", "c.rs", "top.rs")), 'glob("*.rs", path="src")：' + show(r))
    c, r, _ = use("r652", [("glob", {"pattern": "**/*.rs"})], {".gitignore": "ignored.rs\n", "ignored.rs": "", "kept.rs": ""}, git=True)
    t = r[0][1] if r else ""
    check("05-02", ok(c, r, 1) and "kept.rs" in t and "ignored.rs" not in t, ".gitignore 列 ignored.rs：" + show(r))
    many = {"n%d.rs" % i: "" for i in range(8)}
    c, r, _ = use("r653", [("glob", {"pattern": "*.rs", "limit": 5})], many)
    n5 = len(re.findall(r"n\d\.rs", r[0][1])) if r else -1
    c2, r2, _ = use("r653c", [("glob", {"pattern": "*.rs"})], many)
    n8 = len(re.findall(r"n\d\.rs", r2[0][1])) if r2 else -1
    check("05-03", ok(c, r, 1) and 0 < n5 <= 5 and n8 == 8, "limit=5 回傳 %d 個（對照不帶 limit %d 個）" % (n5, n8))


def grep_cases():
    f = {"src/t.txt": "".join("TODO item%02d\n" % i for i in range(1, 16))}
    count = lambda t: len(re.findall(r"item\d\d", t))
    c, r, _ = use("r661", [("grep", {"pattern": "TODO", "path": "src", "head_limit": 10, "output_mode": "content"})], f)
    t = r[0][1] if r else ""
    numbered = len(re.findall(r"(?:^|[:\s])(\d+)[:\-|\t ]\s*TODO item", t, re.M))
    check("06-01", ok(c, r, 1) and not r[0][0] and 0 < count(t) <= 10 and numbered == count(t), "head_limit=10：回傳 %d 筆、帶行號 %d 筆；原文「%s」" % (count(t), numbered, one(t, 250)))
    c, r, _ = use("r662", [("grep", {"pattern": "todo", "path": "src", "-i": True, "output_mode": "content"})], f)
    c2, r2, _ = use("r662c", [("grep", {"pattern": "todo", "path": "src", "output_mode": "content"})], f)
    a, b = count(r[0][1]) if r else -1, count(r2[0][1]) if r2 else -1
    check("06-02", ok(c, r, 1) and a == 15 and b == 0, "-i 搜 todo 命中 %d 筆（應 15）、不帶 -i 命中 %d 筆（應 0）" % (a, b))
    c, r, _ = use("r663", [("grep", {"pattern": "NO-SUCH-STRING", "path": "src"})], f)
    check("06-03", ok(c, r, 1) and not r[0][0] and count(r[0][1]) == 0, "無匹配：" + show(r))


for fn in (read_cases, write_cases, edit_cases, bash_cases, glob_cases, grep_cases):
    try:
        fn()
    except Exception as ex:
        check("R06-" + fn.__name__, False, "腳本例外 %r" % ex)

for i, m in (("R01","總表列齊 9 種內建工具（文件條件，PM 已核對）"), ("R02", "每個缺口都有 FR 與 AC（文件條件，PM 已核對）")):
    print("SKIP %s %s" % (i, m))
finish()
PY
