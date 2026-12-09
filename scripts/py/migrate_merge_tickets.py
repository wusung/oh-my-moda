#!/usr/bin/env -S python3 -I
"""積存合併單轉 task PR（PR-PER-TASK 過渡，coordinator 在使用者合併 PR-PER-TASK 後執行一次；lead 設計單 Reply「過渡方式」第 4 點）。

用法：python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/migrate_merge_tickets.py [--root R] [--dry-run | --apply]
  預設 --dry-run：只讀（git 查詢、讀檔），不推、不開 PR、不寫任何檔案，只印清單。
  --apply：對「有效」的合併單逐張呼叫 task_pr.open_pr（推本機 main、推分支、開 task PR、把 PR 紀錄寫回同一路徑——原合併單全文保留在 PR 說明與紀錄內）。
分類（依合併單 handoff/<ID>-merge-platform.md，worktree 判定同 lib-roles.sh mr_wt：**Worktree:** 欄實際存在者，否則 <ID>-* worktree，swe-ommd 排最後）：
  已有PR   ：已是 task_pr.py 寫的 PR 紀錄 → 略過
  試跑     ：分支 *-swe-ommd（成果不進系統）→ 略過
  過期     ：分支不存在，或已合入 main（main..分支 沒有 commit）→ 只列出，不刪合併單
  無法轉換 ：分支存在、未合入，但不是 <ID> 或 <ID>-… 的 task 分支（例：DEVELOP-REGRESS-*、INTEGRATE-*、名稱不合 TASK_BR_RE）→ 交 lead 裁決
  待修     ：verify-fail 比合併單新（推進器 swe-fix 處理中）→ 不轉換；修完後 swe 以 task_pr.py open 開 PR
  有效     ：分支存在、未合入 main、task 分支 → --apply 時開 task PR
  重複     ：同一分支有多張合併單（例：SA-204 與 swe-fix 的 SA-204-swe-1150）→ 以最新一張為準，其餘只列出；
             任一張的 verify-fail 比最新一張新 → 最新那張改判「待修」（避免開 PR 時改寫紀錄蓋掉待修狀態）
輸出：每張一行 `MIGRATE <分類> <ID> <分支|-> <說明>`；最後一行
  `MIGRATE DRY-RUN 有效=<n> 待修=<n> 過期=<n> 無法轉換=<n> 試跑=<n> 已有PR=<n> 重複=<n>`（exit 0）
  | `MIGRATE APPLY opened=<n> failed=<n> …`（有失敗 exit 1）| `MIGRATE ERROR <原因>`（exit 2）
"""
import argparse
import re
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402
import task_pr  # noqa: E402

CATS = ("有效", "待修", "過期", "無法轉換", "試跑", "已有PR", "重複")
LIVE = ("有效", "待修", "無法轉換")   # 分支存在、未合入 main
RE_WT = re.compile(r"^\*\*Worktree(?: path)?(?:：|:)\*\*\s*`?([^`\s]+)", re.M)
RE_BRANCH = re.compile(r"(?:分支|[Bb]ranch)[^\n`]*?`?([A-Z][A-Za-z0-9._-]*-[0-9][A-Za-z0-9._-]*)`?")
RE_HEADING = re.compile(r"^#+\s+(.+)$", re.M)


def worktrees(ctx):
    res, w = [], None
    for line in ctx.git("worktree", "list", "--porcelain")[1].splitlines():
        if line.startswith("worktree "):
            w = line[len("worktree "):]
            res.append([w, ""])
        elif line.startswith("branch refs/heads/") and res:
            res[-1][1] = line[len("branch refs/heads/"):]
    return res


def mr_wt(text, rid, wts):
    paths = [w for w, _ in wts]
    m = RE_WT.search(text)
    if m:
        w = m.group(1).rstrip("/")
        w = w[:-len("/oh-my-moda")] if w.endswith("/oh-my-moda") else w
        if w in paths:
            return w
    cand = [w for w in paths if re.search(rf"/{re.escape(rid)}-[^/]+$", w)]
    cand.sort(key=lambda w: w.endswith("-swe-ommd"))
    return cand[0] if cand else ""


def branch_of(ctx, text, rid, wt, wts):
    if wt:
        return next((b for w, b in wts if w == wt), "")
    for m in RE_BRANCH.finditer(text):
        b = m.group(1)
        if (b == rid or b.startswith(rid + "-")) and ctx.git("rev-parse", "-q", "--verify", f"refs/heads/{b}")[0] == 0:
            return b
    refs = ctx.git("for-each-ref", "--format=%(refname:short)", f"refs/heads/{rid}-*")[1].split()
    real = [r for r in refs if not r.endswith("-swe-ommd")]
    if len(real) == 1:
        return real[0]
    return refs[0] if refs and not real else ""   # 只有試跑分支 → 交給呼叫端判「試跑」


