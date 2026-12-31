#!/usr/bin/env bash
# 驗收腳本 SA-255（docs/requirements/sa/REQ-249-startup-welcome-screen.md，AC-249-01～05；AC-249-01 依 2026-12-23 修訂版 8ed608961、AC-249-04 依 2026-12-22 修訂版）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。互動模式的啟動畫面，用 tmux 120x40 的實際畫面判定。約 15 秒。
# 2026-12-23 改寫：原腳本以 script 擷取後比對字串，分不出行列（#5 因此 SKIP），用的是 bypassPermissions 而不是 REQ 的 --permission-prompts auto，
#   且 #4 仍依舊條文要求「有編號建議清單」；現行條文是啟動時不得有建議清單（PM 2026-12-22）。
# AC-249-01 三種情況：1a 沒有警告、1b 一則、1d 三則（1c 是 INFO：不合法的 --session-id）。終端寬 1500 欄，警告不會換行；逐行比對歡迎框之前的內容，
#   只認已知警告（一行一則、各一次）與三個固定行，空行或其他行一律 FAIL。產品把多則警告以「 ; 」併成一行時 1d FAIL，屬 SA-255 重做範圍（PM 2026-12-23），不放寬。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-255 <<'PY'
import sys, unicodedata
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
U = "11111111-2222-4333-8444-555555555555"
STATUS = r"^\s*(⏵⏵|⏸) "   # 模式列（REQ-315 FR-315-10）；AC-249-05 2026-12-31 修訂（732684d96）：閒置且沒有 agent 時不含 esc to interrupt 與 agents
def width(s): return sum(2 if unicodedata.east_asian_width(ch) in "WF" else 1 for ch in s)
def lines(s): return [l.rstrip() for l in s.split("\n")]
W1 = r"ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions`"
W2 = r"(ommd: )?warning: settings 區段無法解析（fail-closed: 是）：\S+/\.ommd/settings\.json：permissions：invalid permission mode .*: expected one of '.*'|(ommd: )?warning: settings 區段無法解析（fail-closed: 否）：\S+/\.ommd/settings\.json：permissions\.defaultMode：Invalid value\. Expected one of: .*"   # 後者為 v0.12.0 起（SA-307）
W3 = r"ommd: warning: auto permission prompts are in effect \(--permission-prompts auto\): .* are NOT protected\."
WARN = {"旗標棄用": W1, "無效區段": W2, "auto 生效": W3}
BAD = {"permissions": {"mode": "no-such-mode"}}
VER = (re.search(r"\d+\.\d+\.\d+\S*", VERSION) or [VERSION])[0]
def judge1(L, want, ver=VER):
    """歡迎框之前逐行分類：want 的警告各占一行、各一次；其餘依序恰為 Session、版本號、Type /help。回傳（是否合格, 各行分類）。"""
    top = next((i for i, l in enumerate(L) if l.startswith("╭") and l.endswith("╮")), None)
    if top is None: return False, ["沒有歡迎框"]
    fixed = {"Session": r"Session: %s( \(\w+\))?" % U, "版本號": re.escape(ver), "Type /help": r"Type /help for available commands\."}
    def kind(l):
        n = len(re.findall("warning:", l, re.I))
        if n > 1: return "一行 %d 則警告" % n
        return next((k for k, rx in {**fixed, **WARN}.items() if re.fullmatch(rx, l)), "空行" if not l else "未知行：" + one(l, 80))
    K = [kind(l) for l in L[:top]]
    return [k for k in K if k not in WARN] == list(fixed) and sorted(k for k in K if k in WARN) == sorted(want), K
class Wide(Case):
    """終端寬 1500 欄，其餘同 Case。"""
    def tm(self, *a): return super().tm(*("1500" if i and a[i - 1] == "-x" else x for i, x in enumerate(a)))
def judge3(L):
    top = next((i for i, l in enumerate(L) if l.startswith("╭")), None)
    if top is None: return False, []
    bot = next((i for i in range(top, len(L)) if L[i].startswith("╰")), top); B = L[top:bot + 1]
    return bot > top + 1 and len({width(l) for l in B}) == 1 and B[0].endswith("╮") and B[-1].endswith("╯") and all(l[0] == "│" and l[-1] == "│" for l in B[1:-1]), B
