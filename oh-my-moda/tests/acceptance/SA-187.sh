#!/usr/bin/env bash
# 驗收腳本 SA-187（REQ：docs/requirements/sa/REQ-187-askuserquestion.md）。只驗第 1 段（PR #1106，AskUserQuestion 工具）。
# 逾時（AC-187-03～05、11）屬第 2 段，不在本腳本。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 3 分鐘（AC-187-02 等 125 秒）。需要 tmux。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-187 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

TOOL = "AskUserQuestion"


def q(question, header, labels, multi=None, desc=None):
    d = {"question": question, "header": header, "options": [{"label": l, "description": ("說明" + l) if desc is None else desc} for l in labels]}
    if multi is not None:
        d["multiSelect"] = multi
    return d


Q1 = q("要用哪個資料庫？", "資料庫", ["Postgres", "SQLite"])
Q2 = q("要哪些功能？", "功能", ["登入", "匯出", "通知"], True)


def asker(*inputs):
    """每一輪依序呼叫一次 AskUserQuestion；inputs 用完回 STUB-DONE。"""
    def f(r):
        if r["results"]:
            return {"text": "STUB-DONE-%d" % len(done(r))}
        n = len(done(r))
        return {"tool": TOOL, "input": {"questions": inputs[n]}} if n < len(inputs) else {"text": "STUB-DONE-end"}
    return f


def done(r):
    return [b for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]


def results(c):
    seen, out = set(), []
    for b in c.results:
        if b["tool_use_id"] not in seen:
            seen.add(b["tool_use_id"])
            out.append((text_of(b.get("content")), bool(b.get("is_error"))))
    return out


def start(tag, *inputs, args=(), **layers):
    c = Case(tag, answer=asker(*inputs), env={"OMMD_TRUST_WORKSPACE": "1"}, **layers)
    c.tui(*args)
    assert c.wait(PROMPT, 30), c.screen()
    time.sleep(1)
    c.key("go")
    return c


def vis(c):
    return c.tm("capture-pane", "-p", "-J", "-t", c.tag)


def card(c, t=20):
    end = time.time() + t
    while time.time() < end:
        if re.search(r"to navigate|esc to cancel", vis(c)):
            time.sleep(0.5)
            return True
        time.sleep(0.2)
    return False


def press(c, *keys, literal=False):
    for k in keys:
        if literal:
            c.tm("send-keys", "-t", c.tag, "-l", k)
        else:
            c.tm("send-keys", "-t", c.tag, k)
        time.sleep(0.5)


def waitn(c, n, t=20):
    end = time.time() + t
    while time.time() < end:
        if len(c.reqs) >= n:
            time.sleep(1)
            return True
        time.sleep(0.2)
    return False


def ok_text(pairs):
    return "Your questions have been answered: %s. You can now continue with these answers in mind." % ", ".join('"%s"="%s"' % p for p in pairs)


# ---------- AC-187-01 ----------
def ac01():
    c = start("a01", [Q1, Q2])
    up = card(c)
    s1 = vis(c)
    press(c, "2", literal=True)
    s2 = vis(c)
    press(c, "1", "3", literal=True)
    s2b = vis(c)
    press(c, "Down", "Down", "Down", "Down", "Enter")
    s3 = vis(c)
    early = len(c.reqs)
    press(c, "1", literal=True)
    waitn(c, 2)
    res = results(c)
    want = ok_text([(Q1["question"], "SQLite"), (Q2["question"], "登入, 通知")])
    check("AC-187-01-畫面", up and all(x in s1 for x in ("資料庫", Q1["question"], "1. Postgres", "2. SQLite", "說明SQLite")) and Q2["question"] in s2 and "[✔] 登入" in s2b and "[✔] 通知" in s2b and "Submit answers" in s3,
          "第 1 題卡=%s；勾選畫面含 [✔]=%s；審閱頁=%s" % (up and Q1["question"] in s1, "[✔] 登入" in s2b, [l.strip() for l in s3.split("\n") if l.strip()][-7:]))
    check("AC-187-01-結果", early == 1 and res == [(want, False)], "送出前請求 %d 次；工具結果=%s" % (early, res))
    c.key("/exit")


