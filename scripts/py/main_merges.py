#!/usr/bin/env -S python3 -I
"""main 上的任務合併分類（lib-release.sh batch_merges 的實作；2026-12-10 由 awk 搬入，bash 端只留一行呼叫）。

任務落地方式：任務分支 --no-ff 合入 batch-<id>（「Merge branch '<分支>' into batch-…」），batch 分支再 ff 進 main 或以 PR merge commit 合入；
  或（PR-PER-TASK 2026-12-09 起）變更分支直接經 PR 合入 main：pr_merge.py 以 gh pr merge --subject「Merge pull request #<n> from <owner>/<分支>」
  合併，分支是 task 或 fix（pr_lib.is_change_branch）才算；pr/* 的 PR 合併與本機同步 commit（「Merge PR #<n> merge … into main（本機 main 同步，pr_merge.py）」）
  不算，往第二親代找。
只認 main 第一父鏈上的合併；遇到非任務的合併（pr/* PR merge、Merge main into batch、Merge GitHub main、本機同步…）才沿第二父的第一父鏈往下找。
任務分支內部的合併（Merge branch 'main' into SA-x-…）不在第一父鏈上，不算。
分類（2026-12-10 A5：與 pr_lib 的分支判定一致）：
  regress <hash>  REGRESS-<十六進位 7 位以上>-…；
  release <X.Y.Z> RELEASE-v<X.Y.Z>…；
  task <TaskID>   pr_lib.is_task_branch（不含 REGRESS-／RELEASE-v／INTEGRATE-／FIX-／DEVELOP- 開頭，即使形狀像 <TaskID>-…）；
  other <分支名>  其他（含 hash 長相不合的 REGRESS-…、DEVELOP-REGRESS-…、INTEGRATE-…）。
用法：main_merges.py --root R   每行「<合併 40 位> <分類> <鍵>」，依 hash 排序、去重（同舊 awk＋sort -u -k1,1）
"""
import re
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402

RE_PR = re.compile(r"^Merge pull request #[0-9]+ from [^ /]+/(\S+)")
RE_BATCH = re.compile(r"^Merge branch '([^']+)' into batch-")
RE_REGRESS = re.compile(r"^REGRESS-([0-9a-f]{7,})-")
RE_RELEASE = re.compile(r"^RELEASE-v([0-9]+\.[0-9]+\.[0-9]+)")


def branch_of(subject):
    """合併標題 → 任務分支（不是任務合併 → None）。"""
    m = RE_PR.match(subject)
    if m:
        return m.group(1) if L.is_change_branch(m.group(1)) else None
    m = RE_BATCH.match(subject)
    return m.group(1) if m else None


def classify(b):
    if b == "main" or b.endswith("/main"):
        return None
    m = RE_REGRESS.match(b)
    if m:
        return "regress", m.group(1)
    m = RE_RELEASE.match(b)
    if m:
        return "release", m.group(1)
    if L.is_task_branch(b):
        return "task", L.task_id(b)
    return "other", b


def merges(ctx):
    rc, out, _ = ctx.git("log", "--topo-order", "--format=%H %P%x09%s", "main", timeout=300)
    if rc:
        return []
    p1, p2, subj, tip = {}, {}, {}, None
    for line in out.splitlines():
        head, _, s = line.partition("\t")
        a = head.split()
        if not a:
            continue
        h = a[0]
        p1[h], p2[h], subj[h] = (a[1] if len(a) > 1 else ""), (a[2] if len(a) > 2 else ""), s
        tip = tip or h
    res = {}

    def cls(h):
        b = branch_of(subj.get(h, ""))
        if b is None:
            return False
        c = classify(b)
        if c is None:
            return False
        res.setdefault(h, (h, *c))
        return True

    fp, q, seen = set(), [], set()
    h = tip
    while h:
        fp.add(h)
        q.append(h)
        h = p1.get(h, "")
    i = 0
    while i < len(q):
        h = q[i]
        i += 1
        if cls(h) or not p2.get(h):
            continue
        x = p2[h]
        while x and x not in fp and x not in seen:
            seen.add(x)
            if not cls(x) and p2.get(x):
                q.append(x)
            x = p1.get(x, "")
    return [res[k] for k in sorted(res)]


def main(argv):
    if len(argv) != 2 or argv[0] != "--root":
        print("用法：main_merges.py --root <repo>", file=sys.stderr)
        return 2
    for h, c, k in merges(L.Ctx(argv[1])):
        print(h, c, k)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
