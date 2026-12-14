#!/usr/bin/env -S python3 -I
"""backlog.md 的任務狀態解析（只用標準庫；promote_gate.py、announce.py、release_notes.py 共用）。

與 lib-release.sh task_status 同一規則：ID 欄等於 <TaskID> 的第一列，取第一個內容恰為下列狀態之一的欄位。
"""
import re

STATUSES = ("Done", "Redo", "Deployed", "Pending", "In Progress", "Pending-Impact")
PATH = "oh-my-moda/docs/requirements/backlog.md"   # 相對 repo 根（lib-roles.sh BACKLOG）
ID_RE = re.compile(r"^\|\s*([^|\s][^|]*?)\s*\|")


def row(text, task):
    """回傳該任務的第一列（沒有則 None）。"""
    for line in text.splitlines():
        m = ID_RE.match(line)
        if m and m.group(1) == task:
            return line
    return None


def row_status(line):
    if line is None:
        return None
    for cell in line.split("|")[1:-1]:
        if cell.strip() in STATUSES:
            return cell.strip()
    return None


def status(text, task):
    return row_status(row(text, task))


def statuses(text):
    """{TaskID: 狀態}（同一 ID 取第一列）。"""
    out = {}
    for line in text.splitlines():
        m = ID_RE.match(line)
        if m and m.group(1) not in out:
            out[m.group(1)] = row_status(line)
    return out
