#!/usr/bin/env -S python3 -I
"""積存合併單轉 task PR（PR-PER-TASK 過渡，coordinator 在使用者合併 PR-PER-TASK 後執行一次；lead 設計單 Reply「過渡方式」第 4 點）。

用法：python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/migrate_merge_tickets.py [--dry-run | --apply]
  根目錄＝主 tree（pr_lib.main_root：必須執行主 tree 的這一份；不收 --root；測試以環境 OMMD_TEST_ROOT 注入）。
  預設 --dry-run：只讀（git 查詢、讀檔、task_guard），不推、不開 PR、不寫任何檔案，只印清單。
  --apply：有進行中的批次（handoff/BATCH-<id>-platform.md 存在、main 沒有 docs/batches/<id>.md）→ 拒絕（MIGRATE ERROR）。
    否則對「有效」逐張呼叫 task_pr.open_pr（推本機 main、推分支、開 task PR、把 PR 紀錄寫回同一路徑），
    並把「不存在／已合入／無法轉換／待裁決」彙整成一張 lead 交接單 handoff/MIGRATE-<YYYYMMDD>-lead.md（已存在就追加一段）。
分類（依合併單 handoff/<ID>-merge-platform.md；worktree 判定同 lib-roles.sh mr_wt，分支判定 pr_lib.branch_of_rid）：
  已有PR   ：已是 task_pr.py 寫的 PR 紀錄 → 略過
  已完成   ：backlog（oh-my-moda/docs/requirements/backlog.md）的 Status 已是 Done → 不轉
  試跑     ：分支 *-swe-ommd（成果不進系統）→ 略過
  不存在   ：分支不存在 → 交 lead（彙整單）
  已合入   ：main..分支 沒有 commit → 交 lead（彙整單：確認後把合併單移 archive/）
  無法轉換 ：分支存在、未合入，但不是 <ID>／<ID>-… 的變更分支（pr_lib.is_change_branch）→ 交 lead
  待修     ：verify-fail 比合併單新（推進器 swe-fix 處理中）→ 不轉換；修完後 swe 以 task_pr.py open 開 PR
  待裁決   ：過時待 lead 裁決，不轉換（2026-12-10 B3）——分支對 main 淨只有刪除（新增 0 行、刪除 >0）；或 task_guard（說明空白：
             舊單的「**大量刪除：**」「**純文件：**」豁免一律不沿用）FAIL，例：crates 大量刪除（SA-010-swe-1081 −36062）、crates/ 外 .rs、
             程式碼任務沒有程式碼、新增 bash 邏輯；fix 分支另加範圍檢查
  有效     ：以上皆非 → --apply 時開 task PR。標題取 backlog 的任務描述（Item 欄第一句；查不到 → 「<ID>（積存合併單轉換）」）；
             說明只放腳本產生的摘要（Task ID、分支、worktree、原合併單路徑、commit 清單、diff --stat），不搬舊單全文
  重複     ：同一分支有多張合併單 → 以「已有PR」那張為準（2026-12-10 B10：重跑 --apply 不得用舊單覆寫已開的 PR），否則以最新一張為準；
             其餘只列出。任一張的 verify-fail 比最新一張新 → 最新那張改判「待修」
輸出：每張一行 `MIGRATE <分類> <ID> <分支|-> <說明>`；最後一行
  `MIGRATE DRY-RUN 有效=<n> 待修=<n> …`（exit 0）| `MIGRATE APPLY opened=<n> failed=<n> lead=<交接單|-> …`（有失敗 exit 1）| `MIGRATE ERROR <原因>`（exit 2）
"""
import argparse
import datetime
import re
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402
import pr_policy  # noqa: E402
import task_guard  # noqa: E402
import task_pr  # noqa: E402

CATS = ("有效", "待修", "待裁決", "已完成", "不存在", "已合入", "無法轉換", "試跑", "已有PR", "重複")
LIVE = ("有效", "待修", "待裁決", "無法轉換")   # 分支存在、未合入 main
TO_LEAD = ("不存在", "已合入", "無法轉換", "待裁決")
RE_WT = re.compile(r"^(?:\*\*)?Worktree(?: path)?(?:：|:)(?:\*\*)?\s*`?([^`\s]+)", re.M)   # **Worktree:** 或純文字 Worktree:（swe-redo 合併單）


