#!/usr/bin/env -S python3 -I
"""多分支共同失敗 WAIT 的自動重新判定（main_broken.pr_wait 判 shared 時呼叫；2026-12-19 PR #384／#385 事故）。

背景：main_broken.shared_fail 把 PR 放 WAIT「等 main 修好後自動重新判定」，但 PR head 不變、失敗的 run 永遠是失敗的，
沒有東西觸發新 CI（gh run rerun 沿用舊的 merge ref、且被 hook 擋）：#384（run 50462602729，15:58）與 #385（run 50463333886，16:06）
同樣 autocompact 測試失敗，修正 PR #383 16:17 合入 main，一小時後 #384 仍 WAIT、被稽核判 STALE，coordinator 手動併 origin/main 重推才解開。

做法（maybe；只在 pr_wait 寫入模式、判為多分支共同失敗時）：
  1. ci-result.sh 輸出的 RUN 行取失敗的 run 與分支 B；B 須為 PR 分支（pr_lib.push_kind＝PR：pr/*、task、fix）。
  2. main 已前進：refs/remotes/origin/main 第一親代上有 PR head 沒有、committer 時間晚於該 run created_at 的 merge commit
     （created_at 以 gh api repos/<repo>/actions/runs/<run> 取得，永久快取 .pump/run-created-<run>；origin/main 由推進器規則 0 每 180 秒 fetch）。
     main 沒有前進 → 不動作（等修正合入；CI-shared-fail-lead.md 的修正也是以 PR merge commit 進 main）。
  3. 同一 (PR, head) 每 RETRY 秒最多試一次（.pump/shared-recheck-<n>：「<head> <新 commit|-> <epoch>」）。
  4. 建合併 commit（同 pr_lib.sync_main：git merge-tree --write-tree 無衝突才 commit-tree；第一親代 PR head、第二親代 origin/main；
     不碰任何工作樹）；衝突 → 不動作、記 log（之後照舊由退回流程處理）。
  5. 本機分支前進到該 commit：分支在某個 worktree checkout → 該 worktree 沒有未提交的追蹤檔改動才 git merge --ff-only（有改動 → 不動作）；
     沒有 checkout → git update-ref（舊值＝PR head，原子比對）；本機沒有分支 → 從 PR head 建立。本機分支不是 PR head（例：作者有未推的 commit）→ 不動作。
     上次已建好、推送失敗（本機分支＝紀錄的新 commit）→ 只重推。
  6. 推送：OMMD_PR_PUSH=1 push-remote.sh --branch B --quiet（與 pr-open.sh／task_pr.py 同一條路：gitleaks、不 force；
     遠端 head＝PR head 是新 commit 的祖先，一般 fast-forward 推送，PR 不會被關閉）。新 head → GitHub 跑新 CI → 推進器下一輪照常判定。
不做：gh run rerun、force push、rebase、改 PR 說明或 PR 紀錄。
回傳：一行說明（已併 origin/main 重推）或 ""（沒有動作）；失敗原因只寫 patrol.log（同一原因、同一 head 一次）。
"""
import datetime
import re
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))   # -I 不含腳本目錄
import pr_lib as L  # noqa: E402

RETRY = 600
MAIN = "refs/remotes/origin/main"


def run_created(ctx, repo, run, write=True):
    """run 的 created_at（epoch）；完成的 run 不變，永久快取 .pump/run-created-<run>（write=False 不寫）。查不到 → None。"""
    p = ctx.pump_dir / f"run-created-{run}"
    try:
        return float(p.read_text(encoding="utf-8").strip())
    except (OSError, ValueError):
        pass
    j = L.run_json(["gh", "api", f"repos/{repo}/actions/runs/{run}"], cwd=str(ctx.root)) if repo else None
    try:
        t = datetime.datetime.fromisoformat(str(j.get("created_at")).replace("Z", "+00:00")).timestamp()
    except (AttributeError, ValueError):
        return None
    if not write:
        return t
    try:
        ctx.pump_dir.mkdir(parents=True, exist_ok=True)
        p.write_text(f"{int(t)}\n", encoding="utf-8")
    except OSError:
        pass
    return t


def main_moved(ctx, head, created):
    """origin/main 第一親代上，created 之後、head 沒有的 merge commit → 「<h7> <標題>」；否則 ""。"""
    rc, o, _ = ctx.git("log", "-n1", "--merges", "--first-parent", f"--since=@{int(created)}", "--format=%h %s", MAIN, "--not", head)
    return L.safe_text(o.splitlines()[0], 120) if rc == 0 and o.strip() else ""


def _rev(ctx, ref):
    rc, o, _ = ctx.git("rev-parse", "-q", "--verify", f"{ref}^{{commit}}")
    return o.strip() if rc == 0 else ""


