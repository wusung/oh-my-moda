#!/usr/bin/env -S python3 -I
"""推進器規則 3e：出版阻斷修正單是否已由 task PR 接手（lib-roles.sh blk_closed 一行呼叫；2026-12-20 D-056 事件）。

背景：handoff/D-056-swe-20261928.md（Task ID D-056、分支 D-056-swe-20261928）的 swe 已完成，task_pr.py 以 Task ID 寫 PR 紀錄
handoff/D-056-merge-platform.md（**分支：** D-056-swe-20261928、**Head：** 76ff50c10…），PR #468 CI 綠燈在 review 佇列。
blk_closed 只查「<自己的 ID>-merge-platform.md」＝D-056-swe-20261928-merge-platform.md（不存在），swe tab 交件後已關，
規則 3e 判「閒置 82 分鐘、沒有 swe 在做」，催 lead／triage 3 次並【上報使用者】。

用法：
  blocker_taskpr.py --root <repo> done <交接單> <建立 epoch>
      交接單的 Task ID（**Task ID:** 欄；沒有則檔名去掉 -swe-<n>，同 lib-roles.sh blk_tid）有 PR 紀錄
      <TaskID>-merge-platform*.md（交接單同目錄或其 archive/），且紀錄屬於本單的分支／worktree → 印理由、exit 0（已結）；否則 exit 1。
      屬於本單＝其一：
      ① 紀錄的 **分支：** 或 **Worktree:** 指向本單的分支／worktree（swe_facts.record_points_to）；
      ② 紀錄的 **Head：** 可由本單的分支（本機分支存在）到達，且不是本單建立前 main 已有的 commit（排除他人早已合入的舊 PR）。
      本單的分支：**分支：**／**Branch:** 欄、「（分支 X」字樣、**Worktree:** 路徑的目錄名、檔名主幹；worktree：**Worktree:** 欄。
      他分支的同 Task ID 紀錄不算（仍閒置）。
"""
import argparse
import glob
import os
import re
import subprocess
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import swe_facts as SF  # noqa: E402

ID_RE = re.compile(r"^[A-Za-z0-9._-]{1,64}$")
TID_RE = re.compile(r"(?m)^\*\*Task ID(?::|：)\*\*\s*([^\s*（(，,]+)")   # 同 blk_tid
BR_FIELD_RE = re.compile(r"(?m)^\s*(?:[-*]\s*)?\*\*(?:Branch|分支)(?::|：)\*\*\s*`?([A-Za-z0-9][A-Za-z0-9._/-]*)")
BR_TEXT_RE = re.compile(r"[（(]\s*(?:分支|branch)\s*`?([A-Za-z0-9][A-Za-z0-9._/-]*)", re.I)
WT_RE = re.compile(r"(?m)^\*\*Worktree(?: path)?(?::|：)\*\*\s*`?([^`\s（(]+)")


def git(root, *args):
    r = subprocess.run(["git", "-C", root, *args], stdin=subprocess.DEVNULL, capture_output=True, text=True)
    return r.returncode, r.stdout.strip()


def norm_wt(w):
    w = w.rstrip("/")
    return w[: -len("/oh-my-moda")] if w.endswith("/oh-my-moda") else w


def task_id(path, text):
    m = TID_RE.search(text)
    t = m.group(1) if m else re.sub(r"-swe-[0-9].*$", "", Path(path).stem)
    return t if ID_RE.match(t) else ""


def ticket_refs(path, text):
    """→ (分支候選集合, worktree 或 "")"""
    brs = set(BR_FIELD_RE.findall(text)) | set(BR_TEXT_RE.findall(text))
    m = WT_RE.search(text)
    wt = norm_wt(m.group(1)) if m else ""
    if wt:
        brs.add(os.path.basename(wt))
    stem = Path(path).stem
    if ID_RE.match(stem):
        brs.add(stem)
    return {b for b in brs if b}, wt


def records(path, tid):
    d = os.path.dirname(os.path.abspath(path))
    out = []
    for sub in (d, os.path.join(d, "archive")):
        out += sorted(glob.glob(os.path.join(glob.escape(sub), glob.escape(tid) + "-merge-platform*.md")))
    return out


def head_owned(root, head, brs, since):
    if not head:
        return ""
    old = ""
    if since > 0:
        _, old = git(root, "rev-list", "-1", "--first-parent", f"--before={since}", "main")
    if old and git(root, "merge-base", "--is-ancestor", head, old)[0] == 0:
        return ""   # 本單建立前 main 已有：他人早已合入的舊 PR
    for b in sorted(brs):
        if git(root, "rev-parse", "-q", "--verify", f"refs/heads/{b}")[0] != 0:
            continue
        if git(root, "merge-base", "--is-ancestor", head, f"refs/heads/{b}")[0] == 0:
            return b
    return ""


def done(root, path, since):
    text = SF.read(path)
    if not text:
        return None
    tid = task_id(path, text)
    if not tid:
        return None
    brs, wt = ticket_refs(path, text)
    for rec in records(path, tid):
        for b in sorted(brs) or [""]:
            if SF.record_points_to(rec, wt, b):
                return f"PR 紀錄 {rec} 屬本單（分支 {b or '-'}／worktree {wt or '-'}）"
        b = head_owned(root, SF.record_head(rec), brs, since)
        if b:
            return f"PR 紀錄 {rec} 的 Head 在本單分支 {b} 上"
    return None


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", default=".")
    sub = ap.add_subparsers(dest="cmd", required=True)
    d = sub.add_parser("done")
    d.add_argument("ticket")
    d.add_argument("created", type=int)
    a = ap.parse_args(argv)
    why = done(a.root, a.ticket, a.created)
    if why:
        print(why)
        return 0
    return 1


if __name__ == "__main__":
    sys.exit(main())
