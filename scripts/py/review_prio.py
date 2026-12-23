#!/usr/bin/env -S python3 -I
"""審查佇列優先級（推進器規則 10b-pr；REVIEW-QUEUE-throughput，2026-12-23）。

起因（2026-12-22 22:39）：PR #615（pr/backport-unseal，v0.8.0-rc.17 唯一剩下的阻擋）排在 10 張以上一般 PR 之後；
  佇列只依等待時間，沒有正式的插隊方式。

priority(ctx, br, ids) → (級, 理由)：0＝擋出版（先審）、1＝一般。擋出版其一：
  ① 出版線修正分支：pr_lib.is_fix_branch（RELEASE-v*／REGRESS-*／INTEGRATE-*／FIX-*／DEVELOP-*）；
  ② backport 分支：pr_lib.BACKPORT_RE（<ID>-backport-v<X.Y.Z>），或分支名以 / _ - 分隔的一段是 backport（例 pr/backport-unseal）；
  ③ 任務的 Task ID（pr_lib.task_rid）在 blocker_ids 裡。
blocker_ids(ctx, now)：handoff/ 頂層、mtime 在 BLOCKER_WINDOW_S（預設 604800＝7 天，同 lib-roles.sh）內、
  派給 swe／rel-swe（To／Assignee 欄，同 lib-roles.sh BLK_TO_SWE_RE）、內文符合出版阻斷字樣 BLOCKER_REF_RE（同 lib-roles.sh BLOCKER_REF_RE，規則 3e 的出版阻斷單辨識）、Reply 區沒有作廢／取消／不需修標記（VOID_RE）的單
  的「**Task ID:**」欄。swe 的「**Done」不排除（PR #657 review 2026-12-23）：派工單要求先寫 Reply 再開 PR，Done＝已交 PR、不是已合入；
  本檔只排序佇列中仍 OPEN 等審的 PR，合入／關閉的 PR 本來就不在佇列，所以只排除真正撤銷的單。不讀：PR 紀錄（*-merge-platform.md：內容來自 PR 說明，作者可自寫）、PR-*、BATCH-*。
  正式插隊方式＝派工單照規則 3e 的寫法標出版阻斷（例「出版阻斷」「擋出版」或引用 RELEASE-fail-*），不另設清單。
order(ctx, items, now)：items 為 (開始等的時間, PR 編號 int, …) → 依 (級, 開始等的時間, 編號) 排序；同級等最久者先審（同 2026-12-14 規則）。
唯讀，不呼叫 gh／herdr。
"""
import os
import re
import time

import pr_lib as L

BLOCKER_REF_RE = re.compile(r"RELEASE-fail-|INTEGRATE-fail-|DEVELOP-TEST-fail-|-test-fail-triage|-deploy-fail|出版阻斷|卡出版|擋出版|阻斷出版|"
                            r"(?i:(publication|release) (is )?blocked|blocks? (the )?(publication|release))")
TID_RE = re.compile(r"(?m)^\*\*Task ID(?::|：)\*\*\s*([^\s*（(，,]+)")
TO_SWE_RE = re.compile(r"(?m)^\*\*(To|Assignee)(:|：)\*\*.*\bswe-(?!ommd\b)")   # 同 lib-roles.sh BLK_TO_SWE_RE：派給 swe／rel-swe 的單
VOID_RE = re.compile(r"(?m)^\s*(?:[-*]\s*)?\*\*(?:作廢|取消|不需修)")   # 撤銷的單（close_marker.BASE_RE 去掉 Done／結案／完成）
BACKPORT_WORD_RE = re.compile(r"(?:^|[/_-])backport(?:$|[/_-])")
SKIP_NAME_RE = re.compile(r"(-merge-platform|-verify-fail)\.md$|^(PR|BATCH)-")


def window():
    try:
        return int(os.environ.get("BLOCKER_WINDOW_S") or 604800)
    except ValueError:
        return 604800


def blocker_ids(ctx, now=None):
    now = now or time.time()
    out = set()
    try:
        files = list(ctx.handoff.glob("*.md"))
    except OSError:
        return out
    lim = now - window()
    for f in files:
        if SKIP_NAME_RE.search(f.name):
            continue
        try:
            if f.stat().st_mtime < lim:
                continue
            text = f.read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        if not TO_SWE_RE.search(text) or not BLOCKER_REF_RE.search(text) or VOID_RE.search(L.reply_section(f) or ""):
            continue
        m = TID_RE.search(text)
        if m:
            out.add(m.group(1))
    return out


def priority(ctx, br, ids):
    br = br or ""
    if L.is_fix_branch(br):
        return 0, "出版線修正分支"
    if L.BACKPORT_RE.search(br) or BACKPORT_WORD_RE.search(br):
        return 0, "backport 分支"
    rid = L.task_rid(br)
    if rid and rid in ids:
        return 0, f"{rid} 為出版阻斷單的任務"
    return 1, ""


def order(ctx, items, now=None):
    """items：(開始等的時間, 編號 int, n, 分支, …)；→ 依 (級, 時間, 編號) 排好的同一批 tuple。"""
    ids = blocker_ids(ctx, now)
    return sorted(items, key=lambda x: (priority(ctx, x[3], ids)[0], x[0], x[1]))
