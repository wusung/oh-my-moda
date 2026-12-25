#!/usr/bin/env bash
# 驗收腳本 D-163（defect；REQ 無，條件：backlog D-163 Notes「驗收（tmux）」三項＋其延伸的 #4 #5 #6，依 handoff/D-163-swe-20262273.md 的 AC 1～6）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。互動畫面以 tmux capture-pane 還原後判斷；模型為 127.0.0.1 stub。
# 判定「轉圈動畫列」：畫面上含 "(Ns)" 的列（動畫格式 `⠴ <工具名> (Ns)`）。等待輸入期間該列不得出現。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
export HOME="$SB/D-163-home"; mkdir -p "$HOME"   # INCIDENT-claude-json-purge：所有 ~ 路徑落在沙盒
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
# 固定 SHELL：tmux 以它啟動程式（見 ommd-qa-harness-tips：fish／dash 不 exec 時按鍵送不進去）
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-163 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # 視同已信任測試資料夾，不出現信任對話框
ASK = r"1\. Yes[ \t]*\n[ \t]*(?:❯[ \t]*)?2\. No"    # SA-355 M12：核准改為 Yes／No 選單（舊：Allow this action?）
OPT = r"3\. +keep-planning"
FEED = r"Tell the model what to change"
SPIN = r"\(\d+s\)"


def residue(scr):
    """畫面上的轉圈動畫列（應該只在工具執行中出現）。"""
    return [l.strip() for l in scr.splitlines() if re.search(SPIN, l)]


def secs(scr):
    m = re.findall(r"\((\d+)s\)", scr)
    return int(m[-1]) if m else -1


def until(cond, t):
    end = time.time() + t
    while time.time() < end:
        if cond():
            return True
        time.sleep(0.2)
    return False


class S:
    """互動 session；模型依佇列呼叫一個工具，回覆 STUB-DONE 結束該回合。"""
    def __init__(s, tag, *args):
        s.todo, s.n = [], 0

        def model(r):
            with LOCK:
                return s.todo.pop(0) if s.todo and r["tools"] else {"text": "STUB-DONE"}
        s.c = Case(tag, answer=model).tui(*args)
        s.up = s.c.wait(PROMPT)

    def go(s, tool, inp):
        s.n += 1
        s.todo.append({"tool": tool, "input": inp})
        s.c.key("QA-CALL-%d go" % s.n)

    def results_after(s, n0, t=30):
        until(lambda: len(s.c.results) > n0, t)
        time.sleep(0.3)
        return " ".join(text_of(x) for x in s.c.results[n0:])


def fb():
    """#1：ExitPlanMode 選 keep-planning 後，等待 3 秒以上，提示行與輸入中的文字仍可見；Enter 後模型收到意見。"""
    s = S("fb"); n0 = len(s.c.results); s.go("ExitPlanMode", {"plan": "QA-PLAN"})
    menu = s.c.wait(OPT, 25)
    s.c.key("3")
    feed = s.c.wait(FEED, 15)
    s.c.tm("send-keys", "-t", s.c.tag, "-l", "use-less-code")
    time.sleep(3.5)
    scr = s.c.screen()
    vis = feed and "use-less-code" in scr and not residue(scr)
    s.c.tm("send-keys", "-t", s.c.tag, "Enter")
    raw = s.results_after(n0)
    fed = any("use-less-code" in json.dumps(r["req"]) for r in s.c.reqs)
    return [("1", menu and vis, "選 keep-planning 後等 3.5 秒：選單=%s、提示行=%s、輸入可見=%s、轉圈列=%s" % (menu, feed, "use-less-code" in scr, residue(scr))),
            ("1b", "keep_planning" in raw and fed, "Enter 後 tool_result 含 keep_planning=%s、模型請求含意見=%s；tool_result「%s」" % ("keep_planning" in raw, fed, one(raw, 120)))]


def menu():
    """#2：ExitPlanMode 選單等待 3 秒以上，標題與所有選項完整可見；核准結果不變（選 2 → plan_approved）。"""
    s = S("menu"); n0 = len(s.c.results); s.go("ExitPlanMode", {"plan": "QA-PLAN"})
    s.c.wait(OPT, 25); time.sleep(3.5); scr = s.c.screen()
    pats = [r"Would you like to proceed", r"1\. +accept-auto", r"2\. +accept-manual", r"3\. +keep-planning"]
    shown = all(re.search(p, scr) for p in pats)
    s.c.key("2")
    raw = s.results_after(n0)
    return [("2", shown and not residue(scr) and "plan_approved" in raw,
             "等待 3.5 秒：標題與三個選項=%s、轉圈列=%s；選 2 後 tool_result「%s」" % (shown, residue(scr), one(raw, 120)))]