def mr_wt(text, rid, wts, br=""):
    """Worktree 欄（實際存在者）→ 單上分支欄指名的本機分支（br）的 worktree → <ID>-*（swe-ommd 排最後）。
    2026-12-10：SA-200 有 4 個 worktree，單上寫 Branch: SA-200-swe-20261213，舊寫法取第一個 <ID>-* → 誤判已合入。"""
    paths = [w for w, _ in wts]
    m = RE_WT.search(text)
    if m:
        w = m.group(1).rstrip("/")
        w = w[:-len("/oh-my-moda")] if w.endswith("/oh-my-moda") else w
        if w in paths:
            return w
    if br:
        return next((w for w, b in wts if b == br), "")
    cand = [w for w in paths if re.search(rf"/{re.escape(rid)}-[^/]+$", w)]
    cand.sort(key=lambda w: w.endswith("-swe-ommd"))
    return cand[0] if cand else ""


def backlog(ctx):
    """{ID: (Status, Item)}：依表頭找 Status／Item 欄；同一 ID 取第一列。"""
    out, col = {}, None
    try:
        text = (ctx.root / ctx.rs / "docs" / "requirements" / "backlog.md").read_text(encoding="utf-8", errors="replace")
    except OSError:
        return out
    for ln in text.splitlines():
        if not ln.startswith("|"):
            continue
        cells = [c.strip() for c in ln.strip().strip("|").split("|")]
        if cells and cells[0] == "ID" and "Status" in cells:
            col = {"st": cells.index("Status"), "item": cells.index("Item") if "Item" in cells else 2}
            continue
        if col and cells and re.fullmatch(r"[A-Za-z]+-[0-9A-Za-z-]+", cells[0]) and cells[0] not in out and len(cells) > max(col.values()):
            out[cells[0]] = (cells[col["st"]], cells[col["item"]])
    return out


def backlog_id(rid, br):
    return L.task_id(br) if L.is_task_branch(br) else (L.task_id(rid + "-") or rid)


def title_from(item, rid):
    t = re.split(r"\\n|（|\(|：|:|。", item or "", maxsplit=1)[0].strip()
    return (t or f"{rid}（積存合併單轉換）")[:150]


def precheck(ctx, br):
    """→ 待裁決原因或 ""。說明一律空白（舊單豁免不沿用）。"""
    base = pr_policy.diff_base(lambda *a: ctx.git(*a)[0] == 0)
    mb = ctx.git("merge-base", base, f"refs/heads/{br}")[1].strip()
    add, dele, _ = task_guard.numstat(str(ctx.root), mb, f"refs/heads/{br}")
    if add == 0 and dele > 0:
        return f"對 main 淨只有刪除（−{dele}）：過時待 lead 裁決"
    try:
        fails, _, _ = task_guard.check(str(ctx.root), base, f"refs/heads/{br}", "", ctx.rs, fix=L.is_fix_branch(br))
    except task_guard.GuardError as e:
        return f"task_guard 無法判定：{e}"
    return f"task_guard FAIL（舊單豁免不沿用）：{L.safe_text(fails[0], 200)}——過時待 lead 裁決" if fails else ""


