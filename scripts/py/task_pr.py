#!/usr/bin/env -S python3 -I
"""swe 完成任務後推分支、開 task PR（PR-PER-TASK；使用者 2026-12-09「platform 合併工作應該是單純呼 gh merge」）。取代「寫合併單→platform 批次」。

swe（moda agent）不得直接執行 gh 或設定 OMMD_PR_PUSH（git-guard），一律經本腳本：
  python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <ID> [--branch <分支>] [--title "<摘要>"] [--body-file <檔>|-]
    <ID>      Task ID（SA-200），或 swe-fix 沿用的分支名 ID（SA-062-swe-1131）；PR 紀錄寫在 handoff/<ID>-merge-platform.md
    --branch  預設＝目前目錄（swe 的 worktree）所在分支；須為 <ID> 或 <ID>-…，且符合 pr_lib.is_task_branch（<TaskID>-…；*-swe-ommd 試跑不收）
    --title   PR 標題摘要（單行、≤200 字）；PR 標題＝「[<TaskID>] <摘要>」。重推時省略＝沿用 PR 紀錄的標題
    --body-file  PR 說明（- ＝stdin，可用 heredoc）；重推時省略＝沿用 PR 紀錄的說明。內容同舊合併單：Task ID、分支、worktree、派工單路徑、
              `cargo check --workspace` 最後 5 行、`git log --oneline main..HEAD`、改了哪些檔與原因、驗收條件；純文件任務加「**純文件：** 是」；
              crates/ 淨刪 >150 行加「**大量刪除：** <理由>」（merge-guard 規則，pr_merge.py 合併前以 task_guard.py 檢查 PR 說明）
做法（依序，任一失敗就停、最後一行 TASKPR FAIL）：
  1. 檢查：分支存在、有 main 以外的 commit、worktree 沒有未 commit 的追蹤檔改動；標題單行；說明 ≤64KB；標題＋說明過 gitleaks stdin（沒有 gitleaks → FAIL）。
  2. 推本機 main（push-remote.sh 一般模式，exit 0＝PUSH OK／SKIP 才繼續）：PR 以 origin/main 為基準，本機未推的交接單 commit 才不會混進 PR diff。
  3. 推分支：OMMD_PR_PUSH=1 push-remote.sh --branch <分支> --quiet（gitleaks；遠端不是本機祖先 → 先刪遠端再推，不 force；
     刪遠端分支會讓 GitHub 關閉舊 PR，下一步開新 PR）。解衝突請 `git merge main`，不要 rebase。
  4. 本 repo 帳號的非 fork OPEN PR（head＝此分支）：有 → gh pr edit 更新標題與說明；沒有 → gh pr create --base main。
     說明結尾自動附「🤖 Generated with [Claude Code](https://claude.com/claude-code)」（已有就不重複）。
  5. 寫 PR 紀錄 handoff/<ID>-merge-platform.md（沿用合併單檔名：推進器的 swe／合併單狀態機（lib-roles.sh swe_facts、merge_facts、
     swe-fix-start.sh、wt-cleanup.sh）照舊判讀「已交出」與「verify-fail 較新＝待修」；hold-batch 存在時不進批次）。開頭是腳本寫的欄位
     （**PR:**、**分支：**、**Worktree:**、**Head：**、**標題：**），之後是 PR 說明原文。
之後：推進器規則 10b-pr 開 review tab 審查；merge-guard／CI／review 通過且非敏感路徑 → pr-merge.sh 以 gh pr merge 合併（scripts/py/pr_merge.py）；
  FAIL → handoff/<ID>-verify-fail.md → 推進器開 swe 在原分支修 → 再執行本腳本重推。
最後一行：TASKPR OPEN #<n> <url> <head 40 位> | TASKPR FAIL <原因>（exit 0／1）
"""
import argparse
import datetime
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402

RID_RE = re.compile(r"^[A-Z]+-[0-9]+[a-z]?(-[A-Za-z0-9._-]{1,80})?$")
BODY_MARK = "<!-- task_pr.py：以下為 PR 說明 -->"
FOOTER = "🤖 Generated with [Claude Code](https://claude.com/claude-code)"
MAX_BODY = 65536


class Fail(Exception):
    pass


