#!/usr/bin/env -S python3 -I
"""推進器規則 16：退回 PR 逾時重新裁決＋殘留遠端分支回收（使用者 2026-12-14：「要有自動機制去觸發處理。不是人工查」）。

起因（2026-12-14 chat 盤點）：
  - 帶 review-fail 的 task PR 6 張（#108 #109 #111 #113 #114 #119）開著；#108／#109 輪數上限、lead 裁決重派後等 swe 名額約 20 小時，
    work_audit.py 把「等名額」判 QUEUED，沒有逾時規則，沒人再裁決。
  - origin 殘留任務分支：pr_close.py 關 PR 不刪分支（留給 lead 裁決是否續做），GitHub 上關閉也沒有回收；
    使用者在 GitHub 合併的 pr/* 由 main_sync.py／pr-land.sh 同步路徑收尾，不經 pr-land 合併流程裡的刪分支。

用法：python3 -I scripts/py/pr_gc.py --root R pump | plan
  pump：推進器規則 16 一行呼叫。每 PR_GC_SCAN_SEC（預設 600）秒最多掃一次（.pump/pr-gc-scan）。
        (a) 退回 PR：印 TSV「key<TAB>冷卻秒<TAB>pane<TAB>訊息」給 pump.sh push（同 work_audit.py pump）。
        (b) 分支回收：每 BRANCH_GC_SEC（預設 3600）秒最多一次（.pump/branch-gc-at），實際刪遠端分支、記 patrol.log [gc]，
            只放行推進器背景程序（pr_lib.review_merge_denied）。
        (c) 同一個每小時區塊接著 disk_gc.pump（每次評估記 [gc] DISK <pct>% wt-cleanup=<觸發|none>）：有刪除、距上次 ≥ WT_CLEAN_EVERY（6 小時）
            或磁碟 ≥ DISK_CLEAN_PCT（85%）→ 背景執行 wt-cleanup.sh --apply＋wt_target_gc.py --apply（其分類與每步重查即安全判斷）；
            清理後仍 ≥ DISK_ALERT_PCT（95%）→ handoff/DISK-full-coordinator.md（詳見 disk_gc.py）。gh 失敗、(b) 被拒時 (c) 仍執行。
        (d) 同一區塊接著 tmp_gc.pump（2026-12-23 TMP-tmpfs-memory）：/tmp 第一層閒置、沒人用的 ommd-* 測試殘留刪除，閒置大檔只印 TSV 通知 coordinator（詳見 tmp_gc.py）。
        2026-12-20 根因修正：pump.sh 在 coordinator-watch.sh 的 herdr pane 內執行、繼承 HERDR_PANE_ID，review_merge_denied 拒絕 →
            (b)(c) 自 2026-12-14 起從未執行且不留 log（branch-gc-at／wt-cleanup-at 戳記不存在），根檔案系統 12-20 再度滿 100%。
            pump.sh 改以 env -u 去掉 pane 變數呼叫；被拒時記 [gc] 一行，(c) 不再受此限制。
  plan：乾跑（使用者要的實跑輸出）：印 (a) 會推的訊息、(b) 每條遠端分支的判定與 (c) 一行 DISK <pct>% wt-cleanup=<觸發|none>，不推、不刪、不寫狀態檔。

(a) 退回 PR 逾時（PR_REJECT_STALE_SEC，預設 86400）：
  對象：OPEN、own_task_pr、帶 review-fail label。正在處理（有該 Task ID 的派工／修正單 handoff/<TaskID>-(rel-)swe-N.md 且 tab swe-N 開著）→ 略過。
  最後進展＝max（handoff/<TaskID>-verify-fail.md mtime、最新派工／修正單 mtime、PR head commit 時間）。
  ≥ 1 倍門檻 → 推 lead 重新裁決（作廢以 pr_close.py 關閉，或提高優先搶佔 swe 名額）；key 含 PR 與 head，同一 head 只推一次（冷卻 ONCE）。
  ≥ 2 倍門檻 → 另推 coordinator【上報使用者】（同一 head 一次）。有新 head／新派工單即重算。
(b) 遠端分支（git ls-remote origin）逐條判定：
  KEEP   main、release/*、hotfix/*、batch-*、tag 以外的非變更分支（is_change_branch 不成立：含 *-backport-v*、*-swe-ommd）；
         有 OPEN PR 以它為 head；沒有任何 PR（swe 可能還在開發）；本機 worktree 有未提交改動或有 pane 的 cwd 在其中；
         MERGED 但遠端 head 不在 origin/main（合併後又推了新 commit）；CLOSED 未滿寬限期（BRANCH_GC_GRACE，預設 86400）
         或關閉後遠端 head 有變（有人續做）。
  REPORT pr/*（coordinator 的流程 PR）已 MERGED／CLOSED：只列出，不刪（由作者 coordinator 處理）。
  DELETE MERGED 且遠端 head 在 origin/main；CLOSED 滿寬限期且遠端 head＝PR 關閉時的 head。
         以 pr_lib.delete_remote_if（gh api DELETE；刪前再比對遠端 head 未變）刪除。
最後一行：pump → 無（只印 TSV）；plan → PR-GC PLAN prstale=<n> delete=<n> keep=<n> report=<n>
"""
import argparse
import datetime
import os
import re
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import disk_gc as D  # noqa: E402
import pr_lib as L  # noqa: E402
import tmp_gc as T  # noqa: E402

