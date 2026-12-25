#!/usr/bin/env -S python3 -I
"""review 佇列是否在動、等 review 的 PR 排第幾（work_audit.py 規則 15 的 pr 項用；唯讀，不呼叫 gh／herdr）。

起因 2026-12-20 04:52：PR #426／#427／#428 CI 已完成、狀態純 `PR WAIT`（只差 review），推進器的單一 review tab 正依序審 #421～#425
（每張約 15 分鐘，等最久者先審），三張都還沒輪到；work_audit 以 PR 更新時間判 60 分 STALE，交 coordinator。

moving(ctx, now, pane_ok)：review 佇列最近一次動靜 (epoch, 說明)；沒有 → (0, "")。動靜來源（取最新）：
  - 開工紀錄 .review-started 的開工時間（review_start.py 寫，同 patrol.log `[review] start`）；
  - .pump/review-verdict-<n>-<head12> 的 mtime（判定成立）；
  - patrol.log 檔尾 TAIL_BYTES 內的 `[review] start …` 與 `[pump] review PR #<n> … → tab close` 行；
  - 開工紀錄的 pane 還在（pane_ok(pane) 為 True；建立中 pane 為 - 且開工 300 秒內）→ 視為現在（review tab 正在審）。
active(moving 結果, now)：動靜在 REVIEW_MAX_AGE（預設 2700 秒，同 review_stuck.py 的開工逾時；環境變數 REVIEW_MAX_AGE 可覆寫）內 → True。
ci_done(p)：gh pr list 的 statusCheckRollup（work_audit 既有的同一次 gh 呼叫多取此欄，不逐 PR 查）非空且全部跑完
  （CheckRun status=COMPLETED；StatusContext state 不是 PENDING／EXPECTED）；欄位不存在（舊快取）→ False。
position(ctx, rows, n)：(第幾位, 共幾張)：prq-scan 中純 `PR WAIT`（pr_pump.RE_WAIT）且目前 head 無判定、未被 review_stuck.gated 擋下的 PR，
  依 review_prio.order 排序（擋出版先審，其次 lead 優先清單，同級依 .pump/review-wait-<n>-<head12> 的 mtime 等最久者先審；同 pr_pump worker）；n 不在其中 → None。
"""
import os
import re
import time

import pr_lib as L
import pr_pump as P
import review_prio
import review_state as S
import review_stuck

TAIL_BYTES = 256 * 1024
LOG_RE = re.compile(r"^(\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}) (?:\[review\] start .*PR #(\d+)|\[pump\] review PR #(\d+) .*→ tab close)")


def max_age():
    try:
        return int(os.environ.get("REVIEW_MAX_AGE") or 2700)
    except ValueError:
        return 2700


def _log_tail(ctx):
    try:
        with open(ctx.log_file, "rb") as fh:
            fh.seek(0, os.SEEK_END)
            fh.seek(max(0, fh.tell() - TAIL_BYTES))
            return fh.read().decode("utf-8", errors="replace").splitlines()
    except OSError:
        return []


def moving(ctx, now, pane_ok):
    best = (0, "")
    try:
        recs = L.read_recs(ctx)
    except S.StateError:
        return now, "審查分頁狀態不可讀（視為仍在動）"   # 不明 → 不判逾時（work_audit 不升級）
    for rec in recs:
        t = rec.epoch
        if rec.pane == "-" and now - t < 300 or rec.pane != "-" and pane_ok(rec.pane):
            return now, f"review tab 正在審 PR #{rec.n}"
        best = max(best, (t, f"PR #{rec.n} review 開工"))
    for p in ctx.pump_dir.glob("review-verdict-*"):
        try:
            best = max(best, (int(p.stat().st_mtime), f"PR #{p.name.split('-')[2]} 判定"))
        except (OSError, IndexError):
            pass
    for ln in _log_tail(ctx):
        m = LOG_RE.match(ln)
        if m:
            try:
                t = int(time.mktime(time.strptime(m.group(1), "%Y-%m-%d %H:%M:%S")))
            except ValueError:
                continue
            best = max(best, (t, f"PR #{m.group(2)} review 開工" if m.group(2) else f"PR #{m.group(3)} review tab 關閉"))
    return best


def active(mv, now):
    return mv[0] > 0 and now - mv[0] < max_age()


def ci_done(p):
    roll = p.get("statusCheckRollup")
    if not isinstance(roll, list) or not roll:
        return False
    for c in roll:
        if not isinstance(c, dict):
            return False
        if c.get("__typename") == "StatusContext" or ("state" in c and "status" not in c):
            if (c.get("state") or "PENDING") in ("PENDING", "EXPECTED"):
                return False
        elif c.get("status") != "COMPLETED":
            return False
    return True


def waiting(ctx, rows, now):
    try:
        held = {(r.n, r.head) for r in L.read_recs(ctx)}
    except S.StateError:
        held = set()
    out = []
    for r in rows:
        m = P.RE_WAIT.match(r[3])
        if not m or m.group(1) != r[0]:
            continue
        n, h = r[0], m.group(2)
        if (n, h) in held or L.review_verdict(ctx, n, h) or review_stuck.gated(ctx, n, h):
            continue
        w = ctx.pump_dir / f"review-wait-{n}-{h[:12]}"
        try:
            t = w.stat().st_mtime
        except OSError:
            t = now
        out.append((t, int(n), n, r[1]))
    return [x[2] for x in review_prio.order(ctx, out, now)]


def position(ctx, rows, n, now):
    q = waiting(ctx, rows, now)
    return (q.index(n) + 1, len(q)) if n in q else None
