#!/usr/bin/env bash
# 驗收腳本 SA-255（docs/requirements/sa/REQ-249-startup-welcome-screen.md，AC-249-01～05；AC-249-04 依 2026-12-22 修訂版）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。互動模式的啟動畫面，用 tmux 120x40 的實際畫面判定。約 15 秒。
# 2026-12-23 改寫：原腳本以 script 擷取後比對字串，分不出行列（#5 因此 SKIP），用的是 bypassPermissions 而不是 REQ 的 --permission-prompts auto，
#   且 #4 仍依舊條文要求「有編號建議清單」；現行條文是啟動時不得有建議清單（PM 2026-12-22）。
# AC-249-01 的 `--session-id test` 不是 UUID，ommd 會拒絕（INFO 1c）；沿用歷次驗收，以合法 UUID 執行。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-255 <<'PY'
import sys, unicodedata
sys.path.insert(0, sys.argv[3])
from qa_lib import *
U = "11111111-2222-4333-8444-555555555555"
STATUS = r"esc to interrupt\s+\d+ agents"
def width(s): return sum(2 if unicodedata.east_asian_width(ch) in "WF" else 1 for ch in s)
def lines(s): return [l.rstrip() for l in s.split("\n")]
def judge1(L):
    """前三行含 warning、Session、版本號，第四行為 Type /help。"""
    t = L[:3]; return any(re.search("warning", l, re.I) for l in t) and any(l.startswith("Session: " + U) for l in t) and any(re.search(r"\b\d+\.\d+\.\d+", l) for l in t) and L[3:4] == ["Type /help for available commands."]
def judge3(L):
    top = next((i for i, l in enumerate(L) if l.startswith("╭")), None)
    if top is None: return False, []
    bot = next((i for i in range(top, len(L)) if L[i].startswith("╰")), top); B = L[top:bot + 1]
    return bot > top + 1 and len({width(l) for l in B}) == 1 and B[0].endswith("╮") and B[-1].endswith("╯") and all(l[0] == "│" and l[-1] == "│" for l in B[1:-1]), B
def judge4(s): return not re.search(r"Suggestions|^\s*\d+\.\s+\S", s, re.M)
def judge5(L):
    """閒置：畫面有狀態列，且與輸入列不同行。"""
    p = [i for i, l in enumerate(L) if re.match(r"\s*[>❯]", l)]; q = [i for i, l in enumerate(L) if re.search(STATUS, l)]
    return bool(p) and bool(q) and not set(p) & set(q), p, q
def shot(tag, *flags, **k):
    c = Case(tag, **k)
    t = time.time(); c.tui(*flags); up = c.wait(PROMPT, 25); c.sec = time.time() - t; time.sleep(3); c.s0 = c.screen(); c.up = up; return c
def main():
    c = shot("a", "--session-id", U, "--permission-prompts", "auto"); L = lines(c.s0)
    check("1a", c.up and judge1(L), "啟動後前四行：" + " ｜ ".join(one(l, 90) for l in L[:4]))
    ok, B = judge3(L); title = B[1] if len(B) > 1 else ""
    check("2", "Welcome to" in title and "oh my jet" in title and "Claude Code" not in c.s0, "歡迎框標題：%s；整個畫面含 Claude Code=%s" % (title or "（沒有歡迎框）", "Claude Code" in c.s0))
    check("3a", ok, "歡迎框 %d 列，各列顯示寬度=%s" % (len(B), [width(l) for l in B]))
    c.tm("send-keys", "-t", c.tag, "Enter"); time.sleep(2); s1 = c.screen()
    bad = [l.strip() for l in lines(s1) if re.search(r"Suggestions|^\s*\d+\.\s+\S", l)]
    check("4", c.up and judge4(c.s0) and judge4(s1), "輸入列出現、尚未輸入時沒有建議清單=%s；按 Enter 後=%s；畫面上的建議項目：%s" % (judge4(c.s0), judge4(s1), bad or "無"))
    ok, p, q = judge5(L); ok1, p1, q1 = judge5(lines(s1))
    check("5", c.up and ok, "閒置 3 秒的畫面：輸入列在第 %s 列、狀態列在第 %s 列；按 Enter 後：輸入列 %s、狀態列 %s；閒置畫面最後三行：%s" % ([i + 1 for i in p], [i + 1 for i in q] or "（沒有）", [i + 1 for i in p1], [i + 1 for i in q1] or "（沒有）", " ｜ ".join(one(l, 60) for l in [l for l in L if l][-3:])))
    info("6", "NFR-249-01：從啟動到出現輸入列 %.1f 秒（上限 2 秒；含 tmux 啟動）" % c.sec)
def two():
    c = shot("b", "--session-id", U, "--permission-prompts", "auto", user={"permissions": {"mode": "no-such-mode"}}); L = lines(c.s0)
    check("1b", c.up and judge1(L) and len(re.findall("warning", L[0] + L[1] + L[2], re.I)) >= 2, "另有設定檔警告時（兩則以上），前四行：" + " ｜ ".join(one(l, 160) for l in L[:4]))
def wide():
    c = shot("w", model="中文模型甲乙丙"); ok, B = judge3(lines(c.s0)); row = next((l for l in B if "中文模型甲乙丙" in l), "")
    d = shot("x", model="長名" * 40); ok2, B2 = judge3(lines(d.s0))
    check("3b", c.up and d.up and ok and row and ok2, "框內含中文（寬字元）時各列顯示寬度=%s：%s；超長中文時=%s：%s" % ([width(l) for l in B], row, [width(l) for l in B2], B2[4] if len(B2) > 4 else ""))
def badid():
    c = Case("t").tui("--session-id", "test", "--permission-prompts", "auto"); c.wait("Pane is dead", 10); info("1c", "REQ 範例的 `--session-id test` → " + c.screen())
par([main, two, wide, badid], 4)
# 對照：同一組判定式對合格與不合格的假畫面
G = ["Session: %s (created)" % U, "warning: x", "0.8.0", "Type /help for available commands.", "╭──╮", "│ab│", "│中│", "╰──╯", "> ", "⏵⏵ esc to interrupt 0 agents"]
X = [G[0], "0.8.0", G[3], "warning: x", "╭──╮", "│ab │", "╰──╯", "Suggestions:", "  1. /help", "> esc to interrupt 0 agents"]
f = lambda L: [judge1(L), judge3(L)[0], judge4("\n".join(L)), judge5(L)[0]]
check("7", f(G) == [True] * 4 and f(X) == [False] * 4, "對照：判定式（1、3、4、5）對合格假畫面=%s、不合格假畫面=%s" % (f(G), f(X)))
finish()
PY
