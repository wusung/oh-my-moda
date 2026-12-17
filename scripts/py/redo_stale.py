#!/usr/bin/env -S python3 -I
"""Redo 開工紀錄是否已過時（lib-roles.sh redo_handled、work_audit.py 共用；2026-12-17 SA-180 PR #271 作廢後 Redo 卡住）。

用法：redo_stale.py --root <repo 根> <TaskID> <開工紀錄 $COORD/.redo-<TaskID>>
開工紀錄（swe-redo-start.sh 寫入 `date +%s`）之後，該任務的 PR 紀錄被歸檔
（`handoff/archive/<TaskID>-merge-platform*.md`；lead 裁決作廢 task PR、移入 archive）→ 上一輪 Redo 已結束，紀錄過時 → exit 0；
否則 exit 1。
歸檔時間＝max(檔案 mtime, `git log -1 --format=%ct` 最後 commit 時間)：`git mv`／rename 保留原 mtime（歸檔前最後寫入時間，
常早於開工紀錄），只看 mtime 會漏判；git 時間在 pump 規則 11 自動 commit 交接單後可靠。
開工紀錄內容不是整數時改用其 mtime。
"""
import argparse
import subprocess
import sys
from pathlib import Path


def marker_time(marker):
    p = Path(marker)
    try:
        return float(p.read_text().strip())
    except ValueError:
        return p.stat().st_mtime


def git_time(root, f):
    try:
        out = subprocess.run(["git", "-C", str(root), "log", "-1", "--format=%ct", "--", str(f)],
                             capture_output=True, text=True, timeout=30, check=False).stdout.strip()
        return float(out) if out else 0.0
    except (OSError, subprocess.TimeoutExpired, ValueError):
        return 0.0


def archived_after(root, task_id, t):
    """有任何 handoff/archive/<id>-merge-platform*.md 的歸檔時間晚於 t → True。"""
    root = Path(root)
    for f in sorted((root / "handoff" / "archive").glob(f"{task_id}-merge-platform*.md")):
        try:
            mt = f.stat().st_mtime
        except OSError:
            continue
        if max(mt, git_time(root, f)) > t:
            return True
    return False


def stale(root, task_id, marker):
    try:
        t = marker_time(marker)
    except OSError:
        return False
    return archived_after(root, task_id, t)


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("task_id")
    ap.add_argument("marker")
    a = ap.parse_args(argv)
    return 0 if stale(a.root, a.task_id, a.marker) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
