#!/usr/bin/env -S python3 -I
"""審查分頁名額與去重（2026-12-24 review 分頁上限 3、依排隊數開）。

規則：
  - 同時的審查分頁數 ≤ REVIEW_CAP（預設 3，review_state.cap）；開的數 = min(上限 − 已開, 等審且尚無分頁的 PR 數)；佇列空就不開。
  - 同一 PR 同一 head 只能有一個分頁（reserve 在鎖內檢查）；同一 PR 編號有其他 head 的分頁（未結）→ pr_busy 拒絕預留（2026-12-25 #803 退回 (a)：審查目錄 PR-<n>／單檔以 PR 編號為鍵，兩個 head 不能同時審）。新 head 等舊分頁關閉（規則 10c）後再開。
  - 預留紀錄帶 token（review_state.new_token）；bind／release／renew 只改自己 token 的那一筆。建置中（build 可能超過 STARTING_MAX）由 keep_alive 續約；token 紀錄已失效 → bind 失敗，呼叫端關 tab（fail closed）。
  - 批次 PR 占一個名額（它是一個 PR head，同一張 review 單；與 pr/* 共用 review_prio 排序的批次優先）。
  - 每個分頁各自判斷逾時／卡住／關閉（review_stuck.check 與 pr_pump.review_tabs 以紀錄的 pane、head 逐筆處理）。
  - 任何讀不到狀態（檔案壞掉、鎖取不到、herdr 查不到分頁）→ 不開新分頁（fail closed）。

狀態檔格式與鎖：review_state.py。這裡的 reserve 先寫「預留」紀錄（pane -）再由呼叫端建 tab、bind 成 pane；建 tab 失敗 → release（同 token）。
CLI：無（由 review_start.py、review_next.py、pr_pump.py 呼叫）。
"""
import sys
import threading
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402
import review_state as S  # noqa: E402

RTRY_SEC = 600   # 同一 PR head 每 600 秒最多試開一次（review-try-<n>-<head12>，推進器各路徑共用）


def _lock(ctx):
    return ctx.coord / ".review-started.lock"


_FETCH = object()


def reserve_tok(ctx, n, head, who, now=None, panes=_FETCH):
    """→ (狀態, 原因, token)：ok｜dup（同 PR head 已有分頁）｜pr_busy（同 PR 編號有其他 head 的分頁）｜cap（已達上限）｜state（狀態不明，fail closed）。
    鎖內：剔除失效紀錄（pane 已不在；刪前先把已成立的判定保存，pr_lib.record_verdict）、檢查、寫入預留紀錄（新 token）。
    panes：呼叫端已取得的 pane_id 集合（None＝herdr 查不到）；未給則自行查（每次 herdr pane list 一次）。"""
    now = now or time.time()
    try:
        with S.locked(_lock(ctx)):
            recs = L.read_recs(ctx)
            if panes is _FETCH:
                panes = L.pane_ids()
            if panes is None:
                return "state", "herdr 查不到分頁狀態，不開新分頁（fail closed）", ""
            keep = []
            for r in recs:
                if S.alive(r, panes, now):
                    keep.append(r)
                else:
                    L.record_verdict(ctx, r.n, r.head, L.review_verdict(ctx, r.n, r.head))
            if any(r.n == str(n) and r.head == head for r in keep):
                return "dup", f"PR #{n} head {head[:7]} 已有審查分頁", ""
            other = [r for r in keep if r.n == str(n) and r.head != head]
            if other:
                return "pr_busy", f"PR #{n} 已有 head {other[0].head[:7]} 的審查分頁（同 PR 一次只開一個；新 head 等舊分頁關閉）", ""
            if len(keep) >= S.cap():
                return "cap", f"審查分頁已達上限 {S.cap()}（進行中 {len(keep)}）", ""
            tok = S.new_token()
            keep.append(S.Rec(str(n), head, "-", int(now), who, tok))
            S.write(ctx.review_rec, keep)
            return "ok", "", tok
    except S.StateError as e:
        return "state", f"審查分頁狀態不可用（{e}），不開新分頁", ""


def reserve(ctx, n, head, who, now=None, panes=_FETCH):
    """→ (狀態, 原因)；見 reserve_tok。"""
    st, why, _tok = reserve_tok(ctx, n, head, who, now, panes)
    return st, why


def renew(ctx, n, head, tok, now=None):
    """續約預留（pane 仍為 -）：只更新 token 相符的那一筆的 epoch。找不到／已綁定 → False（不改其他紀錄）。"""
    now = now or time.time()
    try:
        with S.locked(_lock(ctx)):
            recs = L.read_recs(ctx)
            hit = [r for r in recs if r.tok == tok and r.n == str(n) and r.head == head and r.pane == "-"]
            if not hit:
                return False
            S.write(ctx.review_rec, [r._replace(epoch=int(now)) if r.tok == tok and r.pane == "-" else r for r in recs])
        return True
    except S.StateError:
        return False


def keep_alive(ctx, n, head, tok, every=None, max_sec=None):
    """建置期間定時續約（背景執行緒；行程結束即停止，續約不超過 max_sec）。→ stop()（綁定或結束前呼叫）。"""
    every = every or S.KEEP_ALIVE_EVERY
    max_sec = max_sec or S.KEEP_ALIVE_MAX
    stop = threading.Event()

    def beat():
        t0 = time.time()
        while not stop.wait(every):
            if time.time() - t0 > max_sec or not renew(ctx, n, head, tok):
                return

    th = threading.Thread(target=beat, name=f"review-keepalive-{n}", daemon=True)
    th.start()
    return stop.set


def bind(ctx, n, head, pane, tok):
    """建 tab 後把「自己 token」的預留紀錄 pane 換成實際 pane（epoch 不變：判定須寫在開工之後）。
    token 紀錄已不存在（預留逾時被剔除、另一筆同 PR head 可能已佔）→ False；呼叫端必須關閉剛建的 tab，不得補寫。
    只改 token 相符的那一筆（不改同 (PR, head) 的其他紀錄）。狀態不可讀 → False。"""
    try:
        with S.locked(_lock(ctx)):
            recs = L.read_recs(ctx)
            if not any(r.tok == tok and r.n == str(n) and r.head == head for r in recs):
                return False
            S.write(ctx.review_rec, [r._replace(pane=pane) if r.tok == tok else r for r in recs])
        return True
    except S.StateError:
        return False


def release(ctx, n, head, tok):
    """移除 token 相符的分頁紀錄（tab 已關或建立失敗）；只動自己的那一筆。判定已保存於 review-verdict 檔（close 前由呼叫端保存）。失敗 → False。"""
    try:
        with S.locked(_lock(ctx)):
            recs = L.read_recs(ctx)
            S.write(ctx.review_rec, [r for r in recs if not (r.tok == tok and r.n == str(n) and r.head == head)])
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
        st, _why, tok = reserve_tok(ctx, n, h, br, now, panes)   # 先預留（鎖內）：上限已滿時不花 gh 呼叫
        if st in ("cap", "state"):
            why = st
            break
        if st != "ok":   # dup／pr_busy：續下一張（pr_busy：同 PR 另一 head 的分頁未結，新 head 等）
            continue
        if live is not None and not live(n, h):
            release(ctx, n, h, tok)   # 已關閉或 head 已變：撤銷預留，續下一張
            continue
        (ctx.pump_dir / f"review-try-{n}-{h[:12]}").touch()
        spawn(["bash", str(ctx.root / "scripts" / "review-start.sh"), "--reserved", br, str(n), h, f"--tok={tok}"])
        opened.append((n, br))
    return opened, why
