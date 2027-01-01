#!/usr/bin/env bash
# 驗收腳本 D-327（條文：docs/requirements/backlog.md 的 D-327 列；沒有 REQ）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 1 分鐘。需要 tmux。
# D-327 只改測試（cargo test，本腳本不執行）。這裡黑箱驗證兩件事：
#   產品沒有遺失摘要（/compact 之後的下一個請求帶摘要），以及根因（畫面上的目錄名本身就可能含 A1／A2）。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-327 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

MARK = "CRITICAL: Respond with TEXT ONLY"      # 摘要請求的辨識字串（同被修的測試）


def answer(tag):
    n = [0]

    def f(r):
        if MARK in json.dumps(r["req"], ensure_ascii=False):
            return {"text": "<summary>SUMMARY-I</summary>"}
        n[0] += 1
        return {"text": "REPLY-%d" % n[0]}
    return f


def rnd(tag, compact=True):
    c = Case(tag, answer(tag), env={"OMMD_TRUST_WORKSPACE": "1"})
    put(c.proj + "/AGENTS.md", "RULE-OLD")
    c.tui()
    ok = c.wait(r"^❯", 30)
    startup = c.screen()
    c.key("first-turn-question")
    ok &= c.wait("REPLY-1", 30)
    put(c.proj + "/AGENTS.md", "RULE-NEW")
    if compact:
        c.key("/compact")
        ok &= c.wait("Compacted", 30)
    c.key("next-question")
    ok &= c.wait("REPLY-2", 30)
    time.sleep(0.3)
    last = json.dumps(c.reqs[-1]["req"], ensure_ascii=False) if c.reqs else ""
    screen = c.screen()
    c.tm("kill-session", "-t", tag)
    return {"ok": ok, "n": len(c.reqs), "summary": "SUMMARY-I" in last, "first": "first-turn-question" in last,
            "new": "RULE-NEW" in last and "RULE-OLD" not in last, "shown": "SUMMARY-I" in screen, "startup": startup}


N = 30
rs = par([(lambda i=i: rnd("A1A2-%02d" % i)) for i in range(N)], 6)
bad = [(i, {k: v for k, v in r.items() if k != "startup"}) for i, r in enumerate(rs) if not (r["ok"] and r["n"] >= 3 and r["summary"] and not r["first"] and r["new"] and not r["shown"])]
check("1", not bad, "/compact 之後的下一個請求帶 SUMMARY-I、不帶原第一句、指示檔為新版，摘要不顯示在畫面：%d 次，不成立 %d 次 %s；請求數=%s" % (N, len(bad), bad[:2], sorted({r["n"] for r in rs})))
k = rnd("A1A2-ctl", compact=False)
check("1-對照", k["ok"] and not k["summary"] and k["first"] and k["n"] == 2, "只拿掉 /compact：最後請求帶摘要=%s、帶原第一句=%s、請求數=%d" % (k["summary"], k["first"], k["n"]))
s = rs[0]["startup"]
check("2", "A1" in s and "A2" in s and "REPLY-1" not in s and "REPLY-2" not in s, "送出任何輸入之前的畫面（目錄名含 A1A2）：含 A1=%s、含 A2=%s、含 REPLY-=%s" % ("A1" in s, "A2" in s, "REPLY-" in s))
finish()
PY
