#!/usr/bin/env -S python3 -I
"""swe 完成任務後推分支、開 task PR（PR-PER-TASK；使用者 2026-12-09「platform 合併工作應該是單純呼 gh merge」）。取代「寫合併單→platform 批次」。

swe（moda agent）不得直接執行 gh 或設定 OMMD_PR_PUSH（git-guard），一律經本腳本（在任務 worktree 內執行，只操作目前 worktree 的分支）：
  cd <任務 worktree> && python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <ID> [--title "<摘要>"] [--body-file -|<檔>]
    <ID>      Task ID（SA-200）、swe-fix 沿用的分支名 ID（SA-062-swe-1131），或出版線修正分支名（RELEASE-v0.2.0-x、REGRESS-…、INTEGRATE-…、
              FIX-…、DEVELOP-…；類別 fix，2026-12-10 C1）；PR 紀錄寫在 handoff/<ID>-merge-platform.md
    分支      ＝目前目錄所在分支（2026-12-10 A5：不收 --branch）；須為 <ID> 或 <ID>-…，且為變更分支（pr_lib.is_change_branch：
              <TaskID>-… 或出版線修正分支；*-swe-ommd 試跑、*-backport-v… 不收）；prep/*（出版準備分支）一律拒絕；
              task 分支的 main..HEAD 含出版線 commit（release/* 或 v*-rc* tag 可達、不在 main）也拒絕（2026-12-23 REGRESS-verdict-gate 第 9 點）
    --title   PR 標題摘要（單行、≤200 字）；PR 標題＝「[<TaskID 或分支>] <摘要>」。重推時省略＝沿用 PR 紀錄的標題
    --body-file  PR 說明：`-`（stdin，可用 heredoc），或 realpath 落在目前 worktree、或 /tmp/claude-<uid>/（scratchpad）內的檔案
              （2026-12-10 A3：~/.config 等其他位置一律拒絕，避免把憑證檔當說明送上 GitHub）。重推時省略＝沿用 PR 紀錄的說明。
              內容：Task ID、分支、worktree、派工單路徑、`git log --oneline main..HEAD`、改了哪些檔與原因、
              驗收條件；純文件任務加「**純文件：** 是」；crates/ 淨刪 >150 行加「**大量刪除：** <理由>」（pr_merge.py 合併前以 task_guard.py 檢查）
  根目錄：主 tree（pr_lib.main_root：本腳本必須是主 tree 的那一份；不收 --root；測試以環境 OMMD_TEST_ROOT 注入，git-guard 擋 agent 自設）。
做法（依序，任一失敗就停、最後一行 TASKPR FAIL）：
  1. 檢查：分支存在、有 main 以外的 commit、worktree 沒有未 commit 的追蹤檔改動；標題單行；說明 ≤64KB；標題＋說明過 gitleaks stdin（沒有 gitleaks → FAIL）。
     退回檔（<ID>-verify-fail.md）比 PR 紀錄新、針對目前 head，且標題與說明都沒變 → FAIL（2026-12-10 B6：相同內容重推不會改變結果，也不得把「待修」
     蓋成「已交出」；只改說明（例：補「**大量刪除：**」理由，merge-guard 依說明重驗）放行；
     2026-12-16：限退回原因提到「大量刪除」或「純文件」者——改到 handoff/ 等內容問題改說明不會過）。
  2. 查本 repo 帳號的 OPEN PR（head＝此分支、base main、非 fork）：已有、且同分支另有 ID 不同的 PR 紀錄 → FAIL（2026-12-10 B10：避免舊合併單覆寫已開的 PR）。
  3. 推本機 main（push-remote.sh 一般模式，exit 0＝PUSH OK／SKIP 才繼續）：PR 以 origin/main 為基準，本機未推的交接單 commit 才不會混進 PR diff。
  4. 推分支：OMMD_PR_PUSH=1 push-remote.sh --branch <分支> --quiet（gitleaks；遠端不是本機祖先 → 先刪遠端再推，不 force）。解衝突請 `git merge main`，不要 rebase。
  5. 遠端分支被刪除重建（推送前的遠端 head 不是本機 head 的祖先）：GitHub 會關閉舊 PR → 等舊 PR 確認 CLOSED（最多 TASKPR_CLOSE_WAIT 秒，預設 60）
     再 gh pr create 開新 PR；不 edit 舊 PR（2026-12-10 B7）。否則有 OPEN PR → gh pr edit 更新標題與說明；沒有 → gh pr create --base main。
     說明結尾自動附「🤖 Generated with [Claude Code](https://claude.com/claude-code)」（已有就不重複）。
  6. 寫 PR 紀錄 handoff/<ID>-merge-platform.md（沿用合併單檔名：推進器的 swe／合併單狀態機照舊判讀「已交出」與「verify-fail 較新＝待修」；
     批次流程略過含 BODY_MARK 的紀錄）。開頭是腳本寫的欄位（**PR:**、**分支：**、**Worktree:**、**Head：**、**標題：**），之後是 PR 說明原文。
     舊紀錄屬本分支且有「**暫緩合併：**」行（PM 裁決或 lead 寫入，2026-12-23 PR-HOLD）→ 重推時照抄到新紀錄末行（只有寫入者能解除）。
之後：推進器規則 10b-pr 開 review tab 審查；merge-guard／CI／review 通過且分級 auto → 推進器推 platform 執行 pr-merge.sh，以 gh pr merge 合併（scripts/py/pr_merge.py；2026-12-12）；
  FAIL → handoff/<ID>-verify-fail.md → 推進器開 swe 在原分支修 → 再執行本腳本重推。
最後一行：TASKPR OPEN #<n> <url> <head 40 位> | TASKPR FAIL <原因>（exit 0／1）
"""
import argparse
import datetime
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402