def judge4(s): return not re.search(r"Suggestions|^\s*\d+\.\s+\S", s, re.M)
def judge5(L):
    """閒置：畫面有模式列、與輸入列不同行，且模式列不含 esc to interrupt、agents。"""
    p = [i for i, l in enumerate(L) if re.match(r"\s*[>❯]", l)]; q = [i for i, l in enumerate(L) if re.search(STATUS, l)]
    return bool(p) and bool(q) and not set(p) & set(q) and not any(re.search(r"esc to interrupt|agents", L[i]) for i in q), p, q
def running():
    """對照：回合進行中（stub 延後 8 秒回覆）的模式列含 esc to interrupt；回合結束後消失。"""
    def slow(r):
        time.sleep(8); return {"text": "STUB-DONE"}
    c = Case("r", answer=slow); c.tui(); c.wait(PROMPT, 25); time.sleep(1); c.key("QA-SAY go"); time.sleep(3)
    m = [l.strip() for l in lines(c.screen()) if re.search(STATUS, l)]
    done = c.wait("STUB-DONE", 30); time.sleep(3)
    a = [l.strip() for l in lines(c.screen()) if re.search(STATUS, l)]
    check("5-對照", bool(m) and "esc to interrupt" in m[-1] and done and bool(a) and "esc to interrupt" not in a[-1], "回合進行中模式列=%s；回合結束後=%s" % (m[-1:] or "（沒有）", a[-1:] or "（沒有）"))
def shot(tag, *flags, cls=Case, **k):
    c = cls(tag, **k)
    t = time.time(); c.tui(*flags); up = c.wait(PROMPT, 25); c.sec = time.time() - t; time.sleep(3); c.s0 = c.screen(); c.up = up; return c
def main():
    c = shot("a", "--session-id", U, "--permission-prompts", "auto"); L = lines(c.s0)
    ok, B = judge3(L); shown = ok and "Type /help for available commands." in L   # D-114：正常啟動畫面；信任對話框也有 ❯，不能只看 c.up
    title = B[1] if len(B) > 1 else ""
    check("2", "Welcome to" in title and "oh my jet" in title and "Claude Code" not in c.s0, "歡迎框標題：%s；整個畫面含 Claude Code=%s" % (title or "（沒有歡迎框）", "Claude Code" in c.s0))
    check("3a", ok, "歡迎框 %d 列，各列顯示寬度=%s" % (len(B), [width(l) for l in B]))
    c.tm("send-keys", "-t", c.tag, "Enter"); time.sleep(2); s1 = c.screen()
    bad = [l.strip() for l in lines(s1) if re.search(r"Suggestions|^\s*\d+\.\s+\S", l)]
    check("4", c.up and shown and judge4(c.s0) and judge4(s1), "已進入正常畫面（歡迎框與 Type /help）=%s；輸入列出現、尚未輸入時沒有建議清單=%s；按 Enter 後=%s；畫面上的建議項目：%s" % (shown, judge4(c.s0), judge4(s1), bad or "無"))
    ok, p, q = judge5(L); ok1, p1, q1 = judge5(lines(s1))
    check("5", c.up and ok, "閒置 3 秒的畫面：輸入列在第 %s 列、狀態列在第 %s 列；按 Enter 後：輸入列 %s、狀態列 %s；閒置畫面最後三行：%s" % ([i + 1 for i in p], [i + 1 for i in q] or "（沒有）", [i + 1 for i in p1], [i + 1 for i in q1] or "（沒有）", " ｜ ".join(one(l, 60) for l in [l for l in L if l][-3:])))
    info("5", "閒置模式列=%s；按 Enter 後=%s" % ([L[i].strip() for i in q], [lines(s1)[i].strip() for i in q1]))
    info("6", "NFR-249-01：從啟動到出現輸入列 %.1f 秒（上限 2 秒；含 tmux 啟動）" % c.sec)
