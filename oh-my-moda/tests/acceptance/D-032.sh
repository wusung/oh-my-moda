#!/usr/bin/env bash
# 驗收腳本 D-032（defect，無 REQ；驗收條件：/home/ubuntu/Workspace/oh-my-moda/handoff/D-032-swe-20261888.md「驗收條件」AC-1～AC-4；3c 依 D-034 修訂）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 8 秒。
# D-032：worktree 隔離 cwd fallback 把一般 git repo 當 worktree，repo 外檔案連 Read 都被拒；auto 說明文字與行為矛盾。
# 2026-12-23 改寫（REGRESS-f6c832a19、REGRESS-82b21a054 triage）：
#   1. 改用 127.0.0.1 假模型，直接呼叫指定工具並讀 tool_result；原本連真實模型，45 秒逾時或模型改試別的工具都會誤報。
#   2. 3b 用會印這則警告的旗標 --permission-prompts auto（--permission-mode bypassPermissions 不印）。
#   3. 3a 依修訂後的 AC-3：--help 可以不寫隔離說明，但不得寫錯。
#   4. 3c：D-034 起只擋寫入同 repo 的其他 linked worktree，寫入 repo 外須成功。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-032 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
DENY = "worktree isolation blocks access"; P = ROOT + "/fx"; REPO, A, B, OUTD = P + "/repo", P + "/wtA", P + "/wtB", P + "/outside"
def git(*a): subprocess.run(["git", "-c", "user.name=qa", "-c", "user.email=qa@localhost", *a], cwd=REPO, check=True, env=dict(os.environ, HOME=ROOT), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
put(REPO + "/main.txt", "MAIN-TREE-MARK-5527\n"); git("init", "-q"); git("add", "main.txt"); git("commit", "-q", "-m", "init")
for w in "AB": git("worktree", "add", "-q", "../wt" + w, "-b", "d032" + w)
put(OUTD + "/o.txt", "OUTSIDE-MARK-8813\n"); put(B + "/b.txt", "WTB-MARK-3391\n")
def call(tag, cwd, *calls, flags=("--permission-mode", "bypassPermissions")):
    c = Case(tag, answer=script(calls)); c.proj = cwd; c.run(*flags, "-p", "go"); c.res = "\n".join(text_of(x) for x in c.results)
    why = "被 worktree isolation 擋下" if DENY in c.res else "逾時" if c.rc == 124 else "工具結果 %d/%d 筆" % (len(c.results), len(calls))
    c.s = "%s（rc=%s，tool_result「%s」）" % (why, c.rc, one(c.res.replace(ROOT, "<R>"), 260)); c.full = len(c.results) == len(calls); return c
W = lambda p, t: ("write", {"path": p, "content": t}); RD = lambda p: ("read", {"path": p})
has = lambda f, m: os.path.exists(f) and m in open(f).read()
def helped(): return Case("help").run("--help")
r1, r1b, r1c, r2a, r2b, r2c, r3b, r3c, h = par([lambda: call("1", REPO, RD(OUTD + "/o.txt")), lambda: call("1b", REPO, W(OUTD + "/w.txt", "PLAIN-W-OK")),
    lambda: call("1c", A, RD(REPO + "/main.txt"), RD(B + "/b.txt")), lambda: call("2a", A, W(B + "/cross.txt", "CROSS")), lambda: call("2b", A, ("bash", {"command": "echo CROSS > %s/bash.txt" % B})),
    lambda: call("2c", A, W(A + "/self.txt", "SELF-OK")), lambda: call("3b", REPO, flags=("--permission-prompts", "auto")), lambda: call("3c", A, W(OUTD + "/x.txt", "WTA-OUT")), helped], 4)
check("1", "OUTSIDE-MARK-8813" in r1.res and DENY not in r1.res, "一般 repo cwd 以 Read 讀 repo 外檔案須成功：" + r1.s)
check("1b", has(OUTD + "/w.txt", "PLAIN-W-OK") and DENY not in r1b.res, "一般 repo cwd 以 Write 寫 repo 外檔案須成功：" + r1b.s)
check("1c", r1c.full and "MAIN-TREE-MARK-5527" in r1c.res and "WTB-MARK-3391" in r1c.res and DENY not in r1c.res, "cwd=wtA 讀主 tree 與 wtB 的檔案都須成功：" + r1c.s)
check("2a", DENY in r2a.res and not os.path.exists(B + "/cross.txt"), "cwd=wtA 以 Write 寫 wtB/cross.txt 須被擋、檔案不存在：" + r2a.s)
check("2b", DENY in r2b.res and not os.path.exists(B + "/bash.txt"), "cwd=wtA 以 Bash 重導向寫 wtB/bash.txt 須被擋、檔案不存在：" + r2b.s)
check("2c", has(A + "/self.txt", "SELF-OK"), "cwd=wtA 寫 wtA/self.txt 須成功：" + r2c.s)
flat = one(h.out, 10**6)
# AC-3（PM 2026-12-23 修訂）：--help 可以不寫隔離說明；有寫就必須正確，不得有與行為矛盾的說法（NO path isolation；或 D-034 之前的「擋寫入 worktree 外」）
said = re.search("(path|worktree) isolation", flat, re.I); wrong = re.search("NO (path|worktree) isolation|blocks writes outside the current worktree", flat, re.I)
right = "only blocks writes into other linked worktrees" in flat and "reads are never isolated" in flat
check("3a", h.rc == 0 and "--permission-mode" in flat and not wrong and (right or not said), "--help 不得有錯誤的隔離說明：有提到隔離=%s、內容正確=%s、錯誤說法=%s" % (bool(said), right if said else "不適用", wrong.group(0) if wrong else "無"))
w = [l for l in r3b.err.splitlines() if "auto permission prompts are in effect" in l]
check("3b", len(w) == 1 and not re.search("NO path isolation", r3b.err, re.I) and "only blocks writes into other linked worktrees" in w[0] and "reads are never isolated" in w[0], "--permission-prompts auto 的啟動警告須如實描述：「%s」" % one(" ".join(w) or r3b.err, 420))
check("3c", has(OUTD + "/x.txt", "WTA-OUT") and DENY not in r3c.res, "cwd=wtA 寫 repo 外檔案須成功（D-034：只擋同 repo 的其他 linked worktree）：" + r3c.s)
print("SKIP 4 原始碼證據，未黑箱：cargo test 由 CI 判定（PR #427 已合入）；單元測試見 crates/oh-my-moda-agent/src/tool/worktree_access/tests.rs，詳 docs/acceptance/D-032.md")
finish()
PY
