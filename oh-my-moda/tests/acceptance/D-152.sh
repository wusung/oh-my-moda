#!/usr/bin/env bash
# 驗收腳本 D-152（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-189-worktree-tools.md FR-189-02、FR-189-07；條件來源：backlog D-152＋handoff/D-152-swe-20262249.md 驗收）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
# 2026-12-25 版以真實模型呼叫工具；2027-01-01 改為 127.0.0.1 stub 模型（假 HOME、假金鑰、暫存 repo，不需金鑰、不連外），
# 原 1～6 的情境與斷言不變，新增 7～9（origin/HEAD、無 remote、~/.claude/settings.json）。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
# 本腳本只在沙盒內建立 repo；沙盒本身不得位於任何 git repo 之內。不做任何遞迴刪除（每次用新目錄）。
case "$SB" in */ommd-sandbox/*|/tmp/*) ;; *) echo "拒絕執行：沙盒 $SB 不在 ommd-sandbox 或 /tmp 之下" >&2; exit 2 ;; esac
git -C "$SB" rev-parse --git-dir >/dev/null 2>&1 && { echo "拒絕執行：沙盒位於 git repo 之內" >&2; exit 2; }
export GIT_CONFIG_NOSYSTEM=1
for v in $(env | sed -n 's/^\(GIT_DIR\|GIT_WORK_TREE\|GIT_INDEX_FILE\)=.*/\1/p'); do unset "$v"; done
exec python3 -I - "$SB" "$BIN" "$HERE" D-152 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *


def git(c, d, *a):
    return subprocess.run(["git", "-C", d, "-c", "user.name=qa", "-c", "user.email=qa@sandbox.invalid", "-c", "commit.gpgsign=false", *a],
                          env=c.env, check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout.decode().strip()


def commit(c, d, name):
    put(d + "/" + name, name + "\n")
    git(c, d, "add", name)
    git(c, d, "commit", "-qm", name)
    return git(c, d, "rev-parse", "HEAD")


def mk(tag, **layers):
    name = "d152-" + tag
    def answer(r):    # 工具名取自請求的工具清單
        if r["results"]:
            return {"text": "STUB-DONE"}
        tool = next((t for t in r["tools"] if t.lower().startswith("enterworktree")), None)
        return {"tool": tool, "input": {"name": name}} if tool else {"text": "NO-ENTERWORKTREE-TOOL " + ",".join(r["tools"])}
    c = Case(tag, answer=answer, env={"OMMD_TRUST_WORKSPACE": "1"}, **layers)
    c.wt = name
    return c


def enter(c):
    """執行一次，回傳 worktree 的 HEAD（沒建立則 None）。"""
    c.run("--permission-mode", "bypassPermissions", "-p", "go", t=120)
    wt = "%s/.claude/worktrees/%s" % (c.proj, c.wt)
    if not os.path.isdir(wt):
        wt = "%s/.claude/worktrees/worktree-%s" % (c.proj, c.wt)
    if not os.path.isdir(wt):
        info(c.tag, "rc=%s 工具結果=%s stderr=%s" % (c.rc, one(c.results, 300), one(c.err, 200)))
        return None
    return git(c, wt, "rev-parse", "HEAD")


def feature_repo(c):
    git(c, c.proj, "init", "-q", "-b", "main")
    m1 = commit(c, c.proj, "m1")
    git(c, c.proj, "checkout", "-qb", "feat")
    return m1, commit(c, c.proj, "f2")


def judge(i, label, got, want, names):
    who = [k for k, v in names.items() if v == got]
    check(i, got is not None and got == want, "%s：worktree HEAD=%s（%s），預期 %s" % (label, got and got[:9], "／".join(who) or "無", want[:9]))


# ---------- 1～6 原情境 ----------
for i, label, settings, want in [("1", "無設定檔", None, "main"), ("2", "設定檔沒有 worktree 區段", {}, "main"), ("3", "worktree 為空物件", {"worktree": {}}, "main"),
                                 ("4", "baseRef=fresh", {"worktree": {"baseRef": "fresh"}}, "main"), ("5", "baseRef=head", {"worktree": {"baseRef": "head"}}, "feat"),
                                 ("6", "baseRef=空字串", {"worktree": {"baseRef": ""}}, "main")]:
    c = mk("c" + i, **({} if settings is None else {"user": settings}))
    m1, f2 = feature_repo(c)
    s = {"main": m1, "feat": f2}
    judge(i, label, enter(c), s[want], s)

# ---------- 7 origin/HEAD：origin 與本機 main 各有對方沒有的 commit ----------
for tag, base in (("7a", "fresh"), ("7b", "head")):
    c = mk("c" + tag, user={"worktree": {"baseRef": base}})
    bare, other = c.d + "/remote.git", c.d + "/other"
    subprocess.run(["git", "init", "-q", "--bare", "-b", "main", bare], env=c.env, check=True)
    git(c, c.proj, "init", "-q", "-b", "main")
    m1 = commit(c, c.proj, "m1")
    git(c, c.proj, "remote", "add", "origin", bare)
    git(c, c.proj, "push", "-q", "origin", "main")
    subprocess.run(["git", "clone", "-q", bare, other], env=c.env, check=True)
    o2 = commit(c, other, "o2")
    git(c, other, "push", "-q", "origin", "main")
    git(c, c.proj, "fetch", "-q", "origin")
    git(c, c.proj, "remote", "set-head", "origin", "main")
    l2 = commit(c, c.proj, "l2")
    refs = (git(c, c.proj, "symbolic-ref", "refs/remotes/origin/HEAD"), git(c, c.proj, "rev-parse", "origin/main"), git(c, c.proj, "rev-parse", "main"))
    assert refs == ("refs/remotes/origin/main", o2, l2) and o2 != l2
    s = {"共同祖先": m1, "origin/main": o2, "本機 HEAD": l2}
    judge(tag, "origin/HEAD 存在、baseRef=%s" % base, enter(c), o2 if base == "fresh" else l2, s)

# ---------- 8 沒有 remote、分支不叫 main／master ----------
for tag, with_main in (("8a", False), ("8b", True)):
    c = mk("c" + tag, user={"worktree": {"baseRef": "fresh"}})
    git(c, c.proj, "init", "-q", "-b", "trunk")
    t1 = commit(c, c.proj, "t1")
    t2 = commit(c, c.proj, "t2")
    if with_main:
        git(c, c.proj, "branch", "main", t1)
    s = {"main／t1": t1, "HEAD(trunk)": t2}
    judge(tag, "無 remote、分支 trunk、fresh%s" % ("，另有 main 指向另一個 commit" if with_main else ""), enter(c), t1 if with_main else t2, s)

# ---------- 9 baseRef 只寫在 ~/.claude/settings.json ----------
HEAD_ = {"worktree": {"baseRef": "head"}}
for tag, label, layers, want in (("9a", "只寫在 ~/.claude/settings.json", {"claude_user": HEAD_}, "feat"),
                                 ("9b", "同一內容寫在 ~/.ommd/settings.json", {"user": HEAD_}, "feat"),
                                 ("9c", "~/.claude/settings.json 移除該鍵", {"claude_user": {"worktree": {}}}, "main")):
    c = mk("c" + tag, **layers)
    m1, f2 = feature_repo(c)
    s = {"main": m1, "feat": f2}
    judge(tag, label, enter(c), s[want], s)
finish()
PY
