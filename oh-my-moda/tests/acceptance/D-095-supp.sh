#!/usr/bin/env bash
# D-095 補測腳本（僅補測、不判定；驗收檔 docs/acceptance/D-095.md 的「## 重驗（補測）」段）。
# 範圍：(1) #8 plan 模式的有變更 remove（-p 與互動 plan）；(2) #20 SendMessage、ListAgents、AskUserQuestion、ToolSearch 是否提供給模型，與免權限行為。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 模型是 127.0.0.1 stub；stub 記錄每次請求的 tools 清單，判斷工具是否提供給模型。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-095-supp-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "$0")" && pwd)
python3 -I - "$SB" "$BIN" "$HERE" D-095-supp <<'PY'
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾

ASK = r"1\. Yes[ \t]*\n[ \t]*(?:❯[ \t]*)?2\. No"    # SA-355 M12：核准改為 Yes／No 選單（舊：Allow this action?）
def pick_no(c): c.tm("send-keys", "-t", c.tag, "-l", "2")     # 數字 2 = No（不送 Enter；選 No 會中斷回合）
def pick_yes(c): c.tm("send-keys", "-t", c.tag, "Enter")      # Enter = 游標所在的 Yes（游標預設在第 1 項）
MAN = ("--permission-mode", "default")
PLAN = ("--permission-mode", "plan")
DENIED = r"(?i)permission|denied|approval|not allowed|blocked"
REJ = DENIED + r'|"error"|No such tool'
GONE = "No such tool available: "
UUID = "00000000-0000-4000-8000-000000000000"
GE = {"GIT_AUTHOR_NAME": "qa", "GIT_AUTHOR_EMAIL": "qa@example.invalid", "GIT_COMMITTER_NAME": "qa", "GIT_COMMITTER_EMAIL": "qa@example.invalid"}


def git(c, *a):
    return subprocess.run(["git", "-C", c.proj, *a], env=dict(os.environ, HOME=c.home, **GE), stdout=subprocess.PIPE, stderr=subprocess.DEVNULL).stdout.decode("utf-8", "replace")


def gitw(p, *a):
    return subprocess.run(["git", "-C", p, *a], env=dict(os.environ, **GE), stdout=subprocess.PIPE, stderr=subprocess.DEVNULL).stdout.decode("utf-8", "replace")


def repo(c):
    put(c.proj + "/f.txt", "QA-DATA\n")
    git(c, "init", "-q", "-b", "main"); git(c, "add", "-A"); git(c, "commit", "-q", "-m", "init")
    git(c, "worktree", "add", "-q", "-b", "wt-out1", c.d + "/out1")


def wt_count(c):
    return len([l for l in git(c, "worktree", "list", "--porcelain").splitlines() if l.startswith("worktree ")])


def offered(c):
    return c.reqs[0]["tools"] if c.reqs else None


def turns(plan):
    """plan：{使用者訊息: (工具, 參數)}。新一輪使用者訊息觸發工具呼叫；工具結果之後回 T-DONE。"""
    def f(r):
        if r["last"].strip() in plan and not r["results"]:
            return {"tool": plan[r["last"].strip()][0], "input": plan[r["last"].strip()][1]}
        return {"text": "T-DONE"}
    return f


def wait_for(c, cond, t=25):
    end = time.time() + t
    while time.time() < end:
        s = c.screen()
        if cond(s):
            return s
        time.sleep(0.3)
    return c.screen()


def done2(s):
    return re.search(ASK, s) is not None or s.count("T-DONE") >= 2


