#!/usr/bin/env bash
# 驗收腳本 SA-018（REQ-018-verbose.md，AC-018-01～05）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 2026-12-23 改寫：模型改為 127.0.0.1 stub；舊版只看輸出前 5 行，被 verbose 的診斷行佔滿而看不到回應。約 10 秒。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-018 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
ENV = {"OMMD_TRUST_WORKSPACE": "1"}
DIAG = r"(TRACE|DEBUG)\S*\s"


def lines(c):
    return [l for l in (c.out + "\n" + c.err).splitlines() if l.strip()]


n, v = Case("n", env=ENV), Case("v", env=ENV)
par([lambda: n.run("-p", "test"), lambda: v.run("--verbose", "-p", "test")])
check("1", v.rc == 0 and re.search(DIAG, v.out + v.err) and not re.search(DIAG, n.out + n.err) and "STUB-DONE" in v.out,
      "--verbose -p：rc=%s，有診斷行=%s（一般模式=%s），仍印出模型回應=%s" % (v.rc, bool(re.search(DIAG, v.out + v.err)), bool(re.search(DIAG, n.out + n.err)), "STUB-DONE" in v.out))
check("5", n.rc == 0 and "STUB-DONE" in n.out and len(lines(n)) < len(lines(v)), "一般模式輸出 %d 行，少於 verbose 的 %d 行" % (len(lines(n)), len(lines(v))))


def tui(tag, *a):
    c = Case(tag, env=ENV).tui(*a)
    c.up = c.wait(PROMPT)
    c.key("hello")
    c.done = c.wait("STUB-DONE")
    c.scr = c.screen()
    return c


ti, tv = par([lambda: tui("Qn"), lambda: tui("Qv", "--verbose")])
check("2", ti.done and tv.done and re.search(DIAG, tv.scr) and not re.search(DIAG, ti.scr),
      "互動對話：verbose 畫面有診斷行=%s、一般模式=%s；兩者都有模型回應=%s/%s" % (bool(re.search(DIAG, tv.scr)), bool(re.search(DIAG, ti.scr)), tv.done, ti.done))

h = Case("h", env=ENV).run("--help")
cfg = Case("c", env=ENV).run("config")
seen = [k for k, x in (("--help", h), ("config", cfg)) if re.search("verbose", x.out + x.err, re.I)]
# REQ 沒有指明是哪個指令；PM 2026-12-09 以「--help 有 --verbose」判 PASS，沿用同一標準
check("3", seen, "可查到 verbose 的指令：%s" % (seen or "無"))


c = Case("t", env=ENV)
put(c.proj + "/f.txt", "VERBOSE-READ before\n")
ANSWER["t"] = script([("read", {"path": c.proj + "/f.txt"}), ("edit", {"path": c.proj + "/f.txt", "old_string": "before", "new_string": "after"}), ("bash", {"command": "echo BASH-$((40+2))"})])
c.run("--verbose", "--permission-mode", "bypassPermissions", "-p", "go")
res = [text_of(b) for b in c.results]
check("4", c.rc == 0 and len(res) == 3 and "VERBOSE-READ before" in res[0] and open(c.proj + "/f.txt").read() == "VERBOSE-READ after\n" and "BASH-42" in res[2] and "STUB-DONE" in c.out,
      "--verbose 下讀檔、編輯、執行指令都正常：rc=%s、結果=%s、檔案=%r" % (c.rc, res, open(c.proj + "/f.txt").read()))
finish()
PY