ONCE = 315360000   # pump push 冷卻：實際上「同一 key 只推一次」
PROTECT_RE = re.compile(r"^(main|release/.*|hotfix/.*)$")


def env_int(k, d):
    try:
        return int(os.environ.get(k) or d)
    except ValueError:
        return d


def mtime(p):
    try:
        return Path(p).stat().st_mtime
    except OSError:
        return 0.0


def gh_prs(state):
    j = L.run_json(["gh", "pr", "list", "--state", state, "--limit", "500", "--json",
                    "number,state,headRefName,headRefOid,baseRefName,isCrossRepository,author,labels,closedAt,mergedAt"], timeout=120)
    return j if isinstance(j, list) else None


def herdr_state():
    tabs = ((L.run_json(["herdr", "tab", "list", "--workspace", L.WS]) or {}).get("result") or {}).get("tabs") or []
    panes = ((L.run_json(["herdr", "pane", "list", "--workspace", L.WS]) or {}).get("result") or {}).get("panes") or []
    labels = {t.get("label") for t in tabs if isinstance(t, dict)}
    cwds = [p.get(k) for p in panes if isinstance(p, dict) for k in ("cwd", "foreground_cwd") if p.get(k)]
    return labels, cwds


def commit_time(ctx, sha):
    rc, o, _ = ctx.git("log", "-1", "--format=%ct", sha or "", timeout=30)
    return float(o.strip()) if rc == 0 and o.strip().isdigit() else 0.0


def tickets(ctx, tid):
    return [p for p in ctx.handoff.glob(f"{tid}-*swe-*.md") if re.fullmatch(rf"{re.escape(tid)}-(rel-)?swe-[0-9]+\.md", p.name)]