# ---- (1) #8：shell 建立未追蹤檔 → ommd 送 remove（plan 模式，-p 與互動）----
# remove 只能移除本會話以 name 建立的 worktree（ExitWorktree_tool：Entry::Existing 一律拒絕），
# 所以 worktree 由 ommd 以 name 建立，shell 在兩輪之間（-p 用 --resume 另一行程）建立未追蹤檔。
def s8(label, mode, discard, interactive, answer, expect_remove, expect_prompts):
    t = "s8-" + label
    c = Case(t)
    repo(c)
    wt = c.proj + "/.claude/worktrees/worktree-nm8"   # name 建立的路徑為 worktree-<name>
    args = {"action": "remove", **({"discard_changes": True} if discard else {})}
    ANSWER[t] = turns({"hi": ("EnterWorktreeTool", {"name": "nm8"}), "go": ("ExitWorktreeTool", args)})
    if interactive:
        c.tui(*mode)
        ready = c.wait(PROMPT)
        if ready:
            time.sleep(0.5); c.key("hi"); wait_for(c, lambda s: s.count("T-DONE") >= 1)
    else:
        ready = True
        c.run(*mode, "--session-id", SID8(label), "-p", "hi")
    entered = os.path.isdir(wt)
    rc = subprocess.run(["touch", wt + "/untracked-s8.txt"]).returncode       # 不經 ommd：shell 建立未追蹤檔
    st = gitw(wt, "status", "--porcelain").strip()
    prompts = None
    if interactive and ready:
        c.key("go")
        s = wait_for(c, done2)
        prompts = len(re.findall(ASK, s))
        if prompts and answer:
            (pick_no if answer == "n" else pick_yes)(c)
            wait_for(c, lambda s: s.count("T-DONE") >= 2)
    elif not interactive:
        c.run(*mode, "--resume", SID8(label), "-p", "go")
    res = [text_of(x) for x in c.results]
    enter = res[0] if res else "(無結果)"
    exitr = res[-1] if len(res) >= 2 else "(無結果)"
    removed = not os.path.exists(wt)
    kept = os.path.exists(wt + "/untracked-s8.txt")
    ok = ready and entered and rc == 0 and st.startswith("??") and removed == expect_remove and kept == (not expect_remove) and prompts == expect_prompts \
        and not re.search(REJ, enter) and (expect_remove or (answer == "n" and exitr == "(無結果)") or re.search(r"(?i)uncommitted|discard|permission|denied|approval", exitr) is not None)   # SA-355 M12：選 No 中斷回合，無 tool_result（舊：要有拒絕訊息）
    check("8/" + label, ok,
          "plan 模式 remove（%s，discard_changes=%s，互動答=%s）：進入=%s；shell touch rc=%s；前置 status「%s」；詢問次數=%s；ExitWorktree「%s」；移除=%s；未追蹤檔保留=%s；worktree 數 3→%d"
          % ("互動" if interactive else "-p", discard, answer, entered, rc, st, prompts, one(exitr, 220), removed, kept, wt_count(c)))


def SID8(label):
    return "00000000-0000-4000-8000-%012d" % sum(map(ord, label))


S8 = [
    ("plan-nodiscard-p", PLAN, False, False, None, False, None),
    ("plan-discard-p", PLAN, True, False, None, False, None),
    ("plan-nodiscard-tui", PLAN, False, True, None, False, 0),
    ("plan-discard-tui-n", PLAN, True, True, "n", False, 1),
    ("plan-discard-tui-y", PLAN, True, True, "y", True, 1),
]


# ---- (2) #20：SendMessage、ListAgents、AskUserQuestion、ToolSearch 是否提供給模型 ----
NAMES = [("AskUserQuestion", {"questions": []}), ("ToolSearch", {"query": "x"}), ("SendMessage", {"subagent_id": UUID, "message": "hi"}), ("ListAgents", {})]
FOUR = [n for n, _ in NAMES]
THREE = ["AskUserQuestion", "ToolSearch", "ListAgents"]


def session(c, *args):
    c.tui(*args)
    if not c.wait(PROMPT):
        return "未就緒"
    time.sleep(0.5)
    c.key("hi")
    c.wait(ASK + "|T-DONE|STUB-DONE", 25)
    s = c.screen()
    return "詢問" if re.search(ASK, s) else "不詢問" if re.search("T-DONE|STUB-DONE", s) else "逾時：" + one(s[-200:])


