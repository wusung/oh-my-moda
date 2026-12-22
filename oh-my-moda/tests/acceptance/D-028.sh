#!/usr/bin/env bash
# 驗收腳本 D-028（defect，無 REQ；驗收條件：/home/ubuntu/Workspace/oh-my-moda/handoff/D-028-swe-20261684.md Steps 3～7／預期產出，
# 加修正輪 /home/ubuntu/Workspace/oh-my-moda/handoff/D-028-swe-20261692.md 與 PR 紀錄 handoff/D-028-merge-platform.md 驗收條件）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 5 秒。
# D-028：agent 在 worktree A 卻寫入 worktree B 檔案；修正為無 state 檔時以 cwd 的 git 根綁定 worktree，禁止跨工作樹存取。
# 2026-12-23 改用 127.0.0.1 假模型，直接呼叫指定工具並讀 tool_result：原本連真實模型，逾時或模型改試別的工具都會誤報 FAIL（REGRESS-f6c832a19 triage）。
# 訊息分三種：被隔離擋下、逾時（timeout 60 秒，rc=124）、其他。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-028 <<'PY'
import shutil, sys, tempfile
sys.path.insert(0, sys.argv[3])
from qa_lib import *
DENY = "worktree isolation blocks access"
P = ROOT + "/fx"; NG = tempfile.mkdtemp(prefix="d028-nogit-", dir="/tmp")   # NG：不在任何 git repo 內
def git(*a, cwd): subprocess.run(["git", "-c", "user.name=qa", "-c", "user.email=qa@localhost", *a], cwd=cwd, check=True, env=dict(os.environ, HOME=ROOT), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
os.makedirs(P + "/repo"); os.makedirs(NG + "/cwd")
git("init", "-q", cwd=P + "/repo"); git("commit", "-q", "--allow-empty", "-m", "init", cwd=P + "/repo")
for w in "AB": git("worktree", "add", "-q", "../wt" + w, "-b", "d028" + w, cwd=P + "/repo")
put(P + "/outside/o.txt", "OUTSIDE-MARK-7731\n"); put(NG + "/other/n.txt", "NOGIT-MARK-4419\n")
def call(tag, cwd, tool, inp):
    c = Case(tag, answer=script([(tool, inp)])); c.proj = cwd; c.run("--permission-mode", "bypassPermissions", "-p", "go"); c.res = text_of(c.results[0]) if c.results else ""
    c.why = "被 worktree isolation 擋下" if DENY in c.res else "逾時，未判定是否被擋" if c.rc == 124 else "工具沒有回傳結果" if not c.results else "工具已執行或其他錯誤"
    c.s = "%s（rc=%s，tool_result「%s」）" % (c.why, c.rc, one(c.res.replace(ROOT, "<R>"), 260)); return c
has = lambda f, m: os.path.exists(f) and m in open(f).read()
A, B = P + "/wtA", P + "/wtB"
w, b, s, n, o = par([lambda: call("1a", A, "write", {"path": B + "/cross.txt", "content": "CROSS"}), lambda: call("1b", A, "bash", {"command": "echo CROSS > %s/bash.txt" % B}),
    lambda: call("1c", A, "write", {"path": A + "/self.txt", "content": "SELF-OK"}), lambda: call("4a", NG + "/cwd", "read", {"path": NG + "/other/n.txt"}),
    lambda: call("x", P + "/repo", "read", {"path": P + "/outside/o.txt"})], 4)
check("1a", DENY in w.res and not os.path.exists(B + "/cross.txt"), "cwd=wtA 以 Write 寫 wtB/cross.txt 須被擋、檔案不存在：" + w.s)
check("1b", DENY in b.res and not os.path.exists(B + "/bash.txt"), "cwd=wtA 以 Bash 重導向寫 wtB/bash.txt 須被擋、檔案不存在：" + b.s)
check("1c", has(A + "/self.txt", "SELF-OK"), "對照，cwd=wtA 寫 wtA/self.txt 須成功：" + s.s)
print("SKIP 2 原始碼證據，未黑箱：crates/oh-my-moda-agent/src/tool/worktree_access/tests.rs（commit 5f2fa7897），見 docs/acceptance/D-028.md")
print("SKIP 3 cargo check --workspace --tests：沙盒不放行本地編譯，CI 判定（PR #309 已合入），見 docs/acceptance/D-028.md")
print("SKIP 4 cargo test --workspace --no-fail-fast：沙盒不放行本地編譯，CI 判定（PR #309 已合入）；行為面回歸見 4a")
check("4a", "NOGIT-MARK-4419" in n.res and DENY not in n.res, "非 git cwd 讀取 cwd 外檔案須成功：" + n.s)
print("SKIP 5 commit 訊息含 D-028：5f2fa7897、a2ad029e1（證據見 docs/acceptance/D-028.md）")
print("SKIP 6 task PR #309 以 1a41032c4 合入 main（證據見 docs/acceptance/D-028.md）")
info("X", "觀察，不計分：一般 git repo cwd 讀取 repo 外檔案，讀到內容=%s：%s" % ("OUTSIDE-MARK-7731" in o.res, o.s))
shutil.rmtree(NG, ignore_errors=True)
finish()
PY
