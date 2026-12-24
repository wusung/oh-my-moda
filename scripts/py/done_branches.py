#!/usr/bin/env -S python3 -I
"""每日 Done 稽核（scripts/done-audit.sh）④ 殘留分支的過濾（2026-12-23 DONE-AUDIT-release-lines）。

起因：lead 裁決 2026-12-23（docs/coordination/done-audit-decisions-20261223.md）：`<ID>-backport-v<X.Y.Z>` 分支要保留到
  該版本發正式版（release.md：backport 分支供 rc 重切、hotfix 用），D-060、D-100、D-137、SA-043、SA-110、SA-111 等被 ④ 列為殘留。

用法：<分支名，每行一個> | done_branches.py --root R
  stdin 每行一個分支；`<任何前綴>-backport-v<X.Y.Z>` 且 tag `v<X.Y.Z>`（正式版）不存在 → 不算殘留，不印；
  其餘原樣印出（正式版已發的 backport 分支照常算殘留）。exit 0。
"""
import argparse
import os
import re
import sys

sys.path.append(os.path.dirname(os.path.abspath(__file__)))   # -I 不含腳本目錄
import pr_lib as L  # noqa: E402

BACKPORT_RE = re.compile(r"-backport-v(\d+\.\d+\.\d+)$")


def released(ctx, v, cache):
    if v not in cache:
        cache[v] = ctx.git("rev-parse", "-q", "--verify", f"refs/tags/v{v}")[0] == 0
    return cache[v]


def residual(ctx, branches):
    """→ 仍算殘留的分支（保留順序）。"""
    cache, out = {}, []
    for b in branches:
        m = BACKPORT_RE.search(b)
        if m and not released(ctx, m.group(1), cache):
            continue
        out.append(b)
    return out


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    a = ap.parse_args(argv)
    for b in residual(L.Ctx(a.root), [ln.strip() for ln in sys.stdin if ln.strip()]):
        print(b)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