def perm():
    """#3：執行中的權限詢問等待 3 秒以上，問題可見、無轉圈列；#4b：回答後工具仍在執行時動畫恢復。"""
    s = S("perm"); mark = s.c.proj + "/mark-perm"
    s.go("bash", {"command": "sleep 6 && touch " + mark})
    asked = s.c.wait(ASK, 25); time.sleep(3.5); scr = s.c.screen()
    before = residue(scr)
    s.c.tm("send-keys", "-t", s.c.tag, "Enter")    # SA-355 M12：Enter = 游標所在的 Yes（舊：key("y")）
    resumed = until(lambda: bool(residue(s.c.screen())), 4)
    ran = until(lambda: os.path.exists(mark), 25)
    return [("3", asked and re.search(ASK, scr) is not None and not before, "權限詢問等待 3.5 秒：問題可見=%s、轉圈列=%s" % (asked, before)),
            ("4b", resumed and ran, "答 y 後動畫恢復=%s、工具執行完成=%s" % (resumed, ran))]


def run():
    """#4a：一般工具執行超過 1 秒，動畫照常顯示並更新秒數。"""
    s = S("run", "--permission-mode", "bypassPermissions"); mark = s.c.proj + "/mark-run"
    s.go("bash", {"command": "sleep 5 && touch " + mark})
    first = -1
    end = time.time() + 15
    while time.time() < end:
        if residue(s.c.screen()):
            first = secs(s.c.screen())
            break
        time.sleep(0.2)
    time.sleep(2.2)
    second = secs(s.c.screen())
    ran = until(lambda: os.path.exists(mark), 15)
    return [("4a", first >= 0 and second > first and ran, "bypass 執行 sleep 5：首次秒數=%s，約 2 秒後=%s，完成=%s" % (first, second, ran))]


def wt():
    """#3b：EnterWorktreeTool 的詢問（若觸發）：等待 3 秒以上，問題可見。"""
    s = S("wt"); mark = s.c.proj + "/mark-wt"
    s.go("EnterWorktreeTool", {"name": "qa-d163"})
    asked = s.c.wait(ASK, 20)
    if not asked:
        # 原始碼證據：rg -n "fn requires_permission" -A1 crates/oh-my-moda-agent/src/tool/enter_worktree_tool.rs（回 false）；
        # rg -n "ask_line" enter_worktree_tool.rs exit_worktree_tool.rs（無）。實測：直接建立 .claude/worktrees/worktree-qa-d163，無詢問。
        print("SKIP 3b 未黑箱：EnterWorktreeTool 的 requires_permission=false 且不呼叫 ask_line，本版無此詢問可測（實測直接建立 worktree，無詢問）", flush=True)
        return []
    time.sleep(3.5); scr = s.c.screen()
    s.c.tm("send-keys", "-t", s.c.tag, "-l", "2")    # SA-355 M12：數字 2 = No（舊：key("n")；選 No 會中斷回合）
    return [("3b", re.search(ASK, scr) is not None and not residue(scr), "EnterWorktreeTool 詢問等待 3.5 秒：問題可見=%s、轉圈列=%s" % (True, residue(scr)))]


def interrupt_menu():
    """#5a：選單等待中按 Esc，畫面不殘留轉圈列。"""
    s = S("esc"); s.go("ExitPlanMode", {"plan": "QA-PLAN"})
    s.c.wait(OPT, 25); time.sleep(3); s.c.tm("send-keys", "-t", s.c.tag, "Escape"); time.sleep(2.5)
    scr = s.c.screen()
    return [("5a", not residue(scr), "選單等待中按 Esc 後殘留轉圈列=%s" % residue(scr))]


def interrupt_feedback():
    """#5b：意見提示等待中按 Ctrl+C，畫面不殘留轉圈列。"""
    s = S("cc"); s.go("ExitPlanMode", {"plan": "QA-PLAN"})
    s.c.wait(OPT, 25); s.c.key("3"); s.c.wait(FEED, 15); time.sleep(3)
    s.c.tm("send-keys", "-t", s.c.tag, "C-c"); time.sleep(2.5)
    scr = s.c.screen()
    return [("5b", not residue(scr), "意見提示等待中按 Ctrl+C 後殘留轉圈列=%s" % residue(scr))]


def pipe():
    """#6：-p（非 TTY）輸出不含動畫控制碼與秒數；工具實際執行。"""
    mark = {}
    c = Case("pipe", answer=lambda r: script([("bash", {"command": "touch " + mark["p"]})])(r))
    mark["p"] = c.proj + "/mark-p"
    c.run("--permission-mode", "bypassPermissions", "-p", "go", t=60)
    body = c.out + c.err
    ran = os.path.exists(mark["p"])
    return [("6", "\x1b[2K" not in body and not re.search(SPIN, body) and ran,
             "-p 輸出含 \\x1b[2K=%s、含秒數列=%s、工具已執行=%s、rc=%s" % ("\x1b[2K" in body, bool(re.search(SPIN, body)), ran, c.rc))]


def guarded(f):
    try:
        return f()
    except Exception as e:  # 任一情境例外即記 FAIL，不吞掉
        return [(f.__name__, False, "情境例外：%r" % (e,))]


rows = [x for r in par([lambda f=f: guarded(f) for f in [fb, menu, perm, run, wt, interrupt_menu, interrupt_feedback, pipe]], 4) for x in r]
for x in sorted(rows, key=lambda x: x[0]):
    check(*x)
finish()
PY