# ---------- AC-187-02 ----------
def ac02():
    # qa_lib 的 tui() 以 timeout 120 啟動，本項要等超過 120 秒，改用 timeout 400。
    c = Case("a02", answer=asker([Q1]), env={"OMMD_TRUST_WORKSPACE": "1"})
    cmd_ = shlex.join(["env", "-i", *("%s=%s" % kv for kv in c.env.items() if kv[0] != "TERM"), "TERM=xterm-256color", "timeout", "400", BIN])
    with LOCK:
        c.tm("new-session", "-d", "-s", c.tag, "-x", "120", "-y", "40", "-c", c.proj, cmd_, ";", "set-option", "-g", "remain-on-exit", "on")
    assert c.wait(PROMPT, 30), c.screen()
    time.sleep(1)
    c.key("go")
    up = card(c)
    time.sleep(125)
    still = Q1["question"] in vis(c) and "to navigate" in vis(c)
    n = len(c.reqs)
    press(c, "1", literal=True)
    waitn(c, 2)
    check("AC-187-02", up and still and n == 1 and results(c) == [(ok_text([(Q1["question"], "Postgres")]), False)],
          "未設定逾時，125 秒後問題仍在=%s、請求 %d 次；之後作答結果=%s" % (still, n, results(c)))
    c.key("/exit")


