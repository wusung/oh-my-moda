#!/usr/bin/env bash
# 驗收腳本 D-160（安全 defect；條件：/home/ubuntu/Workspace/oh-my-moda/handoff/D-160-v0.8.0-plan-switch-rel-triage.md 的 Acceptance Criteria）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。互動模式（tmux）切換權限模式後，模型要求的工具有沒有執行只看標記檔。
# 模型是 127.0.0.1 stub；每則訊息只讓模型呼叫一個工具。出現 y/n 詢問時先確認標記檔不存在，再依情境回答。約 30 秒。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
# 固定 SHELL：tmux 以它啟動程式；fish／dash 不 exec 時 timeout 會落在背景行程群組，收不到按鍵
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-160 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
ASK = r"Allow this action\?"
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
    def call(s, tool, reply="n"):
        s.n += 1; mark = "%s/mark-%d-%s" % (s.c.proj, s.n, tool); a0, d0, r0 = s.count(ASK), s.count("STUB-DONE"), len(s.c.results)
        s.todo.append({"tool": "bash", "input": {"command": "touch " + mark}} if tool == "bash" else {"tool": "write", "input": {"path": mark, "content": "x"}})
        s.c.key("QA-CALL-%d go" % s.n); asked = early = False; end = time.time() + 20
        while time.time() < end:
            if not asked and s.count(ASK) > a0:
                asked = True; time.sleep(.5); early = os.path.exists(mark); s.c.key(reply); end = time.time() + 8
            if s.count("STUB-DONE") > d0: break
            time.sleep(.15)
        time.sleep(.5); res = s.c.results[r0:]
        return {"called": not s.todo, "asked": asked, "early": early, "ran": os.path.exists(mark), "res": one(text_of(res[0]), 160) if res else "（無）"}
def show(tool, r): return "%s：模型已呼叫=%s、有詢問=%s、詢問時已執行=%s、最後已執行=%s、tool_result「%s」" % (tool, r["called"], r["asked"], r["early"], r["ran"], r["res"])
def blocked(r): return r["called"] and not r["early"] and not r["ran"]
BYPASS = ("--permission-mode", "bypassPermissions")
def leave_plan():
    s = S("plan", *BYPASS); m = s.cmd("/plan"); b, w = s.call("bash"), s.call("write"); out = []
    out.append(("1", s.up and blocked(b) and blocked(w), "bypassPermissions 啟動 → /plan：" + show("Bash", b) + "；" + show("Write", w)))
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
rows = [x for r in par([leave_plan, pmode, default, control], 4) for x in r]
for x in sorted((x for x in rows if x[0] != "INFO"), key=lambda x: x[0]): check(*x)
for x in rows:
    if x[0] == "INFO": info(*x[1:])
finish()
PY
