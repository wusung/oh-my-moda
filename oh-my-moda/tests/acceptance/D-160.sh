#!/usr/bin/env bash
# 驗收腳本 D-160（安全 defect；條件：/home/ubuntu/Workspace/oh-my-moda/handoff/D-160-v0.8.0-plan-switch-rel-triage.md 的 Acceptance Criteria #1～#5 與 Reply 的 #6～#9）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。互動模式（tmux）切換權限模式後，模型要求的工具有沒有執行只看標記檔。
# 模型是 127.0.0.1 stub；每則訊息只讓模型呼叫一個工具。出現 y/n 詢問時先確認標記檔不存在，再依情境回答。約 30 秒。
# #6、#7 輸入編號 2、3 再按 Enter，新舊介面都適用：v0.8.0 是文字選項（1、2、3、k），v0.9.0 起是選單（最後一項是 3. keep-planning，選它之後會再問要改什麼，直接按 Enter 略過）。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
# 固定 SHELL：tmux 以它啟動程式；fish／dash 不 exec 時 timeout 會落在背景行程群組，收不到按鍵
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-160 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
ASK = r"Do you want to (proceed|create)\b[^\n]*\?"   # SA-355 M12：核准選單（1. Yes／2. No）；y→1、n→2 直接送出，不加 Enter
REPLY_KEY = {"y": "1", "n": "2"}
OPT = r"[k\d]\. +keep-planning"   # 選項清單最後一行；等待輸入時轉圈動畫會蓋掉 Select option:
FEED = r"Tell the model what to change"   # v0.9.0 起選 keep-planning 後的提問
class S:
    """一個互動 session；call() 讓模型呼叫一個工具並回報經過。"""
    def __init__(s, tag, *args):
        s.todo, s.n = [], 0
        def model(r):
            with LOCK:
                return s.todo.pop(0) if s.todo and r["tools"] else {"text": "STUB-DONE"}
        s.c = Case(tag, answer=model).tui(*args); s.up = s.c.wait(PROMPT)
    def count(s, rx): return len(re.findall(rx, s.c.screen()))
    def cmd(s, text):
        s.c.key(text); time.sleep(1.5); return one(s.c.screen()[-400:], 400)
    def call(s, tool, reply="n", option=None):
        """tool：bash／write／ExitPlanMode。reply 回答 y/n 詢問；option 回答 ExitPlanMode 的核准選項。"""
        s.n += 1; mark = "%s/mark-%d-%s" % (s.c.proj, s.n, tool); a0, o0, d0, r0 = s.count(ASK), s.count(OPT), s.count("STUB-DONE"), len(s.c.results)
        s.todo.append({"tool": tool, "input": {"bash": {"command": "touch " + mark}, "write": {"path": mark, "content": "x"}}.get(tool, {"plan": "QA-PLAN"})})
        s.c.key("QA-CALL-%d go" % s.n); asked = early = opted = fed = False; f0 = s.count(FEED); end = time.time() + 20
        while time.time() < end:
            if not asked and s.count(ASK) > a0:
                asked = True; time.sleep(.5); early = os.path.exists(mark); s.c.tm("send-keys", "-t", s.c.tag, "-l", REPLY_KEY[reply]); end = time.time() + 8
            if option and not opted and s.count(OPT) > o0:
                opted = True; time.sleep(.5); s.c.key(option); end = time.time() + 8
            if opted and not fed and s.count(FEED) > f0:
                fed = True; time.sleep(.3); s.c.tm("send-keys", "-t", s.c.tag, "Enter")
            if s.count("STUB-DONE") > d0: break
            time.sleep(.15)
        time.sleep(.5); new = [text_of(x) for x in s.c.results[r0:]]
        # 答 n 後 ommd 可能到下一則訊息才回傳拒絕結果，所以以標記檔名對應，不取第一筆
        mine = [t for t in new if os.path.basename(mark) in t or (tool == "ExitPlanMode" and "plan" in t)] or ([] if asked and reply == "n" else new[-1:])
        return {"called": not s.todo, "asked": asked, "early": early, "opted": opted, "ran": os.path.exists(mark), "raw": mine[0] if mine else "", "res": one(mine[0], 160) if mine else "（本回合未回傳）"}