def order(n, what, want, *flags, **k):
    c = shot("o" + n, "--session-id", U, *flags, cls=Wide, **k); L = lines(c.s0); ok, K = judge1(L, want)
    check(n, c.up and ok, "%s：歡迎框之前依序為 %s；應有警告 %s；原文：%s" % (what, K, want or "無", " ｜ ".join(one(l, 700) for l in L[:len(K)])))
def o1(): order("1a", "沒有警告", [])
def o2(): order("1b", "一則警告（設定檔無效區段）", ["無效區段"], user=BAD)
def o3(): order("1d", "三則警告（再加 --permission-prompts auto）", list(WARN), "--permission-prompts", "auto", user=BAD)
def wide():
    c = shot("w", model="中文模型甲乙丙"); ok, B = judge3(lines(c.s0)); row = next((l for l in B if "中文模型甲乙丙" in l), "")
    d = shot("x", model="長名" * 40); ok2, B2 = judge3(lines(d.s0))
    check("3b", c.up and d.up and ok and row and ok2, "框內含中文（寬字元）時各列顯示寬度=%s：%s；超長中文時=%s：%s" % ([width(l) for l in B], row, [width(l) for l in B2], B2[4] if len(B2) > 4 else ""))
def badid():
    c = Case("t").tui("--session-id", "test", "--permission-prompts", "auto"); c.wait("Pane is dead", 10); info("1c", "REQ 範例的 `--session-id test` → " + c.screen())
par([main, o1, o2, o3, wide, badid, running], 4)
# 對照：同一組判定式對合格與不合格的假畫面
w1 = "ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions`"
w2 = "warning: settings 區段無法解析（fail-closed: 是）：/h/.ommd/settings.json：permissions：invalid permission mode \"…\": expected one of 'default', 'auto'"
w3 = "ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Paths are NOT protected."
S, V, T = "Session: %s (created)" % U, "0.8.0", "Type /help for available commands."
BOX = ["╭──╮", "│ab│", "│中│", "╰──╯", "> ", "⏵⏵ accept edits on (shift+tab to cycle)"]
NEW = BOX[:-1] + ["  ⏸ manual mode on (shift+tab to cycle)"]
OLD = BOX[:-1] + ["⏵⏵ esc to interrupt 0 agents"]   # 舊格式：閒置仍顯示，依現行 AC 應不合格
X =["╭──╮", "│ab │", "╰──╯", "Suggestions:", "  1. /help", "> esc to interrupt 0 agents"]
f = lambda L: [judge3(L)[0], judge4("\n".join(L)), judge5(L)[0]]
j = lambda top, want=list(WARN): judge1(top + BOX, want, V)[0]
good = {"無警告": j([S, V, T], []), "一則": j([S, w2, V, T], ["無效區段"]), "三則": j([w1, S, w2, w3, V, T]), "三則換位置": j([S, V, w3, w1, T, w2])}
bad = {"交換順序": j([w1, V, w2, w3, S, T]), "漏印警告": j([w1, S, w2, V, T]), "多一行未知文字": j([w1, S, w2, w3, "note: hello", V, T]), "多一則未知警告": j([w1, S, w2, w3, "warning: other", V, T]),
       "多空行": j([S, V, T, ""], []), "合併成一行": j([w1, S, w2 + " ; " + w3, V, T]), "警告重複": j([w1, S, w2, w2, w3, V, T]), "警告截斷": j([w1, S, w2, w3[:90], V, T]),
       "缺版本號": j([S, T], []), "不該有的警告": j([S, w2, V, T], []), "警告在歡迎框之後": judge1([w1, S, w2, V, T] + BOX + [w3], list(WARN), V)[0], "沒有歡迎框": judge1([S, V, T], [], V)[0]}
check("7", all(good.values()) and not any(bad.values()) and f(BOX) == f(NEW) == [True] * 3 and f(X) == [False] * 3 and f(OLD) == [True, True, False], "對照：判定式 1 對合格輸出=%s、改壞輸出=%s；判定式 3、4、5 對合格=%s、不合格=%s" % (good, bad, f(BOX), f(X)))
finish()
PY