def main_root(start):
    """主 tree（git common dir 的上一層）：本腳本從 worktree 內的副本執行也寫到主 tree 的 handoff/。"""
    rc, o, _ = L.run(["git", "-C", str(start), "rev-parse", "--path-format=absolute", "--git-common-dir"], timeout=30)
    if rc:
        raise Fail(f"找不到 git repo（{start}）")
    return Path(o.strip()).parent


def record_path(ctx, rid):
    return ctx.handoff / f"{rid}-merge-platform.md"


def read_record(path):
    """→ (標題, 說明)；沒有紀錄或不是本腳本寫的 → (None, None)。"""
    try:
        text = Path(path).read_text(encoding="utf-8", errors="replace")
    except OSError:
        return None, None
    if BODY_MARK not in text:
        return None, None
    head, _, body = text.partition(BODY_MARK + "\n")
    m = re.search(r"^\*\*標題(?:：|:)\*\*\s*(.+)$", head, re.M)
    return (m.group(1).strip() if m else None), body


def leaks(text):
    try:
        p = subprocess.run(["gitleaks", "stdin", "--redact", "--no-banner", "--exit-code", "1"], input=text, capture_output=True,
                           text=True, timeout=120, check=False)
    except FileNotFoundError as e:
        raise Fail("沒有 gitleaks，不送 PR") from e
    except (OSError, subprocess.TimeoutExpired) as e:
        raise Fail(f"gitleaks 執行失敗：{e}") from e
    if p.returncode:
        raise Fail("gitleaks 在標題或說明發現疑似憑證（或 gitleaks 執行失敗），不送 PR")


def push(ctx, *args, env=None):
    rc, o, e = L.run(["bash", str(ctx.root / "scripts" / "push-remote.sh"), *args], timeout=900, env=env)
    return rc, L.last_line(o or e)


