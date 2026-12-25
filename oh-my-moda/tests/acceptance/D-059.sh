#!/usr/bin/env bash
# 驗收腳本 D-059（defect，無 REQ；依據：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-059 列＋/home/ubuntu/Workspace/oh-my-moda/handoff/RC10-accept-qa.md 項目 1）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。假 HOME、127.0.0.1 stub、隨機假金鑰，約 10 秒。
# 2026-12-23 改走互動模式（tmux）：D-065 起 -p 不再提供 EnterPlanMode、ExitPlanMode。stub 依序要求 EnterPlanMode → ExitPlanMode(plan) → 文字。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2; umask 022
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-059 <<'PY'
import sys, stat
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾；沒有 D-114 的版本會忽略
ASK, OPT = r"❯ 1\. Yes\b", r"[k\d]\. +keep-planning"   # SA-355 M12：核准詢問改為 Yes／No 選單（游標在 Yes）
def drive(c, args, prompt):
    """互動模式送出 prompt；核准詢問（Yes／No 選單）按數字 1 選 Yes，ExitPlanMode 的核准選單選 2（核准，逐次詢問）。回傳是否走到 stub 的結尾文字。"""
    c.tui(*args)
    if not c.wait(PROMPT, 25): return False
    n = lambda rx: len(re.findall(rx, c.screen()))
    time.sleep(1); a = o = 0; c.key(prompt); end = time.time() + 40
    while time.time() < end:
        if n(ASK) > a: a = n(ASK); time.sleep(.5); c.tm("send-keys", "-t", c.tag, "1")   # SA-355 M12：數字 1 = Yes（不送 y）
        elif n(OPT) > o: o = n(OPT); time.sleep(.5); c.key("2")
        elif n("STUB-DONE"): time.sleep(1); return True
        time.sleep(.15)
    return False
MARK = "D059-PLAN-MARKER-" + os.urandom(4).hex()
calls = [("EnterPlanMode", {}), ("ExitPlanMode", {"plan": "# Plan\n\n1. step one %s\n2. step two\n" % MARK})]
c = Case("plan", answer=script(calls), user={})   # 使用者設定是空物件：確定沒有設 plansDirectory
done = drive(c, ("--permission-mode", "bypassPermissions"), "Make a plan for D-059 and submit it.")
offered = [t for t, _ in calls if c.reqs and t in c.reqs[0]["tools"]]
res = [text_of(r) for r in c.results]; bad = [r.get("is_error") for r in c.results if r.get("is_error")]
check(0, done and len(offered) == 2 and len(res) == 2 and not bad and "plan_approved" in res[1], "互動模式走完 EnterPlanMode→ExitPlanMode→文字=%s；提供的工具=%s；tool_result=%s" % (done, offered, [one(re.sub(r"\"plan_content\".*?\",", "", r), 220) for r in res]))
hits = lambda root: [os.path.join(d, f) for d, _, fs in os.walk(root) for f in fs if MARK in open(os.path.join(d, f), errors="replace").read()]
mode = lambda p: oct(stat.S_IMODE(os.stat(p).st_mode))[2:]
plans = c.home + "/.moda/plans"; pf = hits(plans)
check(1, len(pf) == 1 and mode(pf[0]) == "600" and mode(plans) == "700", "計畫檔（含標記）在 $HOME/.moda/plans：%s；檔案權限=%s（須 600）、目錄權限=%s（須 700）" % ([p.replace(c.home, "$HOME") for p in pf] or "無", [mode(p) for p in pf], mode(plans) if os.path.isdir(plans) else "無"))
check(2, not os.path.exists(c.proj + "/~") and not hits(c.proj), "cwd 下沒有 `~` 目錄、沒有計畫檔；cwd 內容=%s" % sorted(os.listdir(c.proj)))
finish()
PY