def p20_default_p():
    c = Case("p20-default-p", answer=script(NAMES))
    c.run(*MAN, "-p", "hi")
    o = offered(c) or []
    r = [text_of(x) for x in c.results]
    info("20/default-p-tools", "預設集合（無 --tools、無 settings.tools）送給模型的工具：%s" % o)
    check("20/default-p", not any(n in o for n in FOUR) and len(r) == 4 and all(GONE + n in x for n, x in zip(FOUR, r)),
          "預設集合 -p：四個名稱提供給模型=%s；呼叫結果 %s" % ([n for n in FOUR if n in o], " | ".join("%s「%s」" % (n, one(x, 70)) for n, x in zip(FOUR, r))))


def p20_default_tui(name, args):
    c = Case("p20-tui-" + name, answer=script([(name, args)]))
    r = session(c, *MAN)
    o = offered(c) or []
    res = [text_of(x) for x in c.results]
    check("20/tui-" + name, name not in o and r == "不詢問" and bool(res) and GONE + name in res[0],
          "預設集合互動 Manual 呼叫 %s：提供給模型=%s；%s；結果「%s」" % (name, name in o, r, one(res[0] if res else "(無結果)", 120)))


def p20_cli_tools(tag, names, want):
    # REQ-016 FR-016-03、AC-016-05；REQ-250 AC-250-R04：未知／未提供的名稱靜默忽略（exit 0、不印錯誤），只註冊認得的名稱。
    c = Case(tag)
    c.run("--tools", ",".join(names), *MAN, "-p", "hi")
    check("20/cli-" + tag, c.rc == 0 and not re.search(r"(?i)unknown tool", c.err) and offered(c) == want,
          "--tools %s -p：rc=%s；%s；送給模型=%s（預期 %s）" % (",".join(names), c.rc, one(c.err.replace(ROOT, "<ROOT>"), 150), offered(c), want))


def p20_settings(tag, names, calls, interactive):
    c = Case(tag, answer=script(calls), user={"tools": names})  # calls 為 [(工具, 參數)…]
    if interactive:
        r = session(c, *MAN)
    else:
        c.run(*MAN, "-p", "hi")
        r = "（-p）"
    o = offered(c) or []
    info("20/settings-" + tag + "-requests", "請求數=%d；各請求工具清單=%s" % (len(c.reqs), [r["tools"] for r in c.reqs]))
    res = [text_of(x) for x in c.results]
    rt = " | ".join(one(x, 80) for x in res) or "(無結果)"
    if names == THREE:
        ok = not any(n in o for n in THREE) and bool(res) and all(GONE in x for x in res) and not any(re.search(ASK, text_of(x)) for x in res)
        check("20/settings-" + tag, ok, "user settings tools=%s %s：提供給模型=%s；結果 %s" % (names, "互動 Manual" if interactive else "-p", o, rt))
    else:
        ok = "sendmessage" in o and bool(res) and not re.search(DENIED, res[0]) and r in ("不詢問", "（-p）")   # 互動段另列 o 的全部工具，見 requests 行
        check("20/settings-" + tag, ok, "user settings tools=%s（條件成立）%s：提供給模型=%s；%s；結果「%s」" % (names, "互動 Manual" if interactive else "-p", o, r, rt))


JOBS = [lambda x=x: s8(*x) for x in S8]
JOBS += [lambda: p20_default_p(), lambda: p20_cli_tools("p20-cli-three", THREE, []), lambda: p20_cli_tools("p20-cli-sendmessage", ["SendMessage"], ["sendmessage"]),
         lambda: p20_cli_tools("p20-cli-read-bogus", ["Read", "Bogus"], ["read"])]   # 對照：認得的 Read 必須仍在（AC-016-05），忽略全部名稱即 FAIL
JOBS += [lambda n=n, a=a: p20_default_tui(n, a) for n, a in NAMES]
JOBS += [lambda: p20_settings("three-p", THREE, NAMES, False), lambda: p20_settings("send-p", ["SendMessage"], [("sendmessage", {"subagent_id": UUID, "message": "hi"})], False),
         lambda: p20_settings("send-tui", ["SendMessage"], [("sendmessage", {"subagent_id": UUID, "message": "hi"})], True)]
par(JOBS, 6)
finish()
PY