RID_RE = re.compile(r"^[A-Z]+-[A-Za-z0-9]+[a-z]?(-[A-Za-z0-9._-]{1,80})?$")
BODY_MARK = L.BODY_MARK
FOOTER = "🤖 Generated with [Claude Code](https://claude.com/claude-code)"
MAX_BODY = 65536
HOME = "/home/ubuntu"   # 寫死（同 lib-hook.sh HOOK_HOME），不從 $HOME 推


PREP_PREFIX = "prep/"   # 出版準備分支（基底為出版線；REGRESS-verdict-gate 第 9 點，2026-12-23）
RELEASE_REFS = ("refs/heads/release/", "refs/remotes/origin/release/", "refs/tags/v*-rc*")


class Fail(Exception):
    pass


def release_line_commits(ctx, head):
    """head 上不在 main、但出版線（release/* 分支、v*-rc* tag）可達的 commit → list（新到舊）；沒有出版線 ref → []。
    task 分支從 main 開，main..HEAD 只該有本任務的 commit；含出版線 commit＝基底是出版線或併過出版線（REGRESS-verdict-gate 第 9 點）。
    git 失敗或逾時 → Fail（不當成空集合放行；PR-664 review 觀察）。"""
    def out(*args, **kw):
        rc, o, e = ctx.git(*args, **kw)
        if rc != 0:
            raise Fail(f"git {args[0]} 失敗（rc={rc}：{L.safe_text((e or '').strip(), 200) or '無訊息'}），無法核對出版線 commit；為安全起見不開 task PR，稍後重跑")
        return o.split()
    refs = out("for-each-ref", "--format=%(refname)", *RELEASE_REFS)
    if not refs:
        return []
    mine = out("rev-list", head, "^main")
    if not mine:
        return []
    line = set(out("rev-list", "--stdin", input="\n".join([*refs, "^main"]) + "\n"))
    return [c for c in mine if c in line]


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


def records_of(ctx, branch):
    """同分支的 task_pr.py PR 紀錄（含 BODY_MARK 且「**分支：**」欄＝branch）。"""
    out = []
    for p in sorted(ctx.handoff.glob("*-merge-platform.md")):
        try:
            text = p.read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        m = L.RECORD_BRANCH_RE.search(text)
        if BODY_MARK in text and m and m.group(1) == branch:
            out.append(p)
    return out


