#!/usr/bin/env -S python3 -I
"""待正式線套用後內容與基底 rc 相同 → 不出 rc（RELEASE-empty-rc，2026-12-23）。

起因：v0.8.0 的修正先 backport 進 rc.17，再以 RELEASE-v0.8.0-* PR 送 main；合入後 release.sh 又 cherry-pick
回本線（空 commit），出了一版 tree 與 rc.17 完全相同的 rc.18，回歸與驗收判定全部要重來。

用法（release.sh 一行呼叫）：
  rc_same_tree.py absorb --wt <出版 worktree> --base <基底 rc commit> --tag <基底 rc tag> --mani <合併清單目錄> --ledger <登記檔>
      stdin：「m <main 合併> <承載 commit>」（套用後的合併清單 NEWM）與「p <PICKS 項>」（merge … 或 branch <分支> <鍵> <head> …）。
      worktree HEAD 的 tree ＝ 基底的 tree（且 HEAD ≠ 基底）→ 改寫 <mani>/<tag>.txt 為套用後的合併清單（承載 commit 不在基底歷史裡的
      ——這輪 cherry-pick／合併產生、即將丟棄的 commit——改記為基底 commit：內容已含在該 rc），採用的 backport 分支
      記「<基底> <分支> <head>」到登記檔；印一行說明，exit 0。tree 不同 → exit 1（照常出 rc）；錯誤 → exit 2（照常出 rc）。
  rc_same_tree.py absorbed --root <repo> --ledger <登記檔> --base <本線基底 commit> --head <backport head>
      登記檔有該 head、且登記時的基底是目前基底（或其祖先）→ exit 0（release.sh 不再合併該 backport）；否則 exit 1。
"""
import argparse
import os
import subprocess
import sys
import tempfile


def git(repo, *args, check=True):
    p = subprocess.run(["git", "-C", repo, *args], capture_output=True, text=True, timeout=120, check=False)
    if check and p.returncode != 0:
        raise RuntimeError(f"git {' '.join(args[:2])}：{p.stderr.strip()[:200]}")
    return p


def parse_stdin(text):
    newm, branches, n = {}, [], 0
    for ln in text.splitlines():
        f = ln.split()
        if len(f) >= 3 and f[0] == "m":
            newm[f[1]] = f[2]
        elif len(f) >= 2 and f[0] == "p":
            n += 1
            if f[1] == "branch" and len(f) >= 5:
                branches.append((f[2], f[4]))
    return newm, branches, n


def write_atomic(path, text):
    d = os.path.dirname(path)
    os.makedirs(d, exist_ok=True)
    fd, tmp = tempfile.mkstemp(dir=d, prefix=".tmp-")
    with os.fdopen(fd, "w", encoding="utf-8") as fh:
        fh.write(text)
    os.replace(tmp, path)


def absorb(a, stdin_text):
    head = git(a.wt, "rev-parse", "HEAD").stdout.strip()
    if head == a.base:
        return 1, ""
    t_head = git(a.wt, "rev-parse", "HEAD^{tree}").stdout.strip()
    t_base = git(a.wt, "rev-parse", f"{a.base}^{{tree}}").stdout.strip()
    if not t_head or t_head != t_base:
        return 1, ""
    newm, branches, n = parse_stdin(stdin_text)
    fresh = set(git(a.wt, "rev-list", f"{a.base}..{head}").stdout.split())
    added = []
    old = {}
    mf = os.path.join(a.mani, f"{a.tag}.txt")
    try:
        with open(mf, encoding="utf-8") as fh:
            for ln in fh:
                f = ln.split()
                if len(f) >= 2:
                    old[f[0]] = f[1]
    except OSError:
        pass
    out = {}
    for c, car in newm.items():
        out[c] = a.base if car in fresh else car
        if c not in old:
            added.append(c)
    write_atomic(mf, "".join(f"{c} {out[c]}\n" for c in sorted(out)))
    if branches:
        os.makedirs(os.path.dirname(a.ledger) or ".", exist_ok=True)
        with open(a.ledger, "a", encoding="utf-8") as fh:
            for br, h in branches:
                fh.write(f"{a.base} {br} {h}\n")
    what = []
    if added:
        what.append("合併 " + " ".join(c[:7] for c in sorted(added)))
    if branches:
        what.append("backport " + " ".join(br for br, _ in branches))
    msg = (f"內容相同，不出 rc（套用 {n} 項後 tree 與 {a.tag} 相同；不推、不打 tag，分支留在 {a.tag}；"
           f"記為已含在 {a.tag}：{'、'.join(what) or '無新增合併'}）")
    return 0, msg


def absorbed(a):
    try:
        with open(a.ledger, encoding="utf-8") as fh:
            rows = [ln.split() for ln in fh]
    except OSError:
        return 1
    for r in rows:
        if len(r) >= 3 and r[2] == a.head:
            if r[0] == a.base or git(a.root, "merge-base", "--is-ancestor", r[0], a.base, check=False).returncode == 0:
                return 0
    return 1


def main(argv):
    ap = argparse.ArgumentParser(prog="rc_same_tree.py")
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("absorb")
    for k in ("--wt", "--base", "--tag", "--mani", "--ledger"):
        p.add_argument(k, required=True)
    q = sub.add_parser("absorbed")
    for k in ("--root", "--ledger", "--base", "--head"):
        q.add_argument(k, required=True)
    a = ap.parse_args(argv)
    try:
        if a.cmd == "absorbed":
            return absorbed(a)
        text = sys.stdin.read()   # 先讀完 stdin：tree 不同時提早結束也不讓上游 SIGPIPE
        rc, msg = absorb(a, text)
    except (RuntimeError, OSError, subprocess.TimeoutExpired) as e:
        print(f"rc_same_tree：{e}", file=sys.stderr)
        return 2
    if msg:
        print(msg)
    return rc


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