# ---------- AC-187-06 ----------
def ac06():
    c = Case("p06", answer=asker([Q1]))
    t0 = time.time()
    c.run("-p", "go", t=40)
    el = time.time() - t0
    res = results(c)
    check("AC-187-06-p", TOOL not in c.reqs[0]["tools"] and res and res[0][0].startswith("No such tool available: AskUserQuestion") and res[0][1] and c.rc == 0 and el < 30 and "panic" not in c.err,
          "-p：tools 含 AskUserQuestion=%s；硬呼叫結果=%s；%.1fs rc=%s" % (TOOL in c.reqs[0]["tools"], one(res, 200), el, c.rc))
    d = start("i06", [Q1])
    card(d)
    check("AC-187-06-對照", TOOL in d.reqs[0]["tools"], "互動模式：tools 含 AskUserQuestion=%s" % (TOOL in d.reqs[0]["tools"]))
    spec = next((t for t in d.reqs[0]["req"]["tools"] if t["name"] == TOOL), {})
    ref_path = os.path.join(sys.argv[3], "..", "..", "..", "docs", "architecture", "SA-187", "cc-2.1.357-schema.json")
    ref = json.load(open(ref_path))
    ref = ref[0] if isinstance(ref, list) else ref
    ref_schema = dict(ref.get("input_schema", {}))
    ref_schema.pop("$schema", None)
    check("OQ-1-schema", spec.get("description") == ref.get("description") and spec.get("input_schema") == ref_schema,
          "工具說明逐字相同=%s、參數定義相同=%s（對照 cc-2.1.357-schema.json，去掉 $schema）" % (spec.get("description") == ref.get("description"), spec.get("input_schema") == ref_schema))
    press(d, "Escape")
    d.key("/exit")
    p = subprocess.run(["timeout", "40", BIN, "--interactive"], cwd=c.proj, env=dict(Case("n06", answer=asker([Q1]), env={"OMMD_TRUST_WORKSPACE": "1"}).env), input=b"go\n/exit\n", stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    res = " ".join(text_of(b.get("content")) for r in REQS["n06"] for b in r["results"])
    check("FR-187-08-非終端", "AskUserQuestion requires an interactive terminal" in res, "--interactive、stdin 是管線：工具結果=%s rc=%s" % (one(res, 150), p.returncode))


# ---------- AC-187-07、FR-187-11 ----------
def ac07():
    c = start("d07", [Q1], user={"permissions": {"deny": [TOOL]}})
    waitn(c, 2)
    res, s = results(c), c.screen()
    check("AC-187-07-deny", res and res[0][1] and Q1["question"] not in s and "Submit" not in s, "deny AskUserQuestion：結果=%s；畫面出現提問=%s" % (one(res, 200), Q1["question"] in s))
    c.key("/exit")
    mark = ROOT + "/hook07"
    d = start("m07", [Q1], user={"hooks": {"PreToolUse": [{"matcher": TOOL, "hooks": [{"type": "command", "command": "touch " + shlex.quote(mark)}]}]}})
    up = card(d)
    s = vis(d)
    check("AC-187-07-免核准", up and Q1["question"] in s and not re.search(r"Allow|Do you want|\[y/n\]", s), "未 deny、Manual 模式：直接顯示提問卡、沒有核准選單=%s" % (up and "Allow" not in s))
    press(d, "1", literal=True)
    waitn(d, 2)
    check("FR-187-11-hook", os.path.exists(mark) and results(d) == [(ok_text([(Q1["question"], "Postgres")]), False)], "PreToolUse matcher AskUserQuestion 有執行=%s" % os.path.exists(mark))
    d.key("/exit")


# ---------- AC-187-08 ----------
def ac08():
    c = start("f08", [Q1])
    card(c)
    press(c, "3", literal=True)
    press(c, "改用 DuckDB 123", literal=True)
    press(c, "Enter")
    waitn(c, 2)
    res = results(c)
    want = 'The user answered: "%s"="改用 DuckDB 123". Read the answers carefully — they may request clarification, changes, or that you not proceed — and follow what they actually say.' % Q1["question"]
    check("AC-187-08", res == [(want, False)], "Other 自填：工具結果=%s" % res)
    c.key("/exit")


# ---------- AC-187-09 ----------
def ac09():
    def answer(r):
        first = text_of(r["req"]["messages"][0].get("content"))
        if "QASUB" in first:
            return {"text": "SUB-DONE"}
        n = len(done(r))
        kinds = ["general-purpose", "qa-asker"]
        return {"tool": "Agent", "input": {"description": "x", "subagent_type": kinds[n], "prompt": "QASUB %s" % kinds[n]}} if n < 2 else {"text": "STUB-DONE"}
    c = Case("s09", answer=answer, env={"OMMD_TRUST_WORKSPACE": "1"})
    put(c.home + "/.claude/agents/qa-asker.md", "---\nname: qa-asker\ndescription: qa\ntools: AskUserQuestion, Read\n---\nqa agent\n")
    c.tui()
    c.wait(PROMPT, 30)
    time.sleep(1)
    c.key("go")
    c.wait("STUB-DONE", 40)
    main = [r for r in c.reqs if "QASUB" not in text_of(r["req"]["messages"][0].get("content"))]
    subs = {text_of(r["req"]["messages"][0].get("content")).split("QASUB ")[1].split()[0]: r["tools"] for r in c.reqs if "QASUB" in text_of(r["req"]["messages"][0].get("content"))}
    check("AC-187-09", main and TOOL in main[0]["tools"] and set(subs) == {"general-purpose", "qa-asker"} and all(TOOL not in t for t in subs.values()) and "read" in "".join(subs.get("qa-asker", [])).lower(),
          "主會話含=%s；子代理 tools：general-purpose 含=%s、明列 tools 的 qa-asker=%s" % (main and TOOL in main[0]["tools"], TOOL in subs.get("general-purpose", []), subs.get("qa-asker")))
    c.key("/exit")


# ---------- AC-187-10 ----------
def ac10():
    c = start("t10", [Q2], [Q2], [Q1])
    got, residue = [], []
    for i, keys in enumerate((["1"], ["2"], ["2"])):
        card(c)
        s = vis(c)
        s = s[s.rfind("Ask ·"):]    # 只看目前這張卡（畫面上方仍留著前一輪的卡）
        put(c.d + "/round%d.txt" % i, s)
        residue.append("✔]" in s or " ✔" in s)
        press(c, *keys, literal=True)
        if i < 2:
            press(c, "Down", "Down", "Down", "Down", "Enter")
        waitn(c, 2 * (i + 1))
        c.wait("STUB-DONE-%d" % (i + 1), 15)
        time.sleep(1)
        if i < 2:
            c.key("go")
    want = [ok_text([(Q2["question"], "登入")]), ok_text([(Q2["question"], "匯出")]), ok_text([(Q1["question"], "SQLite")])]
    got = [x for x, _ in results(c)]
    check("AC-187-10", got == want and residue == [False, False, False], "三輪結果=%s；每輪開始時的殘留勾選=%s" % ([g[34:-49] for g in got], residue))
    c.key("/exit")


# ---------- AC-187-12、FR-187-13 ----------
def ac12():
    c = start("e12", [q("空白標題與說明？", "", ["甲", "乙"], desc="")])
    up = card(c)
    s = vis(c)
    press(c, "1", literal=True)
    waitn(c, 2)
    check("AC-187-12-空字串", up and "1. 甲" in s and results(c) == [(ok_text([("空白標題與說明？", "甲")]), False)], "header／description 空字串：卡片顯示=%s 結果=%s" % (up, results(c)))
    c.key("/exit")
    for tag, inp, label in [("e12s", [q("型別？", "h", ["甲", "乙"], "true")], 'multiSelect="true"'),
                            ("e12q", [q("  ", "h", ["甲", "乙"])], "題目空白"),
                            ("e12l", [q("標籤？", "h", ["甲", " "])], "label 空白"),
                            ("e12o", [q("一個？", "h", ["甲"])], "只有一個選項")]:
        d = start(tag, inp)
        waitn(d, 2)
        res, s = results(d), d.screen()
        check("AC-187-12-" + tag[3:], res and res[0][1] and "to navigate" not in s and "esc to cancel" not in s, "%s → 錯誤=%s；顯示提問卡=%s" % (label, one(res, 220), "to navigate" in s))
        d.key("/exit")
    d = start("e12t", [q("型別？", "h", ["甲", "乙"], True)])
    up = card(d)
    check("AC-187-12-對照", up and "[ ] 甲" in vis(d), "multiSelect=true → 顯示多選框=%s" % ("[ ] 甲" in vis(d)))
    press(d, "Escape")
    d.key("/exit")


# ---------- FR-187-12 取消 ----------
def cancel():
    for tag, label, inp, keys in [("x1", "Esc", [Q1], ["Escape"]), ("x2", "Ctrl+C", [Q1], ["C-c"]), ("x3", "審閱頁 Cancel", [Q1, Q2], None)]:
        c = start(tag, inp)
        up = card(c)
        if keys:
            press(c, *keys)
        else:
            press(c, "1", literal=True)
            press(c, "Down", "Down", "Down", "Down", "Enter")
            press(c, "2", literal=True)
        time.sleep(3)
        n, s = len(c.reqs), vis(c)
        c.key("again")
        nxt = waitn(c, 2)
        done_ = c.wait("STUB-DONE", 10)
        put(c.d + "/after-cancel.txt", s)
        tail_ = [l.strip()[:80] for l in s.split("\n") if l.strip()][-7:]
        check("FR-187-12-" + tag, up and n == 1 and nxt and done_, "%s：之後 3 秒請求 %d 次（不送下一個請求）；下一回合正常=%s、有回覆=%s；取消後畫面末段=%s" % (label, n, nxt, done_, tail_))
        c.key("/exit")


par([ac01, ac02, ac06, ac07, ac08, ac09, ac10, ac12, cancel], 5)
finish()
PY