def classify(ctx, mr, wts, bl):
    """→ (分類, ID, 分支, 說明)"""
    rid = mr.name[:-len("-merge-platform.md")]
    text = mr.read_text(encoding="utf-8", errors="replace")
    if task_pr.BODY_MARK in text:
        m = L.RECORD_BRANCH_RE.search(text)
        return "已有PR", rid, (m.group(1) if m else "-"), "已是 task_pr.py 的 PR 紀錄"
    named = next((m.group(1) for m in L.RID_BRANCH_RE.finditer(text) if (m.group(1) == rid or m.group(1).startswith(rid + "-"))
                  and ctx.git("rev-parse", "-q", "--verify", f"refs/heads/{m.group(1)}")[0] == 0), "")
    wt = mr_wt(text, rid, wts, named)
    br = L.branch_of_rid(ctx, text, rid, wt, wts)
    st = bl.get(backlog_id(rid, br), ("", ""))[0]
    if st == "Done":
        return "已完成", rid, br or "-", "backlog 已是 Done：不轉"
    if br.endswith("-swe-ommd"):
        return "試跑", rid, br, "swe-ommd 試跑（成果不進系統）"
    if not br or ctx.git("rev-parse", "-q", "--verify", f"refs/heads/{br}")[0]:
        return "不存在", rid, br or "-", f"分支不存在（worktree：{wt or '無'}）"
    ahead = int(ctx.git("rev-list", "--count", f"main..refs/heads/{br}")[1].strip() or 0)
    if ahead == 0:
        return "已合入", rid, br, "已合入 main（main..分支 沒有 commit）"
    if not ((br == rid or br.startswith(rid + "-")) and L.is_change_branch(br)):
        return "無法轉換", rid, br, f"未合入（{ahead} 個 commit），但不是 {rid}／{rid}-… 的 task／fix 分支：交 lead 裁決"
    vf = ctx.handoff / f"{rid}-verify-fail.md"
    if vf.exists() and vf.stat().st_mtime > mr.stat().st_mtime:
        return "待修", rid, br, f"verify-fail 比合併單新（{ahead} 個 commit）：swe 修完後以 task_pr.py open {rid} 開 PR"
    why = precheck(ctx, br)
    if why:
        return "待裁決", rid, br, f"{ahead} 個 commit；{why}"
    return "有效", rid, br, f"{ahead} 個 commit，worktree {wt or '無'} → 開 task PR"


def dedupe(ctx, rows):
    """同一分支的多張單：有「已有PR」→ 以它為準（B10）；否則最新一張「分支存在、未合入」為準（任一張的 verify-fail 比它新 → 待修）。其餘改判「重複」。"""
    def mt(p):
        try:
            return p.stat().st_mtime
        except OSError:
            return 0.0
    groups = {}
    for i, (cat, _, br, _) in enumerate(rows):
        if cat in LIVE or (cat == "已有PR" and br != "-"):
            groups.setdefault(br, []).append(i)
    rows = list(rows)
    for br, idx in groups.items():
        if len(idx) < 2:
            continue
        idx.sort(key=lambda i: (rows[i][0] == "已有PR", mt(ctx.handoff / f"{rows[i][1]}-merge-platform.md")), reverse=True)
        top = idx[0]
        newest = mt(ctx.handoff / f"{rows[top][1]}-merge-platform.md")
        if rows[top][0] == "有效" and any(mt(ctx.handoff / f"{rows[i][1]}-verify-fail.md") > newest for i in idx):
            rows[top] = ("待修", rows[top][1], br, "同分支另一張合併單的 verify-fail 比最新合併單新：swe 修完後以 task_pr.py open 開 PR")
        for i in idx[1:]:
            rows[i] = ("重複", rows[i][1], br, f"同分支 {br} 以 {rows[top][1]}（{rows[top][0]}）為準，本張只列出、不刪")
    return rows


def pr_body(ctx, mr, rid, br, wt, item):
    """腳本產生的 PR 說明（B3：不搬舊單全文、不沿用舊豁免）。"""
    log = ctx.git("log", "--oneline", "--no-decorate", f"main..refs/heads/{br}")[1].splitlines()
    stat = ctx.git("diff", "--stat=120", f"main...refs/heads/{br}")[1][:12000]
    return "\n".join([f"**Task ID:** {rid}", f"**分支：** {br}", f"**Worktree:** {wt or '（無）'}",
                      f"**原合併單：** {mr}（PR-PER-TASK 積存合併單轉換；未經 platform 批次；舊單的豁免標記不沿用）",
                      f"**backlog：** {L.safe_text(item, 300) or '（查不到）'}", "",
                      "## commit（git log --oneline main..分支）", "```", *[L.safe_text(x, 200) for x in log[:50]], *(["…"] if len(log) > 50 else []), "```", "",
                      "## 變更摘要（git diff --stat main...分支）", "```", stat.rstrip("\n"), "```", ""])