def open_pr(ctx, rid, branch=None, title=None, body=None, cwd=None):
    """開或更新 task PR，寫 PR 紀錄 → 最後一行（TASKPR OPEN …）；失敗 → Fail。"""
    if not RID_RE.match(rid or ""):
        raise Fail(f"ID 須為 <TaskID> 或 <TaskID>-<分支其餘部分>：{L.safe_text(rid, 80) or '（空）'}")
    if not branch:
        rc, o, _ = L.run(["git", "-C", str(cwd or os.getcwd()), "branch", "--show-current"], timeout=30)
        branch = o.strip() if rc == 0 else ""
    if not (branch == rid or branch.startswith(rid + "-")):
        raise Fail(f"分支 {L.safe_text(branch, 100) or '（空）'} 不是 {rid} 或 {rid}-…（請在任務 worktree 執行，或以 --branch 指定）")
    if not L.is_task_branch(branch):
        raise Fail(f"分支 {branch} 不是 task PR 分支（<TaskID>-…；*-swe-ommd 試跑成果不進系統）")
    tid = L.task_id(branch)
    rc, head, _ = ctx.git("rev-parse", "-q", "--verify", f"refs/heads/{branch}^{{commit}}")
    head = head.strip()
    if rc or not head:
        raise Fail(f"沒有本機分支 {branch}")
    if int(ctx.git("rev-list", "--count", f"main..{head}")[1].strip() or 0) == 0:
        raise Fail(f"{branch} 沒有 main 以外的 commit")
    wt = L.worktree_of(ctx, branch)
    if wt:
        rc, o, _ = L.run(["git", "-C", wt, "status", "--porcelain", "-uno"], timeout=60)
        if rc == 0 and o.strip():
            raise Fail(f"{wt} 有未 commit 的改動（{' '.join(o.split())[:120]}）：先 commit 再開 PR")
    rec = record_path(ctx, rid)
    old_title, old_body = read_record(rec)
    title = (title if title is not None else old_title or "").strip()
    body = body if body is not None else old_body
    if not title or "\n" in title or len(title) > 200:
        raise Fail("標題須為非空單行、最長 200 字（重推時沿用 PR 紀錄的標題；第一次須給 --title）")
    if not body or not body.strip():
        raise Fail("沒有 PR 說明（第一次須給 --body-file；重推時沿用 PR 紀錄的說明）")
    if len(body.encode("utf-8")) > MAX_BODY:
        raise Fail("PR 說明超過 64KB")
    full_title = f"[{tid}] {title}"
    leaks(full_title + "\n" + body)
    if not shutil.which("gh"):
        raise Fail("沒有 gh")
    rc, r = push(ctx)
    if rc:
        raise Fail(f"推本機 main 失敗（{r}）：PR 以 origin/main 為基準，須先推本機 main")
    rc, r = push(ctx, "--branch", branch, "--quiet", env={"OMMD_PR_PUSH": "1"})
    if not r.startswith("PUSH OK"):
        raise Fail(f"推分支失敗：{r}")
    pr_body = body.rstrip("\n") + ("" if FOOTER in body else f"\n\n{FOOTER}") + "\n"
    me = L.gh_login()
    rc, o, e = L.run(["gh", "pr", "list", "--head", branch, "--state", "open", "--json", "number,url,baseRefName,isCrossRepository,author"],
                     timeout=60, cwd=str(ctx.root))
    try:
        prs = json.loads(o) if rc == 0 else None
    except ValueError:
        prs = None
    if not isinstance(prs, list):
        raise Fail(f"gh pr list 失敗（gh 未登入？）：{L.safe_text(L.last_line(e), 200)}")
    own = sorted((p for p in prs if L.own_pr(p, me)), key=lambda p: int(p.get("number", 0)))
    if own:
        n, url = str(own[0]["number"]), own[0].get("url") or ""
        if own[0].get("baseRefName") != "main":
            raise Fail(f"既有 PR #{n} 的 base 不是 main：請在 GitHub 關閉後重跑")
        rc, o, e = L.run(["gh", "pr", "edit", n, "--title", full_title, "--body-file", "-"], timeout=60, input=pr_body, cwd=str(ctx.root))
        if rc:
            raise Fail(f"gh pr edit #{n}：{L.safe_text(' '.join((o + e).split()), 300)}")
        what = "更新"
    else:
        rc, o, e = L.run(["gh", "pr", "create", "--base", "main", "--head", branch, "--title", full_title, "--body-file", "-"],
                         timeout=60, input=pr_body, cwd=str(ctx.root))
        nums = re.findall(r"https://\S+/pull/([0-9]+)", o + e)
        if not nums:
            raise Fail(f"gh pr create：{L.safe_text(' '.join((o + e).split()), 300)}")
        n = nums[-1]
        url = re.findall(r"https://\S+/pull/[0-9]+", o + e)[-1]
        what = "開立"
    now = datetime.datetime.now().strftime("%Y-%m-%d %H:%M:%S")
    lines = [f"**Task ID:** {rid}", f"**PR:** #{n} {url}", f"**分支：** {branch}", *([f"**Worktree:** {wt}"] if wt else []),
             f"**Head：** {head}", f"**標題：** {title}",
             f"**開立：** task_pr.py {now}（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）", "",
             BODY_MARK, body.rstrip("\n") + "\n"]
    tmp = rec.with_name(rec.name + ".tmp")
    tmp.write_text("\n".join(lines), encoding="utf-8")
    tmp.replace(rec)
    ctx.log("pr", f"task_pr {what} {branch} → PR #{n}（head {head[:7]}；紀錄 {rec.name}）")
    return f"TASKPR OPEN #{n} {url} {head}"


def main(argv, stdin=None):
    ap = argparse.ArgumentParser(prog="task_pr.py")
    ap.add_argument("--root")
    sub = ap.add_subparsers(dest="cmd", required=True)
    o = sub.add_parser("open")
    o.add_argument("rid")
    o.add_argument("--branch")
    o.add_argument("--title")
    o.add_argument("--body-file")
    a = ap.parse_args(argv)
    try:
        root = Path(a.root) if a.root else main_root(Path(__file__).resolve().parent)
        body = None
        if a.body_file == "-":
            body = (stdin or sys.stdin).read()
        elif a.body_file:
            body = Path(a.body_file).read_text(encoding="utf-8", errors="replace")
        line = open_pr(L.Ctx(root), a.rid, a.branch, a.title, body)
    except (Fail, OSError) as e:
        print(f"TASKPR FAIL {e}")
        return 1
    print("下一步：推進器規則 10b-pr 開 review tab 審查；merge-guard、CI、review 都通過後由 pr-merge.sh 合併（不要自行 gh）。本輪結束。")
    print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
