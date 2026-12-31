#!/usr/bin/env bash
# 驗收腳本 D-204（驗收來源：backlog D-204 列 Notes「驗收」段：提示不得要求執行不能用的指令；所提示的指令在互動模式實際可用）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 期望值改版（2027-01-01）：/compact 已依 REQ-310 FR-310-01 實作（SA-347），「提示與文件不得出現 /compact」失效；
#   改為實測提示列出的 /compact、/clear 與 /autocompact 在互動模式可用，且 /compact 停用時（REQ-310 FR-310-10 DISABLE_COMPACT=1）提示不再建議它。
# tmux 互動＋127.0.0.1 stub（qa_lib）；清理：qa_lib 結束／中斷時關閉本次私有 tmux server，stub 是行程內執行緒。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
python3 -I - "$SB" "$BIN" "$HERE" D-204 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

UNKNOWN = r"Unknown command"
UNAVAILABLE = "/compact isn't available in this environment."


def mk(tag, **env):
    return Case(tag, env=dict({"OMMD_TRUST_WORKSPACE": "1"}, **env))


def seeded(tag):
    """互動會話，先完成一來一往。"""
    c = mk(tag)
    c.tui()
    up = c.wait(PROMPT, 30)
    c.key("QA-FIRST-MESSAGE")
    return c, bool(up and c.wait("STUB-DONE", 30))


def hint(i, disabled):
    """/context 在用量過高時列出的建議（docs/usage.md「容量警示」）。先以 -p 寫入長訊息，再以 -c -p /context 讀取。"""
    env = {"DISABLE_AUTO_COMPACT": "1"}
    if disabled:
        env["DISABLE_COMPACT"] = "1"
    c = mk("t" + i, **env)
    p = subprocess.run(["timeout", "60", BIN, "-p"], cwd=c.proj, env=c.env, input=("word " * 110000).encode(), stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    c.run("-c", "-p", "/context")
    lines = [l.strip() for l in c.out.splitlines() if "/compact" in l or "/clear" in l]
    s = " ".join(lines)
    good = p.returncode == 0 and c.rc == 0 and "/clear" in s and ("/compact" not in c.out if disabled else "/compact" in s)
    check(i, good, "/context 建議（DISABLE_COMPACT=%s）：寫入 rc=%s、/context rc=%s；含指令的行=%s；輸出開頭=%s" % ("1" if disabled else "未設", p.returncode, c.rc, lines, one(c.out, 200)))


def disabled_cmd():
    c = mk("t2b", DISABLE_COMPACT="1")
    c.tui()
    up = c.wait(PROMPT, 30)
    c.key("/compact")
    ok = c.wait(re.escape(UNAVAILABLE), 15)
    check("2b", up and ok and not c.reqs, "DISABLE_COMPACT=1 時 /compact 不可用（故提示不得建議）：顯示不可用訊息=%s、模型請求 %d 次" % (ok, len(c.reqs)))


def autocompact():
    c, up = seeded("t3a")
    n = len(c.reqs)
    c.key("/autocompact")
    ok = c.wait("自動壓縮視窗", 15)   # 指令回應內容；不可比對 autocompact（輸入列本身就含該字）
    time.sleep(1)
    s = c.screen()
    check("3-autocompact", up and ok and not re.search(UNKNOWN, s) and len(c.reqs) == n,
          "互動 /autocompact：有回應=%s、Unknown command=%s、新增模型請求 %d 次；畫面末段=%s" % (ok, bool(re.search(UNKNOWN, s)), len(c.reqs) - n, one(s[-600:], 400)))


def clear():
    c, up = seeded("t3c")
    n = len(c.reqs)
    c.key("/clear")
    time.sleep(2)
    mid = len(c.reqs)
    c.key("QA-SECOND-MESSAGE")
    until_end = time.time() + 20
    while len(c.reqs) == mid and time.time() < until_end:
        time.sleep(0.2)
    s = c.screen()
    sent = json.dumps(c.reqs[-1]["req"].get("messages"), ensure_ascii=False) if len(c.reqs) > mid else ""
    check("3-clear", up and mid == n and "QA-SECOND-MESSAGE" in sent and "QA-FIRST-MESSAGE" not in sent and not re.search(UNKNOWN, s),
          "互動 /clear：/clear 本身模型請求 %d 次；下一句有送出=%s、仍帶舊訊息=%s、Unknown command=%s" % (mid - n, "QA-SECOND-MESSAGE" in sent, "QA-FIRST-MESSAGE" in sent, bool(re.search(UNKNOWN, s))))


def compact():
    c, up = seeded("t3p")
    n = len(c.reqs)
    c.key("/compact")
    ok = c.wait("Compacted", 30)
    s = c.screen()
    sent = json.dumps(c.reqs[n]["req"].get("messages"), ensure_ascii=False) if len(c.reqs) > n else ""
    check("3-compact", up and ok and "QA-FIRST-MESSAGE" in sent and not re.search(UNKNOWN, s),
          "互動 /compact（REQ-310 AC-310-01、AC-310-16）：畫面 Compacted=%s、摘要請求含先前對話=%s、Unknown command=%s" % (ok, "QA-FIRST-MESSAGE" in sent, bool(re.search(UNKNOWN, s))))


def control():
    c = mk("t3x")
    c.tui()
    up = c.wait(PROMPT, 30)
    c.key("/d204nosuch")
    ok = c.wait(UNKNOWN, 15)
    check("3-ctl", up and ok, "對照：不存在的指令 /d204nosuch → 顯示 Unknown command=%s（證明上列偵測有效）" % ok)


par([lambda: hint("1", False), lambda: hint("2", True), disabled_cmd, autocompact, clear, compact, control], 4)
finish()
PY