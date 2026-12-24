#!/usr/bin/env -S python3 -I
"""審查分頁名額與去重（2026-12-24 review 分頁上限 3、依排隊數開）。

規則：
  - 同時的審查分頁數 ≤ REVIEW_CAP（預設 3，review_state.cap）；開的數 = min(上限 − 已開, 等審且尚無分頁的 PR 數)；佇列空就不開。
  - 同一 PR 同一 head 只能有一個分頁（reserve 在鎖內檢查）。
  - 批次 PR 占一個名額（它是一個 PR head，同一張 review 單；與 pr/* 共用 review_prio 排序的批次優先）。
  - 每個分頁各自判斷逾時／卡住／關閉（review_stuck.check 與 pr_pump.review_tabs 以紀錄的 pane、head 逐筆處理）。
  - 任何讀不到狀態（檔案壞掉、鎖取不到、herdr 查不到分頁）→ 不開新分頁（fail closed）。

狀態檔格式與鎖：review_state.py。這裡的 reserve 先寫「預留」紀錄（pane -）再由呼叫端建 tab、bind 成 pane；建 tab 失敗 → release。
CLI：無（由 review_start.py、review_next.py、pr_pump.py 呼叫）。
"""
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402
import review_state as S  # noqa: E402

RTRY_SEC = 600   # 同一 PR head 每 600 秒最多試開一次（review-try-<n>-<head12>，推進器各路徑共用）


def _lock(ctx):
    return ctx.coord / ".review-started.lock"


_FETCH = object()


def reserve(ctx, n, head, who, now=None, panes=_FETCH):
    """→ (狀態, 原因)：ok｜dup（同 PR head 已有分頁）｜cap（已達上限）｜state（狀態不明，fail closed）。
    鎖內：剔除失效紀錄（pane 已不在；刪前先把已成立的判定保存，pr_lib.record_verdict）、檢查、寫入預留紀錄。
    panes：呼叫端已取得的 pane_id 集合（None＝herdr 查不到）；未給則自行查（每次 herdr pane list 一次）。"""
    now = now or time.time()
    try:
        with S.locked(_lock(ctx)):
            recs = L.read_recs(ctx)
            if panes is _FETCH:
                panes = L.pane_ids()
            if panes is None:
                return "state", "herdr 查不到分頁狀態，不開新分頁（fail closed）"
            keep = []
            for r in recs:
                if S.alive(r, panes, now):
                    keep.append(r)
                else:
                    L.record_verdict(ctx, r.n, r.head, L.review_verdict(ctx, r.n, r.head))
            if any(r.n == str(n) and r.head == head for r in keep):
                return "dup", f"PR #{n} head {head[:7]} 已有審查分頁"
            if len(keep) >= S.cap():
                return "cap", f"審查分頁已達上限 {S.cap()}（進行中 {len(keep)}）"
            keep.append(S.Rec(str(n), head, "-", int(now), who))
            S.write(ctx.review_rec, keep)
            return "ok", ""
    except S.StateError as e:
        return "state", f"審查分頁狀態不可用（{e}），不開新分頁"


def bind(ctx, n, head, pane, who=""):
    """建 tab 後把預留紀錄的 pane 換成實際 pane（同一筆，epoch 不變：判定須寫在開工之後）。
    預留紀錄已被失效判定移除（預留逾時）→ 補寫一筆，避免分頁沒有紀錄（孤兒 tab）。失敗（狀態不可讀）→ False。"""
    try:
        with S.locked(_lock(ctx)):
            recs = L.read_recs(ctx)
            if any(r.n == str(n) and r.head == head for r in recs):
                recs = [r._replace(pane=pane) if (r.n == str(n) and r.head == head) else r for r in recs]
            else:
                recs.append(S.Rec(str(n), head, pane, int(time.time()), who))
            S.write(ctx.review_rec, recs)
        return True
    except S.StateError:
        return False


def release(ctx, n, head):
    """移除 (n, head) 的分頁紀錄（tab 已關或建立失敗）。判定已保存於 review-verdict 檔（close 前由呼叫端保存）。失敗 → False。"""
    try:
        with S.locked(_lock(ctx)):
            recs = L.read_recs(ctx)
            S.write(ctx.review_rec, [r for r in recs if not (r.n == str(n) and r.head == head)])
        return True
    except S.StateError:
        return False


def _try_stale(ctx, n, h, now):
    try:
        return now - (ctx.pump_dir / f"review-try-{n}-{h[:12]}").stat().st_mtime >= RTRY_SEC
    except OSError:
        return True


def dispatch(ctx, cands, now, spawn, live=None, panes=_FETCH):
    """依序（cands＝[(分支, n, head)]，已是 review_prio 優先序）開分頁，直到沒有空位。
    略過：同 head 600 秒內試過、已有分頁、live(n, head) 為 False（gh：已關閉或 head 已變；預留後撤銷）。
    reserve 回報 cap／state → 停止；dup → 續下一張。spawn(cmd) 啟動 review-start.sh --reserved。
    → ([(n, 分支)]（已開）, 停止原因：""｜cap｜state)。"""
    opened, why = [], ""
    for br, n, h in cands:
        if not _try_stale(ctx, n, h, now):
            continue
        st, _why = reserve(ctx, n, h, br, now, panes)   # 先預留（鎖內）：上限已滿時不花 gh 呼叫
        if st in ("cap", "state"):
            why = st
            break
        if st != "ok":
            continue
        if live is not None and not live(n, h):
            release(ctx, n, h)   # 已關閉或 head 已變：撤銷預留，續下一張
            continue
        (ctx.pump_dir / f"review-try-{n}-{h[:12]}").touch()
        spawn(["bash", str(ctx.root / "scripts" / "review-start.sh"), "--reserved", br, str(n), h])
        opened.append((n, br))
    return opened, why
