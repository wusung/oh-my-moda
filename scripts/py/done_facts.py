#!/usr/bin/env -S python3 -I
"""每日 Done 稽核（scripts/done-audit.sh）①／⑤ 的事實判定（2026-12-20 DONE-AUDIT-criteria）。

起因：lead 裁決 2026-12-20 Done 稽核 47 項（docs/coordination/done-audit-decisions-20261220.md）：
  ⑤ 只查 main 上 docs/integration/*.md，2026-12-05 起 task PR＋pr-merge.sh 不再寫 integration 檔 → 之後的任務一律 ❌（約 40 項誤報）；
  ① 只 grep commit 標題帶 ID 的 crates commit，SA-048、SA-216 程式碼進 main 的 commit 沒帶 ID → 漏抓（兩者已在 rc.6 部署紀錄內）。

PR 紀錄＝handoff/<ID>-merge-platform*.md、handoff/<ID>-*-merge-platform*.md 與 handoff/archive/ 同名檔；
  紀錄有「**Task ID:**」欄時須等於 <ID>（D-025-swe-ommd-…-merge-platform.md 屬另一個 Task ID，不算 D-025）。
  「已合入」沿用 merge_record.merged（「**已合入：**」行，或「**Head：**」已是 main 的祖先）。

用法：
  done_facts.py --root R merged <ID>   ⑤：exit 0＝已合入，印一行理由；exit 1＝否
      成立條件（任一）：PR 紀錄已合入；或 release tag（v*，rc 或正式版）含該任務——任務的 PR／批次合併、標題帶 ID 的
      crates commit（acc_stale.task_commits）或 PR 紀錄 Head 是該 tag 的祖先。
      舊流程（docs/integration 列有 ID、release 交接單已送達）仍由 done-audit.sh 判。
  done_facts.py --root R code <ID>     ①補充（done-audit.sh 先 grep 標題帶 ID 的 crates commit，找不到才呼叫）：exit 0／1
      成立條件（任一）：已合入的 PR 紀錄，其合併 commit（「**已合入：** PR #N <sha>」，或 main 上第二親代＝Head 的合併）
      對第一親代改到 crates／Cargo.*；或部署紀錄列有該 ID——~/.local/state/oh-my-moda/deployed.json 的 tasks，
      或 main 上 commit 標題「deploy: ommd @ <hash> (<ID…>)」（DEPLOYMENTS.md 的部署 commit）。
"""
import argparse
import json
import os
import re
import sys
from pathlib import Path

sys.path.append(os.path.dirname(os.path.abspath(__file__)))   # -I 不含腳本目錄
import acc_stale  # noqa: E402
import merge_record  # noqa: E402
import pr_lib as L  # noqa: E402

TASK_RE = re.compile(r"(?m)^\*\*Task ID[：:]\*\*\s*(\S+)")
MERGED_SHA_RE = re.compile(r"(?m)^\s*\*\*已合入[：:]\*\*.*?\b([0-9a-f]{7,40})\b")
DEPLOY_SUBJ_RE = re.compile(r"^deploy: ommd @ [0-9a-f]+ \((.*)\)\s*$")
STAMP = Path.home() / ".local" / "state" / "oh-my-moda" / "deployed.json"


def records(ctx, i):
    """該任務的 PR 紀錄路徑（handoff/ 先、archive/ 後）。"""
    out = []
    for d in (ctx.handoff, ctx.handoff / "archive"):
        for p in sorted(d.glob(f"{i}-*merge-platform*.md")) if d.is_dir() else []:
            m = TASK_RE.search(merge_record.read(p))
            if m is None or m.group(1) == i:
                out.append(p)
    return out


def merged_records(ctx, i):
    """→ [(紀錄, 理由)]：已合入的 PR 紀錄。"""
    out = []
    for p in records(ctx, i):
        ok, why = merge_record.merged(ctx.root, p)
        if ok:
            out.append((p, why))
    return out


def record_head(p):
    m = merge_record.HEAD_RE.search(merge_record.read(p))
    return m.group(1) if m else None


def tags_containing(ctx, c):
    rc, o, _ = ctx.git("tag", "--contains", c, "--list", "v*")
    return o.split() if rc == 0 else []


def in_tag(ctx, i):
    """release tag 含該任務 → tag 名；否則 None。"""
    cands = acc_stale.task_commits(ctx, i) + [h for h in map(record_head, records(ctx, i)) if h]
    for c in cands:
        t = tags_containing(ctx, c)
        if t:
            return sorted(t)[0]
    return None


def merged_fact(ctx, i):
    """⑤ → 理由或 None。"""
    m = merged_records(ctx, i)
    if m:
        return f"{m[0][0].name}：{m[0][1]}"
    t = in_tag(ctx, i)
    return f"release tag {t} 含該任務" if t else None


def merge_commit_of(ctx, p):
    """PR 紀錄對應的 main 合併 commit（40 位）；找不到 → None。"""
    m = MERGED_SHA_RE.search(merge_record.read(p))
    if m:
        c = acc_stale.commit_of(ctx, m.group(1))
        if c:
            return c
    h = record_head(p)
    if not h:
        return None
    rc, o, _ = ctx.git("log", "main", "--merges", "--format=%H %P")
    for ln in o.splitlines() if rc == 0 else []:
        f = ln.split()
        if len(f) >= 3 and f[2] == h:
            return f[0]
    return None


def deploy_lists(ctx, i):
    """部署紀錄列有該 ID → 來源說明；否則 None。"""
    try:
        tasks = json.loads(STAMP.read_text(encoding="utf-8")).get("tasks") or ""
    except (OSError, ValueError, AttributeError):
        tasks = ""
    if isinstance(tasks, str) and i in tasks.split():
        return "deployed.json tasks 列有此 ID"
    rc, o, _ = ctx.git("log", "main", "--format=%h %s", "--grep", "^deploy: ommd @")
    for ln in o.splitlines() if rc == 0 else []:
        h, _, s = ln.partition(" ")
        m = DEPLOY_SUBJ_RE.match(s)
        if m and i in m.group(1).split():
            return f"部署紀錄 {h}（{s.split(' (')[0]}）列有此 ID"
    return None


def code_fact(ctx, i):
    """①補充 → 理由或 None。"""
    for p, _ in merged_records(ctx, i):
        c = merge_commit_of(ctx, p)
        if c and acc_stale.touches_code(ctx, c):
            return f"{p.name} 合併 {c[:9]} 改到 crates"
    return deploy_lists(ctx, i)


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("cmd", choices=("merged", "code"))
    ap.add_argument("task_id")
    a = ap.parse_args(argv)
    ctx = L.Ctx(a.root)
    why = (merged_fact if a.cmd == "merged" else code_fact)(ctx, a.task_id)
    if why:
        print(why)
    return 0 if why else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