def body_file_ok(path, wt):
    """--body-file 的位置限制（2026-12-10 A3）→ 錯誤訊息或 ""。"""
    rp = os.path.realpath(path)
    if rp == f"{HOME}/.config" or rp.startswith(f"{HOME}/.config/"):
        return f"--body-file 不得指向 ~/.config（{rp}）"
    roots = [os.path.realpath(wt)] if wt else []
    roots.append(f"/tmp/claude-{os.getuid()}")
    if any(rp == r or rp.startswith(r + "/") for r in roots):
        return ""
    return f"--body-file 只接受 -（stdin）或目前 worktree／/tmp/claude-{os.getuid()}/ 內的檔案：{rp}"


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


def wait_closed(ctx, n):
    """舊 PR #n 變 CLOSED（或 MERGED）→ ""；逾時 → 最後看到的狀態。"""
    end = time.time() + int(os.environ.get("TASKPR_CLOSE_WAIT") or 60)
    st = "?"
    while True:
        rc, o, _ = L.run(["gh", "pr", "view", str(n), "--json", "state", "-q", ".state"], timeout=60, cwd=str(ctx.root))
        st = o.strip() if rc == 0 else st
        if st in ("CLOSED", "MERGED"):
            return ""
        if time.time() >= end:
            return st
        time.sleep(3)


