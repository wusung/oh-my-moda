#!/usr/bin/env -S python3 -I
"""驗收回歸「不穩定」判定（REGRESS-verdict-gate 第 2 點，2026-12-23）。

起因：SA-095 在 rc.16 之前連續四份報告 FAIL、只在 rc.16 PASS 一次；regress-acceptance.sh 只比對基準那一份報告，
把時好時壞（多半依賴真實模型）的項目當成新失敗，擋住 v0.8.0 正式版。

用法：regress_flaky.py [--root R] check <TaskID> [--exclude <hash>] [--n N]
  取 main 上 oh-my-moda/docs/bootstrap/regress-<hex>.md 依最後一次 commit 時間最新的 N 份（預設 REGRESS_FLAKY_N，再預設 5；
  --exclude 的本輪 hash 不算），讀表格列 `| <TaskID> | <結果> |`：結果 FAIL／TIMEOUT 算 FAIL、PASS 算 PASS（SKIP、不在此版不算）。
  其中 FAIL 與 PASS 都有 → 印 `<TaskID> 不穩定：最近 <N> 份報告 FAIL <a>、PASS <b>`，exit 0；否則 exit 1（無輸出）。
  regress-acceptance.sh 在「上一份報告不是 FAIL」之後、基準執行檔重跑之前一行呼叫：不穩定 → 不算新失敗，報告另列「## 不穩定」。
"""
import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

BOOT = "oh-my-moda/docs/bootstrap"
RE_REP = re.compile(rf"{re.escape(BOOT)}/regress-([0-9a-f]{{7,40}})\.md")


def git(root, *args):
    p = subprocess.run(["git", "-C", str(root), *args], capture_output=True, text=True, errors="replace",
                       timeout=120, check=False)
    return p.stdout if p.returncode == 0 else ""


def recent_reports(root, n, exclude=""):
    """main 上最新 n 份回歸報告路徑（新→舊；依該檔最後一次 commit 時間）。"""
    present = set(git(root, "ls-tree", "--name-only", "main", f"{BOOT}/").split())
    seen, out = set(), []
    for ln in git(root, "log", "--format=", "--name-only", "main", "--", f"{BOOT}/").splitlines():
        m = RE_REP.fullmatch(ln.strip())
        if not m or ln in seen or ln not in present:
            continue
        seen.add(ln)
        if exclude and (m.group(1).startswith(exclude) or exclude.startswith(m.group(1))):
            continue
        out.append(ln)
        if len(out) >= n:
            break
    return out


def result_of(text, tid):
    for ln in text.splitlines():
        if ln.startswith("|"):
            cells = [c.strip() for c in ln.strip().strip("|").split("|")]
            if len(cells) >= 2 and cells[0] == tid:
                return cells[1]
    return None


def check(root, tid, exclude="", n=5):
    fails = passes = 0
    reps = recent_reports(root, n, exclude)
    for f in reps:
        r = result_of(git(root, "show", f"main:{f}"), tid)
        if r in ("FAIL", "TIMEOUT"):
            fails += 1
        elif r == "PASS":
            passes += 1
    return fails, passes, len(reps)


def main(argv=None):
    ap = argparse.ArgumentParser(prog="regress_flaky.py")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parents[2]))
    sub = ap.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("check")
    c.add_argument("tid")
    c.add_argument("--exclude", default="")
    c.add_argument("--n", type=int, default=0)
    a = ap.parse_args(argv)
    try:
        n = a.n or int(os.environ.get("REGRESS_FLAKY_N") or 5)
    except ValueError:
        n = 5
    if n <= 0:
        return 1
    f, p, k = check(Path(a.root), a.tid, a.exclude, n)
    if f and p:
        print(f"{a.tid} 不穩定：最近 {k} 份報告 FAIL {f}、PASS {p}")
        return 0
    return 1


if __name__ == "__main__":
    sys.exit(main())
