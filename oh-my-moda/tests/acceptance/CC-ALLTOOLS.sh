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

for i, m in (("R01","總表列齊 9 種內建工具（文件條件，本輪未驗）"), ("R02", "每個缺口都有 FR 與 AC（文件條件，本輪未驗）"), ("R06", "六件套行為對齊（本輪未驗）")):
    print("SKIP %s %s" % (i, m))
finish()
PY