def open_pr(ctx, rid, branch=None, title=None, body=None, cwd=None):
    """開或更新 task PR，寫 PR 紀錄 → 最後一行（TASKPR OPEN …）；失敗 → Fail。
    branch：只給內部呼叫端（migrate_merge_tickets.py --apply）；CLI 一律取目前目錄的分支。"""
    if not (RID_RE.match(rid or "") or L.is_fix_branch(rid)):
        raise Fail(f"ID 須為 <TaskID>、<TaskID>-<分支其餘部分> 或出版線修正分支名：{L.safe_text(rid, 80) or '（空）'}")
    if not branch:
        rc, o, _ = L.run(["git", "-C", str(cwd or os.getcwd()), "branch", "--show-current"], timeout=30)
        branch = o.strip() if rc == 0 else ""
    if branch.startswith(PREP_PREFIX):
        raise Fail(f"分支 {L.safe_text(branch, 100)} 是出版準備分支（prep/*，基底為出版線）：不開 task PR，開了會把出版線內容帶進 main；"
                   "依派工單走出版線流程（backport-register.sh／release 修正分支），要進 main 的改動另從 main 開 <TaskID>-… 分支")
    if not (branch == rid or branch.startswith(rid + "-")):
        raise Fail(f"目前分支 {L.safe_text(branch, 100) or '（空）'} 不是 {rid} 或 {rid}-…（請在該任務的 worktree 內執行）")
    if not L.is_change_branch(branch):
        raise Fail(f"分支 {branch} 不能開 task PR（<TaskID>-… 或出版線修正分支；*-swe-ommd 試跑、*-backport-v… 不收）")
    label = L.task_id(branch) if L.is_task_branch(branch) else branch
    rc, head, _ = ctx.git("rev-parse", "-q", "--verify", f"refs/heads/{branch}^{{commit}}")
    head = head.strip()
    if rc or not head:
        raise Fail(f"沒有本機分支 {branch}")
    if int(ctx.git("rev-list", "--count", f"main..{head}")[1].strip() or 0) == 0:
        raise Fail(f"{branch} 沒有 main 以外的 commit")
    rel = release_line_commits(ctx, head) if L.is_task_branch(branch) else []
    if rel:
        raise Fail(f"{branch} 的 main..HEAD 含 {len(rel)} 個出版線 commit（release/* 或 v*-rc* tag 可達、不在 main，例 {rel[0][:12]}）："
                   "task PR 會把出版線內容帶進 main；請從 main 重開分支、只 cherry-pick 本任務的 commit 後重跑（出版線修正走 RELEASE-v… 修正分支）")
    wt = L.worktree_of(ctx, branch)
    if wt:
        rc, o, _ = L.run(["git", "-C", wt, "status", "--porcelain", "-uno"], timeout=60)
        if rc == 0 and o.strip():
            raise Fail(f"{wt} 有未 commit 的改動（{' '.join(o.split())[:120]}）：先 commit 再開 PR")
    rec = record_path(ctx, rid)
    old_title, old_body = read_record(rec)
    title = (title if title is not None else old_title or "").strip()
    body = body if body is not None else old_body
    vf = ctx.handoff / f"{rid}-verify-fail.md"
    # 同 head 重推：只有 merge-guard FAIL 可以只改說明放行（補「**大量刪除：** <理由>」等，merge-guard 依說明重驗）；
    # CI／review／衝突 FAIL 改說明不會改變結果（2026-12-10：PR #30／#35／#36 的修正 swe 只改標題或說明重推 → 推進器判已交出關 tab，PR 卡在退回狀態）。
    try:
        vtext = vf.read_text(encoding="utf-8", errors="replace") if vf.stat().st_mtime > (rec.stat().st_mtime if rec.exists() else 0) else ""
    except OSError:
        vtext = ""
    hits = [x for x in vtext.splitlines() if f"（head {head}）" in x]
    if hits:
        same = title == (old_title or "").strip() and (body or "").rstrip("\n") == (old_body or "").rstrip("\n")
        why = vtext.rsplit(hits[-1], 1)[-1][:2000]   # 該段退回原因；只有說明能修的 merge-guard 原因才放行（2026-12-16 #184：改 handoff/ 被擋，swe 只改說明重推）
        if same or "merge-guard" not in hits[-1] or not re.search(r"大量刪除|純文件", why):
            raise Fail(f"退回檔 {vf} 針對目前的 head {head[:12]}：先修正並 commit（產生新的 head）再重推；"
                       "只有 merge-guard FAIL 可以只改 PR 說明重推（CI／review／衝突 FAIL 改標題或說明不會改變結果）；相同內容重推不會改變結果")
    if not title or "\n" in title or len(title) > 200:
        raise Fail("標題須為非空單行、最長 200 字（重推時沿用 PR 紀錄的標題；第一次須給 --title）")
    if not body or not body.strip():
        raise Fail("沒有 PR 說明（第一次須給 --body-file；重推時沿用 PR 紀錄的說明）")
    if len(body.encode("utf-8")) > MAX_BODY:
        raise Fail("PR 說明超過 64KB")
    full_title = f"[{label}] {title}"
    leaks(full_title + "\n" + body)
    if not shutil.which("gh"):
        raise Fail("沒有 gh")
    me = L.gh_login()
    prs = L.run_json(["gh", "pr", "list", "--head", branch, "--state", "open", "--json", "number,url,baseRefName,headRefName,isCrossRepository,author"],
                     timeout=60, cwd=str(ctx.root))
    if not isinstance(prs, list):
        raise Fail("gh pr list 失敗（gh 未登入？）")
    own = sorted((p for p in prs if L.own_pr(p, me)), key=lambda p: int(p.get("number", 0)))
    if own and own[0].get("baseRefName") != "main":
        raise Fail(f"既有 PR #{own[0]['number']} 的 base 不是 main：請在 GitHub 關閉後重跑")
    other = [p for p in records_of(ctx, branch) if p != rec]
    if own and other:
        raise Fail(f"分支 {branch} 已有 OPEN task PR #{own[0]['number']}（紀錄 {other[0].name}），與本次的 ID {rid} 不同：不覆寫；請以該紀錄的 ID 重推")
    pre = L.remote_head(ctx, branch)
    rc, r = push(ctx)
    if rc:
        raise Fail(f"推本機 main 失敗（{r}）：PR 以 origin/main 為基準，須先推本機 main")
    rc, r = push(ctx, "--branch", branch, "--quiet", env={"OMMD_PR_PUSH": "1"})
    if not r.startswith("PUSH OK"):
        raise Fail(f"推分支失敗：{r}")
    recreated = bool(pre) and ctx.git("merge-base", "--is-ancestor", pre, head)[0] != 0
    pr_body = body.rstrip("\n") + ("" if FOOTER in body else f"\n\n{FOOTER}") + "\n"
    if own and recreated:
        for p in own:
            st = wait_closed(ctx, p["number"])
            if st:
                raise Fail(f"遠端分支已刪除重建，舊 PR #{p['number']} 尚未關閉（state={L.safe_text(st, 20)}）：稍後重跑本腳本（不 edit 舊 PR）")
        own = []
    if own:
        n, url = str(own[0]["number"]), own[0].get("url") or ""
        rc, o, e = L.run(["gh", "pr", "edit", n, "--title", full_title, "--body-file", "-"], timeout=60, input=pr_body, cwd=str(ctx.root))
        if rc:
            raise Fail(f"gh pr edit #{n}：{L.safe_text(' '.join((o + e).split()), 300)}")
        what = "更新"
    else:
        rc, o, e = L.run(["gh", "pr", "create", "--base", "main", "--head", branch, "--title", full_title, "--body-file", "-"],
                         timeout=60, input=pr_body, cwd=str(ctx.root))
        got = L.parse_pr_url(o + e)
        if not got:
            raise Fail(f"gh pr create：{L.safe_text(' '.join((o + e).split()), 300)}")
        n, url = got
        what = "開立"
    now = datetime.datetime.now().strftime("%Y-%m-%d %H:%M:%S")
    lines = [f"**Task ID:** {rid}", f"**PR:** #{n} {url}", f"**分支：** {branch}", *([f"**Worktree:** {wt}"] if wt else []),
             f"**Head：** {head}", f"**標題：** {title}",
             f"**開立：** task_pr.py {now}（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）", "",
             BODY_MARK, body.rstrip("\n") + "\n"]
    try:
        old_text = rec.read_text(encoding="utf-8", errors="replace")
    except OSError:
        old_text = ""
    m = L.RECORD_BRANCH_RE.search(old_text)
    hold = L.hold_line(old_text) if m and m.group(1) == branch else ""
    if hold and L.hold_line(body) != hold:   # 重推保留 PM／lead 寫的「**暫緩合併：**」行（2026-12-23 PR-HOLD：只有寫入者能解除）
        lines.append(f"**暫緩合併：** {hold}\n")
    tmp = rec.with_name(rec.name + ".tmp")
    tmp.write_text("\n".join(lines), encoding="utf-8")
    tmp.replace(rec)
    ctx.log("pr", f"task_pr {what} {branch} → PR #{n}（head {head[:7]}；紀錄 {rec.name}）")
    return f"TASKPR OPEN #{n} {url} {head}"


def main(argv, stdin=None):
    ap = argparse.ArgumentParser(prog="task_pr.py")
    sub = ap.add_subparsers(dest="cmd", required=True)
    o = sub.add_parser("open")
    o.add_argument("rid")
    o.add_argument("--title")
    o.add_argument("--body-file")
    a = ap.parse_args(argv)
    try:
        try:
            ctx = L.Ctx(L.main_root(__file__))
        except ValueError as e:
            raise Fail(str(e)) from e
        body = None
        if a.body_file == "-":
            body = (stdin or sys.stdin).read()
        elif a.body_file:
            rc, top, _ = L.run(["git", "rev-parse", "--show-toplevel"], timeout=30)
            err = body_file_ok(a.body_file, top.strip() if rc == 0 else "")
            if err:
                raise Fail(err)
            body = Path(a.body_file).read_text(encoding="utf-8", errors="replace")
        line = open_pr(ctx, a.rid, None, a.title, body)
    except (Fail, OSError) as e:
        print(f"TASKPR FAIL {e}")
        return 1
    print("下一步：推進器規則 10b-pr 開 review tab 審查；merge-guard、CI、review 都通過後由 pr-merge.sh 合併（不要自行 gh）。本輪結束。")
    print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