def batch_in_progress(ctx):
    for f in sorted(ctx.handoff.glob("BATCH-*-platform.md")):
        bid = f.name[len("BATCH-"):-len("-platform.md")]
        if ctx.git("cat-file", "-e", f"main:docs/batches/{bid}.md")[0]:
            return f
    return None


def lead_ticket(ctx, rows):
    items = [r for r in rows if r[0] in TO_LEAD]
    if not items:
        return None
    f = ctx.handoff / f"MIGRATE-{datetime.date.today():%Y%m%d}-lead.md"
    sec = ["", f"## 積存合併單轉換：未轉換項目（{datetime.datetime.now():%Y-%m-%d %H:%M}）", "",
           "| 分類 | ID | 分支 | 說明 |", "|---|---|---|---|", *[f"| {c} | {i} | {b} | {L.safe_text(w, 200)} |" for c, i, b, w in items], ""]
    if f.exists():
        old = f.read_text(encoding="utf-8")
        hd, sep, tail = old.rpartition("\n## Reply")
        f.write_text((hd + "\n".join(sec) + sep + tail) if sep else old + "\n".join(sec), encoding="utf-8")
    else:
        f.write_text("\n".join([
            f"**Task ID:** MIGRATE-{datetime.date.today():%Y%m%d}", "**From:** migrate_merge_tickets.py --apply（coordinator 執行）", f"**To:** lead（{L.LEAD_PANE}）",
            "**Background:** PR-PER-TASK 上線後把積存合併單轉成 task PR；下列合併單沒有轉換，需要 lead 裁決。",
            "**Steps:**",
            "1. 不存在／已合入：確認任務狀態（backlog、main 上的 commit），作廢或結案就把合併單移到 handoff/archive/。",
            "2. 無法轉換：分支名不是 <ID>／<ID>-… 的 task／fix 分支 → 派 swe 改用合規分支，或作廢。",
            "3. 待裁決（過時）：分支淨只有刪除或 task_guard FAIL（舊單豁免不沿用）→ 派 swe 以 `git merge main` 更新後以 task_pr.py 開 PR，"
            "確屬本任務的大量刪除就在新 PR 說明寫「**大量刪除：** <理由>」；或作廢。",
            "4. 裁決逐項寫在 Reply，最後一行 `**裁決完成：** <日期時間>`。", *sec, "## Reply", ""]), encoding="utf-8")
    return f


def main(argv, out=sys.stdout):
    ap = argparse.ArgumentParser(prog="migrate_merge_tickets.py")
    g = ap.add_mutually_exclusive_group()
    g.add_argument("--dry-run", action="store_true")
    g.add_argument("--apply", action="store_true")
    a = ap.parse_args(argv)
    try:
        ctx = L.Ctx(L.main_root(__file__))
    except ValueError as e:
        print(f"MIGRATE ERROR {e}", file=out)
        return 2
    if not ctx.handoff.is_dir():
        print(f"MIGRATE ERROR 沒有 {ctx.handoff}", file=out)
        return 2
    if a.apply and (bf := batch_in_progress(ctx)):
        print(f"MIGRATE ERROR 有進行中的批次（{bf}）：批次結束或撤下後再 --apply", file=out)
        return 2
    wts, bl = L.worktree_list(ctx), backlog(ctx)
    rows = dedupe(ctx, [classify(ctx, mr, wts, bl) for mr in sorted(ctx.handoff.glob("*-merge-platform.md"))])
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
        item = bl.get(backlog_id(rid, br), ("", ""))[1]
        try:
            line = task_pr.open_pr(ctx, rid, br, title_from(item, rid), pr_body(ctx, mr, rid, br, L.worktree_of(ctx, br, wts), item))
            opened += 1
            print(f"MIGRATE OPENED {rid} {line}", file=out)
        except (task_pr.Fail, OSError) as e:
            failed += 1
            print(f"MIGRATE FAILED {rid} {e}", file=out)
    lf = lead_ticket(ctx, rows)
    print(f"MIGRATE APPLY opened={opened} failed={failed} lead={lf or '-'} {summary}", file=out)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
