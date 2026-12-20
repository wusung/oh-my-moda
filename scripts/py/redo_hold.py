#!/usr/bin/env -S python3 -I
"""Redo 暫停派工標記（2026-12-20 REDO-hold-SA-058；規則正本 reference/automation.md 規則 3）。

backlog 列（任一欄，通常是 Notes）含固定標記 `[no-redo-dispatch]` → 該列維持 Redo 狀態，但推進器不自動處理：
不派 Redo 專用 dev（lib-roles.sh redo_next → swe-redo-start.sh、pump.sh 規則 3）、不推 PM 釐清／判定（規則 3）、
work_audit.py 不列為待派工或逾時。用途：PM 已裁決不再修、但需維持 Redo 到某個時點（例：v0.8.0 promote gate，PR #507）。
移除標記即恢復自動派工。

用法：
  redo_hold.py --backlog <backlog.md> held <TaskID>     exit 0＝有標記（不派）；1＝沒有
  redo_hold.py --backlog <backlog.md> filter [ID...]    印出沒有標記的 ID（空白分隔，一行）；exit 0
backlog 讀不到 → 視為沒有標記（held exit 1；filter 原樣印出）。
"""
import argparse
import re
import sys
from pathlib import Path

TOKEN = "[no-redo-dispatch]"
ID_RE = re.compile(r"[A-Za-z]+-[0-9A-Za-z-]+")


def held_ids(text):
    """backlog 原文 → 含標記的列的 ID 集合（第一欄為 ID 的表格列）。"""
    out = set()
    for ln in text.splitlines():
        if not ln.startswith("|") or TOKEN not in ln:
            continue
        cells = [c.strip() for c in ln.strip().strip("|").split("|")]
        if cells and ID_RE.fullmatch(cells[0]):
            out.add(cells[0])
    return out


def load(backlog):
    try:
        return held_ids(Path(backlog).read_text(encoding="utf-8", errors="replace"))
    except OSError:
        return set()


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("--backlog", required=True)
    sub = ap.add_subparsers(dest="cmd", required=True)
    h = sub.add_parser("held")
    h.add_argument("task_id")
    f = sub.add_parser("filter")
    f.add_argument("ids", nargs="*")
    a = ap.parse_args(argv)
    hs = load(a.backlog)
    if a.cmd == "held":
        return 0 if a.task_id in hs else 1
    print(" ".join(i for i in a.ids if i not in hs))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
