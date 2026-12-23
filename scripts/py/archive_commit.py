#!/usr/bin/env python3
"""archive_commit.py — 出版 PASS 後提交 RELEASE-fail 單的歸檔搬移（release.sh 一行呼叫，RELEASE-archive-commit）。

用法：archive_commit.py --root R --ver X.Y.Z --rc <rc 版號> [--tries N] [--delay 秒]

release.sh 出版 PASS 時把 handoff/RELEASE-fail-v<ver>-rc.*-triage.md 搬到 handoff/archive/ 並追加結案行；本腳本只提交
這批單的新舊路徑（git status 有變動的 handoff/RELEASE-fail-v<ver>-rc.*-triage.md 與 handoff/archive/ 同名檔），一次 commit：
  git add -A -- <paths> → git commit --only -- <paths>。--only 以 HEAD＋這些路徑建暫存 index，
  主 tree 其他已 staged／未提交的改動不會帶入，也仍維持原本的 staged 狀態。
.git/index.lock 存在或 git 因 index.lock 失敗 → 等 --delay 秒重試，最多 --tries 次；不刪 lock 檔。
仍失敗 → 取消本次 staging（git reset -- <paths>，失敗也不管），印 FAIL 行；exit 一律 0（出版結果不受影響）。
commit 訊息比照 release.sh 既有的自動 commit（無 Co-Authored-By）。測試 scripts/tests/test_archive_commit.py。

輸出（release.sh 以 say 記進 log）：沒有要提交的路徑 → 無輸出；
  `ARCHIVE COMMIT <hash> <n> 個路徑` | `ARCHIVE COMMIT FAIL <原因>（出版不受影響）`
"""
import argparse
import os
import re
import subprocess
import time


def git(root, *args):
    return subprocess.run(["git", "-C", root, *args], capture_output=True, text=True, stdin=subprocess.DEVNULL)


def changed_paths(root, ver):
    specs = [f":(glob)handoff/RELEASE-fail-v{ver}-rc.*-triage.md",
             f":(glob)handoff/archive/RELEASE-fail-v{ver}-rc.*-triage.md"]
    r = git(root, "status", "--porcelain=v1", "-z", "-uall", "--no-renames", "--", *specs)
    if r.returncode != 0:
        raise RuntimeError(f"git status 失敗：{r.stderr.strip()[:200]}")
    return sorted({e[3:] for e in r.stdout.split("\0") if len(e) > 3})


def lock_path(root):
    r = git(root, "rev-parse", "--git-path", "index.lock")
    p = r.stdout.strip() or ".git/index.lock"
    return p if os.path.isabs(p) else os.path.join(root, p)


def try_commit(root, paths, msg):
    """回傳 (成功, 原因)；原因含 index.lock 時呼叫端重試。"""
    a = git(root, "add", "-A", "--", *paths)
    if a.returncode != 0:
        return False, "git add：" + a.stderr.strip()[:200]
    c = git(root, "commit", "-q", "--only", "-m", msg, "--", *paths)
    if c.returncode != 0:
        git(root, "reset", "-q", "--", *paths)
        return False, "git commit：" + (c.stderr.strip() or c.stdout.strip())[:200]
    return True, ""


def run(root, ver, rc, tries, delay):
    paths = changed_paths(root, ver)
    if not paths:
        return ""
    msg = f"release: v{rc} PASS，RELEASE-fail 單歸檔（{len(paths)} 個路徑）"
    lock, why = lock_path(root), ""
    for i in range(max(tries, 1)):
        if i:
            time.sleep(delay)
        if os.path.exists(lock):
            why = "index.lock 被占用"
            continue
        ok, why = try_commit(root, paths, msg)
        if ok:
            h = git(root, "rev-parse", "--short", "HEAD").stdout.strip()
            return f"ARCHIVE COMMIT {h} {len(paths)} 個路徑"
        if "index.lock" not in why:
            break
    return f"ARCHIVE COMMIT FAIL {why}（重試 {max(tries, 1)} 次；未提交：{' '.join(paths)}；出版不受影響）"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--ver", required=True)
    ap.add_argument("--rc", required=True)
    ap.add_argument("--tries", type=int, default=5)
    ap.add_argument("--delay", type=float, default=1.0)
    a = ap.parse_args()
    if not re.fullmatch(r"\d+\.\d+\.\d+", a.ver):
        print(f"ARCHIVE COMMIT FAIL 版號不合法：{a.ver[:40]}（出版不受影響）")
        return 0
    try:
        out = run(a.root, a.ver, a.rc, a.tries, a.delay)
    except Exception as e:  # noqa: BLE001 — 出版結果不受影響，只回報
        out = f"ARCHIVE COMMIT FAIL {str(e)[:200]}（出版不受影響）"
    if out:
        print(out)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
