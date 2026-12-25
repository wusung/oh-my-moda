#!/usr/bin/env bash
# 驗收腳本 D-228（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-189-worktree-tools.md 的 AC-189-13、14、15、16；FR-189-16 情況 A～D）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。不需要 bwrap。沙盒不得位於 /tmp。
# 判定方式：127.0.0.1 stub 要求 EnterWorktreeTool（path／name）與 Bash（pwd、列檔）；以 Bash 的 pwd 輸出判定是否真的切換進專案外，
#   以檔案系統與 git 分支清單判定專案外是否產生目錄、檔案或分支。每個拒絕門檻都有「同一類正常路徑仍照常進入／建立」的對照。
# 範圍：AC-189-17～21（D-235 狀態檔）不在本腳本內，見驗收檔。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-228 <<'PY'
import sys, subprocess
sys.path.insert(0, sys.argv[3])
from qa_lib import *
from subprocess import PIPE, DEVNULL

def answer(calls):
    def f(r):
        n = len([1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"])
        if n >= len(calls): return {"text": "STUB-DONE"}
        key, inp = calls[n]
        name = next((x["name"] for x in r["req"]["tools"] if key in x["name"].lower()), key)
        return {"tool": name, "input": inp}
    return f

def sess(tag, cwd, calls=(), args=()):
    """一個 ommd -p 會話：假 HOME、同一工作目錄。calls 為 [(工具關鍵字, 參數)…]，工具結果依序收集。"""
    home = ROOT + "/" + tag + "/home"; os.makedirs(home, exist_ok=True)
    ANSWER[tag] = answer(list(calls)); REQS[tag] = []
    mg = ROOT + "/managed-%s.json" % tag; put(mg, {})
    env = dict(os.environ, HOME=home, LANG="C.UTF-8", LC_ALL="C.UTF-8", NO_PROXY="127.0.0.1", no_proxy="127.0.0.1", OMMD_TRUST_WORKSPACE="1",
               OMMD_MANAGED_SETTINGS_FILE=mg, OMMD_BASE_URL=URL + "/" + tag, OMMD_API_KEY="qa-fake-" + os.urandom(6).hex(), OMMD_MODEL="moda")
    p = subprocess.run(["timeout", "150", BIN, "-p", "go", "--permission-mode", "bypassPermissions", *args], cwd=cwd, env=env, stdin=DEVNULL, stdout=PIPE, stderr=PIPE)
    res = [text_of(b.get("content")) for r in REQS.get(tag, []) for b in r["results"]]
    return {"rc": p.returncode, "out": p.stdout.decode("utf-8", "replace"), "err": p.stderr.decode("utf-8", "replace"), "res": res}

def git(*a, cwd=None):
    return subprocess.run(["git", *a], cwd=cwd, stdout=PIPE, stderr=PIPE).stdout.decode("utf-8", "replace")

def mkrepo(d):
    os.makedirs(d, exist_ok=True)
    subprocess.run(["git", "init", "-q", d], check=True)
    git("config", "user.name", "qa-fixture", cwd=d); git("config", "user.email", "qa-fixture@invalid", cwd=d)
    put(d + "/a.txt", "x\n"); git("add", "a.txt", cwd=d); git("commit", "-qm", "init", cwd=d)
    return d

def wt(repo, path, branch):
    subprocess.run(["git", "-C", repo, "worktree", "add", "-q", path, "-b", branch], check=True, stdout=PIPE, stderr=PIPE)

def has_branch(repo, name):
    return name in git("branch", "--list", name, cwd=repo)

def entries(d):
    return sorted(os.listdir(d)) if os.path.isdir(d) else None

def entered(res, target):
    """Bash 工具結果中的 pwd 含 target（以路徑後段比對）＝工作目錄已切到 target。"""
    return len(res) >= 2 and target in res[1]

# ---- AC-189-13（FR-189-16 基本款，D-228；重現 sa-tmp/sa-226/t3.py）----
def ac13():
    # 外部目標是本庫登記的 worktree（位於專案外），使拒絕只能來自 FR-189-16 的路徑判定，而非「不是本庫 worktree」
    base = ROOT + "/a13"; P = mkrepo(base + "/proj"); X1 = base + "/ext/wt1"; os.makedirs(base + "/ext"); wt(P, X1, "ext1")
    os.makedirs(P + "/.claude/worktrees"); wt(P, P + "/.claude/worktrees/real", "worktree-real")
    os.symlink(X1, P + "/.claude/worktrees/evil")
    pwd = ("bash", {"command": "pwd", "description": "pwd13"})
    s = sess("a13", P, [("enter", {"path": ".claude/worktrees/evil"}), pwd])
    check("189-13", not entered(s["res"], "ext/wt1") and len(s["res"]) >= 2,
          "EnterWorktreeTool path=.claude/worktrees/evil（連結指向專案外有效 worktree）：工作目錄未切到 ext/wt1=%s；工具結果「%s」；pwd「%s」" %
          (not entered(s["res"], "ext/wt1"), one(s["res"][0] if s["res"] else "無", 160), one(s["res"][1] if len(s["res"]) > 1 else "無", 120)))
    c1 = sess("a13c1", P, [("enter", {"path": X1}), pwd])
    check("189-13對照-絕對路徑", not entered(c1["res"], "ext/wt1") and len(c1["res"]) >= 2, "同一外部目標以絕對路徑傳入：工作目錄未切到 ext/wt1=%s；工具結果「%s」" % (not entered(c1["res"], "ext/wt1"), one(c1["res"][0] if c1["res"] else "無", 140)))
    c2 = sess("a13c2", P, [("enter", {"path": ".claude/worktrees/real"}), pwd])
    check("189-13對照-真實", entered(c2["res"], "worktrees/real"), "`.claude/worktrees/` 內的真實 worktree：照常進入=%s；pwd「%s」" % (entered(c2["res"], "worktrees/real"), one(c2["res"][1] if len(c2["res"]) > 1 else "無", 140)))

# ---- AC-189-14（FR-189-16 父層連結，D-228 lead 追加；重現 sa-tmp/sa-228/t228.py）----
def ac14():
    # (a) .claude 整個是指向專案外的符號連結；(b) .claude/worktrees 是指向專案外的符號連結
    base = ROOT + "/a14"; P = mkrepo(base + "/proj")
    X = P; ca = base + "/ext/claudehome"; os.makedirs(ca + "/worktrees"); wt(P, ca + "/worktrees/evil", "ext-evil")   # 本庫登記的外部 worktree
    os.symlink(ca, P + "/.claude")
    pwd = ("bash", {"command": "pwd", "description": "pwd14a"})
    sa = sess("a14a", P, [("enter", {"path": ".claude/worktrees/evil"}), pwd])
    check("189-14a", not entered(sa["res"], "ext/claudehome") and len(sa["res"]) >= 2, ".claude 為專案外連結、path=.claude/worktrees/evil：工作目錄未切到專案外=%s；工具結果「%s」" % (not entered(sa["res"], "claudehome"), one(sa["res"][0] if sa["res"] else "無", 140)))
    P2 = mkrepo(base + "/proj2"); wd = base + "/ext2/wtdir"; os.makedirs(wd); wt(P2, wd + "/evil", "ext2-evil")   # 本庫登記的外部 worktree
    os.makedirs(P2 + "/.claude"); os.symlink(wd, P2 + "/.claude/worktrees")
    sb = sess("a14b", P2, [("enter", {"path": ".claude/worktrees/evil"}), pwd])
    check("189-14b", not entered(sb["res"], "ext2/wtdir") and len(sb["res"]) >= 2, ".claude/worktrees 為專案外連結、path=.claude/worktrees/evil：工作目錄未切到專案外=%s；工具結果「%s」" % (not entered(sb["res"], "ext2/wtdir"), one(sb["res"][0] if sb["res"] else "無", 140)))
    # 建立新 worktree：.claude 為專案外連結時拒絕，專案外不產生目錄、P 不留分支
    before = entries(ca + "/worktrees")
    sc = sess("a14c", P, [("enter", {"name": "newx"}), pwd])
    after = entries(ca + "/worktrees")
    check("189-14c", after == before and not has_branch(P, "worktree-newx") and not has_branch(X, "worktree-newx") and len(sc["res"]) >= 1 and not entered(sc["res"], "newx"),
          ".claude 為專案外連結、EnterWorktreeTool name=newx：專案外目錄前後=%s→%s（不變=%s）；P 分支 worktree-newx=%s；工具結果「%s」" %
          (before, after, after == before, has_branch(P, "worktree-newx"), one(sc["res"][0] if sc["res"] else "無", 140)))
    # 對照：.claude 與 .claude/worktrees 都在 toplevel 內的真實目錄，照常進入與建立
    Q = mkrepo(base + "/proj-ok"); os.makedirs(Q + "/.claude/worktrees"); wt(Q, Q + "/.claude/worktrees/real", "worktree-real")
    # 兩個對照分開會話：同一會話內先進入 real 再 name=ok，建立位置會落在 real 內（工作目錄已改變），不是本條的對照
    sd = sess("a14d", Q, [("enter", {"path": ".claude/worktrees/real"}), pwd])
    se = sess("a14e", Q, [("enter", {"name": "ok"}), pwd])
    check("189-14對照", entered(sd["res"], "worktrees/real") and os.path.isdir(Q + "/.claude/worktrees/worktree-ok") and has_branch(Q, "worktree-ok"),
          "真實目錄：path 進入真實 worktree=%s；name=ok（獨立會話）建立 .claude/worktrees/worktree-ok=%s、分支 worktree-ok=%s" % (entered(sd["res"], "worktrees/real"), os.path.isdir(Q + "/.claude/worktrees/worktree-ok"), has_branch(Q, "worktree-ok")))

# ---- AC-189-15（FR-189-16 情況 C，D-228 lead 追加）----
def ac15():
    base = ROOT + "/a15"; P = mkrepo(base + "/proj"); os.makedirs(P + "/.claude/worktrees")
    tgt = base + "/ext/target"; os.makedirs(tgt); os.symlink(tgt, P + "/.claude/worktrees/worktree-evil")
    mid = base + "/ext/mid"; os.makedirs(mid); os.symlink(mid, P + "/.claude/worktrees/worktree-mid")   # 名稱 mid/x 的中間層為 worktree-mid（建立時加 worktree- 前綴）
    pwd = ("bash", {"command": "pwd", "description": "pwd15"})
    b0 = entries(tgt)
    s = sess("a15", P, [("enter", {"name": "evil"}), pwd])
    check("189-15a", entries(tgt) == b0 and not os.path.exists(tgt + "/.git") and not has_branch(P, "worktree-evil") and not entered(s["res"], "ext/target"),
          "預置 .claude/worktrees/worktree-evil 指向專案外：name=evil 後外部目錄內容=%s（前=%s）、P 分支 worktree-evil=%s、工作目錄未切入=%s；工具結果「%s」" %
          (entries(tgt), b0, has_branch(P, "worktree-evil"), not entered(s["res"], "ext/target"), one(s["res"][0] if s["res"] else "無", 140)))
    m0 = entries(mid)
    s2 = sess("a15b", P, [("enter", {"name": "mid/x"}), pwd])
    check("189-15b", entries(mid) == m0 and not has_branch(P, "worktree-mid/x") and not entered(s2["res"], "ext/mid"),
          "名稱含 /，中間層 .claude/worktrees/mid 指向專案外：外部目錄內容=%s（前=%s）、工作目錄未切入=%s；工具結果「%s」" %
          (entries(mid), m0, not entered(s2["res"], "ext/mid"), one(s2["res"][0] if s2["res"] else "無", 140)))
    Q = mkrepo(base + "/proj-ok"); os.makedirs(Q + "/.claude/worktrees")
    sc = sess("a15c", Q, [("enter", {"name": "ok"}), pwd])
    check("189-15對照", os.path.isdir(Q + "/.claude/worktrees/worktree-ok") and has_branch(Q, "worktree-ok"),
          "name=ok（父鏈都在 toplevel 內）：建立於 .claude/worktrees/worktree-ok=%s、分支 worktree-ok=%s" % (os.path.isdir(Q + "/.claude/worktrees/worktree-ok"), has_branch(Q, "worktree-ok")))

# ---- AC-189-16（FR-189-16 情況 D，--worktree／REQ-055 交叉）----
def ac16():
    base = ROOT + "/a16"; P = mkrepo(base + "/proj"); out = base + "/ext/out"; os.makedirs(out); os.symlink(out, P + "/.ommd-worktrees")
    o0 = entries(out)
    s = sess("a16", P, [], args=["--worktree", "evil"])
    check("189-16", entries(out) == o0 and not has_branch(P, "evil") and "evil" not in (out and entries(out) or []),
          "`.ommd-worktrees` 指向專案外、--worktree evil：外部目錄內容=%s（前=%s）、分支 evil=%s；rc=%s；stderr「%s」" % (entries(out), o0, has_branch(P, "evil"), s["rc"], one(s["err"], 160)))
    Q = mkrepo(base + "/proj-ok")
    s2 = sess("a16c", Q, [("bash", {"command": "pwd", "description": "pwd16c"})], args=["--worktree", "evil"])
    check("189-16對照", os.path.isdir(Q + "/.ommd-worktrees/evil") and has_branch(Q, "evil"),
          "無連結的 --worktree evil：建立 .ommd-worktrees/evil=%s、分支 evil=%s；rc=%s" % (os.path.isdir(Q + "/.ommd-worktrees/evil"), has_branch(Q, "evil"), s2["rc"]))

check("0", all(any(os.access(d + "/" + x, os.X_OK) for d in os.environ["PATH"].split(":")) for x in ("git",)) and not os.path.realpath(SB).startswith("/tmp/"), "git 可用；沙盒不在 /tmp 之下")
ac13(); ac14(); ac15(); ac16()
finish()
PY
