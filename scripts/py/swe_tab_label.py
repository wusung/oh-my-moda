#!/usr/bin/env -S python3 -I
"""直接 `herdr tab create --label (rel-)swe-<n>` 的編號撞號檢查（herdr-prompt-guard.sh 一行呼叫）。

起因：2026-12-19 02:31 triage 手動開 tab `swe-20261768` 派 SA-093-backport-v0.7.0-rel-swe-20261668，
該編號已屬 SA-089（swe-redo-start.sh 02:29 開的 tab 與分支 SA-089-swe-20261768）→ 兩個 tab 同名、
派工單 label 對不上 tab，work_audit 判 ORPHAN；更早 swe-20261648 同樣撞號。腳本（swe-fix-start.sh、
swe-redo-start.sh）以 lib-roles.sh next_n 取號、不經 hook，只有角色在 Bash 自己下 herdr 才會檢查。

擋（編號 n 以 `(rel-)?swe-<n>` 比對，rel-swe-n 與 swe-n 視為同一號）：
  1. 已有開著的 tab 用同一號。
  2. 已有分支（本機或 origin）以 `-(rel-)?swe-<n>` 結尾，且 --cwd 不在該分支的 worktree 內
     （lead 照 lifecycle.md §1 先建 worktree `<TaskID>-swe-<n>` 再以 --cwd 指向它開 tab → 放行）。
不擋：其他 label（swe-ommd、常駐角色由 hook 既有規則處理）、編號未被使用。

用法：python3 -I swe_tab_label.py --root <repo 根> <label> [<cwd>]   （stdin：`herdr tab list` 的 JSON，可空）
結果：放行 → 不印、exit 0；擋下 → stdout 一行理由、exit 1；參數錯誤 exit 2。
"""
import argparse
import json
import os
import re
import subprocess
import sys

LABEL = re.compile(r"^(?:rel-)?swe-(\d+)$")
BRANCH = re.compile(r"(?:^|[-/])(?:rel-)?swe-(\d+)$")
HOW = ("swe 編號一律由腳本取號：修正單 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-fix-start.sh <TaskID> [--rel]`、"
       "Redo `swe-redo-start.sh`；新任務／backport 以 lib-roles.sh `next_n swe` 取新號，先建 worktree 再以 --cwd 指向它開 tab，"
       "派工單檔名與 To 的 label 須和 tab label 相同（skill reference/guards.md herdr-prompt-guard）。")


def num(label):
    m = LABEL.match(label or "")
    return m.group(1) if m else None


def open_tabs(text):
    try:
        tabs = json.loads(text)["result"]["tabs"]
    except (ValueError, KeyError, TypeError):
        return []
    return [t.get("label", "") for t in tabs if isinstance(t, dict)]


def git(root, *a):
    r = subprocess.run(["git", "-C", root, *a], capture_output=True, text=True, timeout=30)
    return r.stdout.splitlines() if r.returncode == 0 else []


def branches(root):
    out = set()
    for b in git(root, "for-each-ref", "--format=%(refname:short)", "refs/heads", "refs/remotes/origin"):
        out.add(b[len("origin/"):] if b.startswith("origin/") else b)
    out.discard("HEAD")
    return sorted(out)


def worktrees(root):
    wt, path = {}, None
    for line in git(root, "worktree", "list", "--porcelain"):
        if line.startswith("worktree "):
            path = line[len("worktree "):]
        elif line.startswith("branch refs/heads/") and path:
            wt[line[len("branch refs/heads/"):]] = path
    return wt


def inside(cwd, top):
    c, t = os.path.realpath(cwd), os.path.realpath(top)
    return c == t or c.startswith(t.rstrip("/") + "/")


def check(label, cwd, tabs, brs, wts):
    """回傳擋下理由；None＝放行。"""
    n = num(label)
    if n is None:
        return None
    same = [t for t in tabs if num(t) == n]
    if same:
        return f"已攔截：tab label {label} 的編號 {n} 已被開著的 tab「{same[0]}」使用（撞號會讓派工單與 tab 對不上、推進器判 ORPHAN）。{HOW}"
    used = [b for b in brs if (m := BRANCH.search(b)) and m.group(1) == n]
    if not used:
        return None
    if cwd and any(b in wts and inside(cwd, wts[b]) for b in used):
        return None
    where = f"（--cwd {cwd} 不在該分支的 worktree 內）" if cwd else "（未指定 --cwd 指向該分支的 worktree）"
    return f"已攔截：tab label {label} 的編號 {n} 已被分支 {used[0]} 使用{where}。{HOW}"


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", required=True)
    ap.add_argument("label")
    ap.add_argument("cwd", nargs="?", default="")
    a = ap.parse_args(argv)
    if num(a.label) is None:
        return 0
    cwd = os.path.abspath(os.path.expanduser(a.cwd)) if a.cwd else ""
    reason = check(a.label, cwd, open_tabs(sys.stdin.read()), branches(a.root), worktrees(a.root))
    if reason:
        print(reason)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