def classify(ctx, mr, wts):
    """→ (分類, ID, 分支, 說明)"""
    rid = mr.name[:-len("-merge-platform.md")]
    text = mr.read_text(encoding="utf-8", errors="replace")
    if task_pr.BODY_MARK in text:
        return "已有PR", rid, "-", "已是 task_pr.py 的 PR 紀錄"
    wt = mr_wt(text, rid, wts)
    br = branch_of(ctx, text, rid, wt, wts)
    if br.endswith("-swe-ommd"):
        return "試跑", rid, br, "swe-ommd 試跑（成果不進系統）"
    if not br or ctx.git("rev-parse", "-q", "--verify", f"refs/heads/{br}")[0]:
        return "過期", rid, br or "-", f"分支不存在（worktree：{wt or '無'}）"
    ahead = int(ctx.git("rev-list", "--count", f"main..refs/heads/{br}")[1].strip() or 0)
    if ahead == 0:
        return "過期", rid, br, "已合入 main（main..分支 沒有 commit）"
    if not ((br == rid or br.startswith(rid + "-")) and L.is_task_branch(br)):
        return "無法轉換", rid, br, f"未合入（{ahead} 個 commit），但不是 {rid}／{rid}-… 的 task 分支：交 lead 裁決"
    vf = ctx.handoff / f"{rid}-verify-fail.md"
    if vf.exists() and vf.stat().st_mtime > mr.stat().st_mtime:
        return "待修", rid, br, f"verify-fail 比合併單新（{ahead} 個 commit）：swe 修完後以 task_pr.py open {rid} 開 PR"
    return "有效", rid, br, f"{ahead} 個 commit，worktree {wt or '無'} → 開 task PR"


def dedupe(ctx, rows):
    """同一分支的多張「分支存在、未合入」合併單：最新一張為準（任一張的 verify-fail 比它新 → 待修），其餘改判「重複」。"""
    def mt(p):
        try:
            return p.stat().st_mtime
        except OSError:
            return 0.0
    groups = {}
    for i, (cat, rid, br, _) in enumerate(rows):
        if cat in LIVE:
            groups.setdefault(br, []).append(i)
    rows = list(rows)
    for br, idx in groups.items():
        if len(idx) < 2:
            continue
        idx.sort(key=lambda i: mt(ctx.handoff / f"{rows[i][1]}-merge-platform.md"), reverse=True)
        top = idx[0]
        newest = mt(ctx.handoff / f"{rows[top][1]}-merge-platform.md")
        if rows[top][0] == "有效" and any(mt(ctx.handoff / f"{rows[i][1]}-verify-fail.md") > newest for i in idx):
            rows[top] = ("待修", rows[top][1], br, "同分支另一張合併單的 verify-fail 比最新合併單新：swe 修完後以 task_pr.py open 開 PR")
        for i in idx[1:]:
            rows[i] = ("重複", rows[i][1], br, f"同分支 {br} 另有較新的合併單 {rows[top][1]}（以它為準，本張只列出、不刪）")
    return rows


def pr_body(ctx, mr, br):
    text = mr.read_text(encoding="utf-8", errors="replace")[:48000]
    stat = ctx.git("diff", "--stat=120", f"main...refs/heads/{br}")[1][:12000]
    return "\n".join([f"（PR-PER-TASK 積存合併單轉換：原合併單 {mr}，全文如下；未經 platform 批次）", "", text.rstrip("\n"), "",
                      "## 變更摘要（git diff --stat main...分支）", "```", stat.rstrip("\n"), "```", ""])


def title_of(mr, rid):
    m = RE_HEADING.search(mr.read_text(encoding="utf-8", errors="replace"))
    t = (m.group(1).strip() if m else "") or f"{rid}（積存合併單轉換）"
    return t[:150]


def main(argv, out=sys.stdout):
    ap = argparse.ArgumentParser(prog="migrate_merge_tickets.py")
    ap.add_argument("--root")
    g = ap.add_mutually_exclusive_group()
    g.add_argument("--dry-run", action="store_true")
    g.add_argument("--apply", action="store_true")
    a = ap.parse_args(argv)
    try:
        ctx = L.Ctx(a.root or task_pr.main_root(Path(__file__).resolve().parent))
    except task_pr.Fail as e:
        print(f"MIGRATE ERROR {e}", file=out)
        return 2
    if not ctx.handoff.is_dir():
        print(f"MIGRATE ERROR 沒有 {ctx.handoff}", file=out)
        return 2
    wts = worktrees(ctx)
    rows = dedupe(ctx, [classify(ctx, mr, wts) for mr in sorted(ctx.handoff.glob("*-merge-platform.md"))])
    count = {c: 0 for c in CATS}
    for cat, rid, br, why in rows:
        count[cat] += 1
        print(f"MIGRATE {cat} {rid} {br} {why}", file=out)
    summary = " ".join(f"{c}={count[c]}" for c in CATS)
    if not a.apply:
        print(f"MIGRATE DRY-RUN {summary}", file=out)
        return 0
    opened = failed = 0
    for cat, rid, br, _ in rows:
        if cat != "有效":
            continue
        mr = ctx.handoff / f"{rid}-merge-platform.md"
        try:
            line = task_pr.open_pr(ctx, rid, br, title_of(mr, rid), pr_body(ctx, mr, br))
            opened += 1
            print(f"MIGRATE OPENED {rid} {line}", file=out)
        except (task_pr.Fail, OSError) as e:
            failed += 1
            print(f"MIGRATE FAILED {rid} {e}", file=out)
    print(f"MIGRATE APPLY opened={opened} failed={failed} {summary}", file=out)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
