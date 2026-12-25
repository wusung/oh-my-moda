#!/usr/bin/env bash
# 驗收腳本 D-124（defect，REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-091-goal.md FR-091-06 為 goal 清除條文；條件來源：backlog D-124 Notes）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。
# 條件（stub，tmux 120x40 真 TTY）：/clear 後第一個請求不含舊內容；舊會話 ID 可用 --resume 續接且內容完整；
#   兩段對話存在不同會話檔；/reset、/new 同效；/usage 花費歸零。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-124 <<'PY'
import json, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾
def reply(r):
    return {"text": "REPLY-ONE"} if "first-msg" in r["last"] else ({"text": "REPLY-TWO"} if "second-msg" in r["last"] else ({"text": "REPLY-THREE"} if "third-msg" in r["last"] else {"text": "REPLY-RESUME"}))
def sent(tag, i):
    """第 i 個主請求（0 起算）的完整 messages 文字。"""
    return json.dumps(REQS[tag][i]["req"]["messages"], ensure_ascii=False) if len(REQS[tag]) > i else ""
def sessions(d):
    return sorted(f for f in os.listdir(d) if f.endswith(".messages.jsonl"))
def sess_with(d, needle):
    return [f.split(".")[0] for f in sessions(d) if needle in open(os.path.join(d, f), encoding="utf-8").read()]
def usage_nums(scr):
    """取畫面中最後一次 /usage 面板的數字（scrollback 仍保留先前的面板）。"""
    return re.findall(r"總輸入 tokens：(\d+)", scr)[-1:], re.findall(r"總輸出 tokens：(\d+)", scr)[-1:]
def run_usage(c):
    c.key("/usage"); time.sleep(2); scr = c.screen(); c.tm("send-keys", "-t", c.tag, "Escape"); time.sleep(1)
    return scr

# --- A：/clear ---
dA = ROOT + "/A/sessions"; os.makedirs(dA, exist_ok=True)
A = Case("A", answer=reply, env={"OMMD_SESSIONS_DIR": dA}).tui()
A.wait(PROMPT, 20); A.key("first-msg"); ok1 = A.wait("REPLY-ONE", 25)
u_before = usage_nums(run_usage(A))
A.key("/clear"); time.sleep(2)
u_after = usage_nums(run_usage(A))
A.key("second-msg"); ok2 = A.wait("REPLY-TWO", 25); time.sleep(1)
i_second = len(REQS["A"]) - 1
s_second = sent("A", i_second)
clean = ok1 and ok2 and "first-msg" not in s_second and "REPLY-ONE" not in s_second and "second-msg" in s_second
check("1", clean, "/clear 後第一個請求（second-msg）內容＝%s；不含 first-msg＝%s；不含 REPLY-ONE＝%s（first-msg 回覆 %s、second-msg 回覆 %s）"
      % ("含 second-msg" if "second-msg" in s_second else "不含 second-msg", "first-msg" not in s_second, "REPLY-ONE" not in s_second, ok1, ok2))
oldsid = sess_with(dA, "first-msg")
newsid = sess_with(dA, "second-msg")
check("4", len(sessions(dA)) >= 2 and len(oldsid) == 1 and len(newsid) == 1 and oldsid[0] != newsid[0],
      "兩段對話會話檔：共 %d 個（%s）；first-msg 所在會話=%s；second-msg 所在會話=%s；兩者不同＝%s" % (len(sessions(dA)), ", ".join(sessions(dA)), oldsid, newsid, bool(oldsid and newsid and oldsid[0] != newsid[0])))
# 2：舊會話 ID 續接
R = A.run("--resume", oldsid[0] if oldsid else "00000000-0000-0000-0000-000000000000", "-p", "resume-check", t=60)
sr = sent("A", len(REQS["A"]) - 1)
check("2", bool(oldsid) and R.rc == 0 and "first-msg" in sr and "REPLY-ONE" in sr and "resume-check" in sr,
      "--resume 舊會話 %s：rc=%s；請求含 first-msg＝%s；含 first-msg 的回覆 REPLY-ONE＝%s；含本次輸入＝%s；不含 second-msg＝%s" % (oldsid[:8] if oldsid else "無", R.rc, "first-msg" in sr, "REPLY-ONE" in sr, "resume-check" in sr, "second-msg" not in sr))
# 3：/usage 歸零
check("3", bool(u_before[0]) and u_after[0] == ["0"] and u_after[1] == ["0"] and any(int(x) > 0 for x in u_before[0] + u_before[1]),
      "/usage：/clear 前 總輸入=%s 總輸出=%s；/clear 後 總輸入=%s 總輸出=%s" % (u_before[0], u_before[1], u_after[0], u_after[1]))
A.tm("kill-session", "-t", "A")

# --- B：/reset、/new 同效 ---
dB = ROOT + "/B/sessions"; os.makedirs(dB, exist_ok=True)
B = Case("B", answer=reply, env={"OMMD_SESSIONS_DIR": dB}).tui()
B.wait(PROMPT, 20); B.key("first-msg"); B.wait("REPLY-ONE", 25)
n0 = len(sessions(dB))
B.key("/reset"); time.sleep(2); B.key("second-msg"); B.wait("REPLY-TWO", 25); time.sleep(1)
s_b1 = sent("B", len(REQS["B"]) - 1)
n1 = len(sessions(dB))
B.key("/new"); time.sleep(2); B.key("third-msg"); B.wait("REPLY-THREE", 25); time.sleep(1)
s_b2 = sent("B", len(REQS["B"]) - 1)
n2 = len(sessions(dB))
b_ok = "first-msg" not in s_b1 and "second-msg" in s_b1 and n1 == n0 + 1 and "first-msg" not in s_b2 and "second-msg" not in s_b2 and "third-msg" in s_b2 and n2 == n1 + 1
check("5", b_ok, "/reset：新會話檔 %d→%d，下一請求不含 first-msg＝%s；/new：新會話檔 %d→%d，下一請求不含 first-msg／second-msg＝%s"
      % (n0, n1, "first-msg" not in s_b1, n1, n2, "first-msg" not in s_b2 and "second-msg" not in s_b2))
B.tm("kill-session", "-t", "B")
finish()
PY
