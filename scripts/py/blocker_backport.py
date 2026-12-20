#!/usr/bin/env -S python3 -I
"""推進器規則 3e：backport 出版阻斷修正單是否已結（lib-roles.sh blk_closed 一行呼叫；2026-12-18 SA-070 事件）。

背景：handoff/SA-070-backport-v0.7.0-swe-20261605.md 的 swe 已完成、分支 SA-070-backport-v0.7.0 已
`backport-register.sh --seal`（patrol.log「backport 封存 … @ c3e7d33」），同一分支也已有較新的派工單（…-swe-20261648），
規則 3e 仍判定「沒有 swe 在做」持續催 lead／triage，最後【上報使用者】；直到 Reply 補上 **Done：** 才停。

用法：
  blocker_backport.py --root <repo> [--reg <登記檔>] done <交接單> <建立 epoch>
      單（檔名與內文）提到的 backport 分支（<TaskID|sha12>-backport-v<X.Y.Z>）符合其一 → 印理由、exit 0（已結）；否則 exit 1：
      ① 提到的分支全都已封存且仍有效：登記檔（backport-register.sh 寫入；預設 $BPREG 或
         ~/.local/state/oh-my-moda/release/backports）該分支最後一筆的 head 不是「-」，且分支目前的 tip 等於該 head
         （分支已刪 → 以登記的 head 為準，同 release.sh line_state）；
      ② 任一提到的分支有較新的派工單：同目錄或 archive/ 下檔名以「<分支>-」開頭的其他 .md，建立時間晚於本單。
      建立時間＝git 首次加入 main 的 commit 時間與 mtime 取較早者（同 lib-roles.sh blk_created）。
"""
import argparse
import os
import re
import subprocess
import sys

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import task_ids  # noqa: E402  Task ID 文法正本（OMMD-UTF8-ERROR-backport-v0.8.0 等；2026-12-20）

BRANCH_RE = re.compile(rf"(?<![A-Za-z0-9_-])((?:{task_ids.GRAMMAR}|[0-9a-f]{{12}})-backport-v\d+\.\d+\.\d+)(?![0-9.])")


def git(root, *args):
    r = subprocess.run(["git", "-C", root, *args], stdin=subprocess.DEVNULL,
                       capture_output=True, text=True)
    return r.stdout.strip() if r.returncode == 0 else ""


def branches_of(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as fh:
            text = fh.read()
    except OSError:
        text = ""
    return sorted(set(BRANCH_RE.findall(os.path.basename(path) + "\n" + text)))


def default_reg():
    return os.environ.get("BPREG") or os.path.join(
        os.path.expanduser("~"), ".local/state/oh-my-moda/release/backports")


def reg_head(reg, br):
    """登記檔中該分支最後一筆的 head（未登記 → None；最後一筆是建立未封存 → "-"）。"""
    head = None
    try:
        with open(reg, encoding="utf-8", errors="replace") as fh:
            for line in fh:
                f = line.split()
                if len(f) >= 4 and f[0] == br:
                    head = f[3]
    except OSError:
        return None
    return head


def sealed(root, reg, br):
    head = reg_head(reg, br)
    if not head or head == "-":
        return False
    cur = git(root, "rev-parse", "-q", "--verify", f"refs/heads/{br}")
    if not cur:   # 封存後分支被刪：以登記的 head 為準（release.sh line_state 同）
        cur = git(root, "rev-parse", "-q", "--verify", f"{head}^{{commit}}")
    return bool(cur) and cur == head


def created(root, path):
    try:
        m = int(os.stat(path).st_mtime)
    except OSError:
        return None
    name = os.path.basename(path)
    for rel in (f"handoff/{name}", f"handoff/archive/{name}"):
        out = git(root, "log", "main", "--diff-filter=A", "--format=%ct", "--", rel).splitlines()
        if out and out[-1].isdigit():
            m = min(m, int(out[-1]))
    return m


def newer_ticket(root, path, since, br):
    d = os.path.dirname(os.path.abspath(path))
    me = os.path.basename(path)
    for sub in (d, os.path.join(d, "archive")):
        try:
            names = os.listdir(sub)
        except OSError:
            continue
        for n in sorted(names):
            if n == me or not n.endswith(".md") or not n.startswith(br + "-"):
                continue
            c = created(root, os.path.join(sub, n))
            if c is not None and c > since:
                return os.path.join(sub, n)
    return None


def done(root, reg, path, since):
    brs = branches_of(path)
    if not brs:
        return None
    if all(sealed(root, reg, b) for b in brs):
        return "backport 已封存：" + " ".join(brs)
    for b in brs:
        n = newer_ticket(root, path, since, b)
        if n:
            return f"{b} 已有較新的派工單：{n}"
    return None


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", default=".")
    ap.add_argument("--reg", default=None)
    sub = ap.add_subparsers(dest="cmd", required=True)
    d = sub.add_parser("done")
    d.add_argument("ticket")
    d.add_argument("created", type=int)
    a = ap.parse_args(argv)
    why = done(a.root, a.reg or default_reg(), a.ticket, a.created)
    if why:
        print(why)
        return 0
    return 1


if __name__ == "__main__":
    sys.exit(main())