def _state(ctx, n):
    try:
        p = (ctx.pump_dir / f"shared-recheck-{n}").read_text(encoding="utf-8").split()
        return p[0], p[1], float(p[2])
    except (OSError, IndexError, ValueError):
        return "", "", 0.0


def _merge_commit(ctx, branch, head, target):
    """merge-tree 無衝突 → (新 commit, "")；否則 ("", 原因)。"""
    rc, t, e = ctx.git("merge-tree", "--write-tree", head, target)
    if rc:
        return "", f"與 origin/main {target[:12]} 衝突"
    rc, c, e = ctx.git("commit-tree", t.splitlines()[0], "-p", head, "-p", target,
                       "-m", f"Merge origin/main into {branch}（多分支共同失敗、main 已前進：自動重新判定，shared_recheck.py）")
    c = c.strip()
    return (c, "") if rc == 0 and re.fullmatch(r"[0-9a-f]{40}", c) else ("", f"commit-tree 失敗：{L.safe_text(L.last_line(e), 160)}")


def _move(ctx, branch, cur, head, c):
    """本機分支 cur（＝head 或空）→ c；成功 → ""，否則原因。"""
    wt = L.worktree_of(ctx, branch)
    if wt:
        rc, o, _ = L.run(["git", "-C", wt, "status", "--porcelain", "--untracked-files=no"])
        if rc or o.strip():
            return f"worktree {wt} 有未提交改動（或無法讀取），不動"
        rc, o, e = L.run(["git", "-C", wt, "merge", "-q", "--ff-only", c])
        return "" if rc == 0 else f"worktree {wt} ff 失敗：{L.safe_text(L.last_line(o + e), 160)}"
    rc, _, e = ctx.git("update-ref", f"refs/heads/{branch}", c, cur or "")
    return "" if rc == 0 else f"update-ref 失敗：{L.safe_text(L.last_line(e), 160)}"


def maybe(ctx, n, head, pr_out, repo, now=None):
    """多分支共同失敗 WAIT 中、main 已前進 → 併 origin/main 重推 PR 分支 → 說明；沒有動作 → ""。repo：無參數函式（需要時才查）。"""
    now = now or time.time()
    m = re.search(r"^RUN ([0-9]+) commit=[0-9a-f]+ branch=(\S+)", pr_out or "", re.M)
    if not m or L.push_kind(m.group(2)) != "PR" or not re.fullmatch(r"[0-9a-f]{40}", head or ""):
        return ""
    run, branch = m.groups()
    sh, sc, st = _state(ctx, n)
    if sh == head and now - st < RETRY:
        return ""
    target = _rev(ctx, MAIN)
    if not target or ctx.git("merge-base", "--is-ancestor", target, head)[0] == 0:
        return ""   # 沒有 origin/main，或 PR 已含最新 origin/main（新 CI 會照實判定）
    created = run_created(ctx, repo(), run)
    moved = main_moved(ctx, head, created) if created else ""
    if not moved:
        return ""

    def give_up(why, c="-"):
        _save(ctx, n, head, c, now)
        ctx.log("pr", f"PR #{n}（{branch}，head {head[:7]}）多分支共同失敗、main 已前進（{moved}），自動併 origin/main 重推未執行：{why}")
        return ""

    cur = _rev(ctx, f"refs/heads/{branch}")
    if cur and cur == sc and sh == head:
        c = sc   # 上次已建好、推送失敗 → 只重推
    elif cur and cur != head:
        return give_up(f"本機分支 {cur[:7]} 不是 PR head")
    else:
        if not cur and not L.ensure_commit(ctx, head, branch):
            return give_up("本機沒有 PR head")
        c, why = _merge_commit(ctx, branch, head, target)
        if not c:
            return give_up(why)
        why = _move(ctx, branch, cur, head, c)
        if why:
            return give_up(why)
    _save(ctx, n, head, c, now)
    rc, o, e = L.run(["bash", str(ctx.root / "scripts" / "push-remote.sh"), "--branch", branch, "--quiet"], timeout=420, env={"OMMD_PR_PUSH": "1"})
    r = L.safe_text(L.last_line(o or e), 200)
    if rc or not r.startswith("PUSH OK"):
        return give_up(f"推送失敗（{RETRY} 秒後重推）：{r}", c)
    ctx.log("pr", f"PR #{n}（{branch}）多分支共同失敗、main 已前進（{moved}）→ 併 origin/main {target[:7]} 為 {c[:7]} 重推，等新 CI")
    return f"main 已前進（{moved}），已自動併 origin/main 重推（新 head {c[:7]}），等新 CI"


def _save(ctx, n, head, c, now):
    try:
        ctx.pump_dir.mkdir(parents=True, exist_ok=True)
        (ctx.pump_dir / f"shared-recheck-{n}").write_text(f"{head} {c} {int(now)}\n", encoding="utf-8")
    except OSError:
        pass