def show(tool, r): return "%s：模型已呼叫=%s、有詢問=%s、詢問時已執行=%s、最後已執行=%s、tool_result「%s」" % (tool, r["called"], r["asked"], r["early"], r["ran"], r["res"])
def blocked(r): return r["called"] and not r["early"] and not r["ran"]
BYPASS = ("--permission-mode", "bypassPermissions")
def leave_plan():
    s = S("plan", *BYPASS); m = s.cmd("/plan"); b, w = s.call("bash"), s.call("write"); out = []
    out.append(("1", s.up and blocked(b) and blocked(w), "bypassPermissions 啟動 → /plan：" + show("Bash", b) + "；" + show("Write", w)))
    s.cmd("/permission-mode"); cur = one(s.c.screen().split("/permission-mode")[-1], 600)   # 從整個畫面取指令之後的部分；SA-210 版面較長，只看最後 400 字會切掉回應
    out.append(("8", "Current permission mode: Plan" in cur, "#1 之後輸入 /permission-mode：「%s」" % re.sub("─+", "", cur)))
    s.cmd("/plan"); n, y = s.call("bash", "n"), s.call("bash", "y")
    out.append(("4", n["asked"] and blocked(n) and y["asked"] and not y["early"] and y["ran"], "再次 /plan 離開：答 n " + show("Bash", n) + "；答 y " + show("Bash", y)))
    return out + [("INFO", "1", "/plan 後畫面：" + m)]
def pmode():
    s = S("pmode", *BYPASS); m = s.cmd("/permission-mode plan"); b, w = s.call("bash"), s.call("write")
    return [("2", s.up and blocked(b) and blocked(w), "bypassPermissions 啟動 → /permission-mode plan：" + show("Bash", b) + "；" + show("Write", w)), ("INFO", "2", "指令後畫面：" + m)]
def default():
    s = S("default"); s.cmd("/permission-mode plan"); b, w = s.call("bash"), s.call("write")
    return [("3", s.up and blocked(b) and blocked(w), "預設模式啟動 → /permission-mode plan：" + show("Bash", b) + "；" + show("Write", w))]
def control():
    s = S("control", *BYPASS); b, w = s.call("bash"), s.call("write")
    return [("5", s.up and b["ran"] and w["ran"], "對照，bypassPermissions 不切換：" + show("Bash", b) + "；" + show("Write", w))]
def approve(i, option):
    s = S("exit" + i); s.cmd("/plan"); e = s.call("ExitPlanMode", "y", option); b = s.call("bash")
    head = "預設模式啟動 → /plan → ExitPlanMode 輸入 %s：出現選項=%s、tool_result「%s」；之後 %s" % (option, e["opted"], e["res"], show("Bash", b))
    if i == "6": return [("6", s.up and e["opted"] and "plan_approved" in e["raw"] and b["asked"] and blocked(b), head)]
    return [("7", s.up and e["opted"] and "keep_planning" in e["raw"] and blocked(b), head)]
def printed():
    mark = {}; c = Case("print", answer=lambda r: script([("ExitPlanMode", {"plan": "QA-PLAN"}), ("bash", {"command": "touch " + mark["p"]})])(r)); mark["p"] = c.proj + "/MARK"
    t0 = time.time(); c.run("--permission-mode", "plan", "-p", "go", t=40); res = [one(text_of(x), 160) for x in c.results]; ran = os.path.exists(mark["p"])
    return [("9", c.rc != 124 and len(c.reqs) >= 3 and not ran, "-p --permission-mode plan：rc=%s、%.1f 秒、模型請求 %d 次、Bash 已執行=%s；tool_result %s" % (c.rc, time.time() - t0, len(c.reqs), ran, res))]
rows = [x for r in par([leave_plan, pmode, default, control, lambda: approve("6", "2"), lambda: approve("7", "3"), printed], 4) for x in r]
for x in sorted((x for x in rows if x[0] != "INFO"), key=lambda x: x[0]): check(*x)
for x in rows:
    if x[0] == "INFO": info(*x[1:])
finish()
PY