def stale_rejected(ctx, prs, labels, now):
    """(a) → [(key, 冷卻, pane, 訊息)]。"""
    me, T, out = L.gh_login(), env_int("PR_REJECT_STALE_SEC", 86400), []
    for p in prs:
        if not L.own_task_pr(p, me) or "review-fail" not in {x.get("name") for x in p.get("labels") or []}:
            continue
        n, br, h = p.get("number"), p.get("headRefName") or "", (p.get("headRefOid") or "")[:12]
        tid = L.record_rid(ctx, br)
        tk = tickets(ctx, tid)
        if any(f.name[len(tid) + 1:-3] in labels for f in tk):
            continue   # 有 swe tab 正在處理
        vf = ctx.handoff / f"{tid}-verify-fail.md"
        last = max([mtime(vf), commit_time(ctx, p.get("headRefOid"))] + [mtime(f) for f in tk])
        age = now - last if last else 0
        if age < T:
            continue
        hrs = int(age // 3600)
        out.append((f"lead-prstale-{n}-{h}", ONCE, L.LEAD_PANE,
                    f"推進器（事實核對，規則 16）：task PR #{n}（{tid}，分支 {br}，head {h}）退回（review-fail）後 {hrs} 小時沒有進展"
                    f"（等 swe 名額或等裁決；退回單 {vf}）。請重新裁決，不要只排隊：(1) 作廢／排除 → python3 -I {ctx.root}/scripts/py/pr_close.py {n} --reason \"<理由>\"，"
                    f"backlog 依 roles.md lead 表改 Pending／Blocked；(2) 要做 → 提高優先（P0 搶佔 swe 名額）或立即派 swe 修。裁決寫進該任務交接單的 ## Reply。"))
        if age >= 2 * T:
            out.append((f"coord-prstale-{n}-{h}", ONCE, L.COORD_PANE,
                        f"【上報使用者】推進器（規則 16）：task PR #{n}（{tid}，head {h}）退回後 {hrs} 小時沒有進展，已推 lead 重新裁決仍未處理"
                        f"（門檻 {T // 3600} 小時×2）。請確認 lead 裁決或資源（swe 名額）。"))
    return out


def wt_busy(ctx, path, cwds):
    if not path or not Path(path).is_dir():
        return ""
    rp = str(Path(path).resolve())
    if any(str(Path(c).resolve()) == rp or str(Path(c).resolve()).startswith(rp + "/") for c in cwds):
        return "有 pane 的 cwd 在本機 worktree"
    rc, o, _ = L.run(["git", "-C", path, "status", "--porcelain", "-uno"], timeout=60)
    return "本機 worktree 有未提交改動" if rc or o.strip() else ""


def judge(ctx, b, rh, by_head, cwds, now, wts):
    """(b) 一條遠端分支 → (DELETE|KEEP|REPORT, 理由)。"""
    if PROTECT_RE.match(b) or L.BATCH_RE.match(b):
        return "KEEP", "受保護分支"
    ps = sorted(by_head.get(b, []), key=lambda p: p.get("number") or 0)
    if L.PR_RE.match(b):
        st = ps[-1].get("state") if ps else ""
        return ("REPORT", f"pr/* 已 {st}（#{ps[-1].get('number')}），由 coordinator 處理") if st in ("MERGED", "CLOSED") else ("KEEP", "pr/*")
    if not L.is_change_branch(b):
        return "KEEP", "非變更分支（backport／swe-ommd／其他）"
    if any(p.get("state") == "OPEN" for p in ps):
        return "KEEP", "有 OPEN PR"
    if not ps:
        return "KEEP", "沒有 PR（可能仍在開發）"
    busy = wt_busy(ctx, L.worktree_of(ctx, b, wts), cwds)
    if busy:
        return "KEEP", busy
    p = ps[-1]
    if p.get("state") == "MERGED":
        if ctx.git("merge-base", "--is-ancestor", rh, "origin/main")[0] == 0:
            return "DELETE", f"#{p.get('number')} 已合併、遠端 head 在 origin/main"
        return "KEEP", f"#{p.get('number')} 已合併但遠端有合併後的新 commit"
    if p.get("state") == "CLOSED":
        if (p.get("headRefOid") or "") != rh:
            return "KEEP", f"#{p.get('number')} 關閉後遠端 head 有變（有人續做）"
        ts = datetime.datetime.fromisoformat(p["closedAt"].replace("Z", "+00:00")).timestamp() if p.get("closedAt") else now
        grace = env_int("BRANCH_GC_GRACE", 86400)
        if now - ts < grace:
            return "KEEP", f"#{p.get('number')} 關閉未滿寬限期 {grace // 3600} 小時"
        return "DELETE", f"#{p.get('number')} 關閉 {int((now - ts) // 3600)} 小時、無 OPEN PR"
    return "KEEP", f"狀態 {p.get('state')}"


def branch_plan(ctx, prs, cwds, now, fetch=True):
    rc, o, _ = ctx.git("ls-remote", "--heads", "origin", timeout=60)
    if rc:
        return None
    if fetch:   # plan（乾跑）不 fetch：用本機現有的 origin/main
        ctx.git("fetch", "-q", "origin", "main", timeout=120)
    by_head, wts, res = {}, L.worktree_list(ctx), []
    for p in prs:
        if p.get("isCrossRepository") is False:
            by_head.setdefault(p.get("headRefName") or "", []).append(p)
    for line in o.splitlines():
        rh, _, ref = line.partition("\t")
        b = ref[len("refs/heads/"):] if ref.startswith("refs/heads/") else ""
        if b:
            res.append((b, rh.strip()) + judge(ctx, b, rh.strip(), by_head, cwds, now, wts))
    return res


def gc_apply(ctx, plan):
    repo, n = L.gh_repo(), 0
    for b, rh, act, why in plan:
        if act != "DELETE" or not repo:
            continue
        r = L.delete_remote_if(ctx, repo, b, lambda h, rh=rh: h == rh)
        ctx.log("gc", f"遠端分支 {b}（{rh[:8]}）{why} → {r}")
        n += r == "deleted"
    return n   # wt-cleanup.sh --apply 由 disk_gc.pump 依觸發執行


def due(ctx, name, sec, now):
    f = ctx.pump_dir / name
    if now - mtime(f) < sec:
        return False
    try:
        ctx.pump_dir.mkdir(parents=True, exist_ok=True)
        f.write_text(str(int(now)))
    except OSError:
        pass   # 磁碟滿寫不進戳記：照跑（清理正是此時需要的）
    return True


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("cmd", choices=("pump", "plan"))
    a = ap.parse_args(argv)
    ctx, now = L.Ctx(a.root), time.time()
    if a.cmd == "pump" and not due(ctx, "pr-gc-scan", env_int("PR_GC_SCAN_SEC", 600), now):
        return 0
    prs = gh_prs("all")
    if prs is None and a.cmd == "plan":
        print("PR-GC FAIL gh pr list 失敗")
        return 1
    labels, cwds = herdr_state() if prs is not None else (set(), [])
    pushes = stale_rejected(ctx, [p for p in prs if p.get("state") == "OPEN"], labels, now) if prs is not None else []
    if a.cmd == "pump":
        for k, c, pane, m in pushes:
            print(f"{k}\t{c}\t{pane}\t{L.safe_text(m, 1500)}")
        if due(ctx, "branch-gc-at", env_int("BRANCH_GC_SEC", 3600), now):
            denied, deleted = L.review_merge_denied(), 0
            if denied:   # 2026-12-20：原本整個區塊（含 disk_gc）靜默跳過，推進器在 coordinator-watch 的 pane 內執行時從未跑過
                ctx.log("gc", f"遠端分支回收略過：{denied}（推進器應以 pump.sh 去掉 herdr pane 變數呼叫）")
            elif prs is not None:
                plan = branch_plan(ctx, prs, cwds, now)
                deleted = gc_apply(ctx, plan) if plan else 0
            D.pump(ctx, deleted, now, background=True)   # 磁碟清理不涉合併權限：不受 review_merge_denied 限制
            for k, c, pane, m in T.pump(ctx, now):   # (d) /tmp 測試殘留＋大檔通知
                print(f"{k}\t{c}\t{pane}\t{L.safe_text(m, 1500)}")
        return 0
    for k, c, pane, m in pushes:
        print(f"PRSTALE {k} → {pane}：{m[:200]}")
    plan = branch_plan(ctx, prs, cwds, now, fetch=False) or []
    for b, rh, act, why in plan:
        print(f"{act} {b} {rh[:8]} {why}")
    print(D.plan_line(ctx, now))
    cnt = {x: sum(1 for p in plan if p[2] == x) for x in ("DELETE", "KEEP", "REPORT")}
    print(f"PR-GC PLAN prstale={len(pushes)} delete={cnt['DELETE']} keep={cnt['KEEP']} report={cnt['REPORT']}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
