#!/usr/bin/env -S python3 -I
"""審查收尾快速路徑：判定寫入後「記錄判定 → 關該分頁 → 開空位的下一張」，不等推進器整輪（REVIEW-QUEUE-throughput，2026-12-23；2026-12-24 多分頁）。

起因（2026-12-22）：PR #604 22:22:31 寫入判定，推進器每輪 9～18 分鐘、規則 10c 在輪末，判定到 22:32:46 才記錄、22:40 分頁仍未關。
觸發事件：coordinator-watch.sh 的審查快速路徑 runner 監看 $COORD/.pump-trigger（handoff/*.md 寫入＝判定寫回、herdr agent idle／done＝review agent 寫完停下），
  不經 pump 的去抖動與 .pump.lock；備援間隔 REVIEW_NEXT_FALLBACK（預設 300 秒）。推進器規則 10b／10b-pr／10c 照舊（兩邊重複執行無害：去重與上限由 review_slots 在鎖內判定）。

用法：review_next.py --root R run
步驟（flock .pump/review-next.lock，拿不到 → REVIEW-NEXT BUSY）：
  ① 逐分頁（.review-started 每行一筆）：
     - pane 為 - 且預留未滿 STARTING_MAX（review_state）→ 建立中，占名額；pane 已不在 herdr → 移除該筆；
     - 該 head 的判定未成立 → 審查中，占名額；
     - 判定成立 → pr_lib.record_verdict 保存；分頁 agent 閒置（idle／done）或判定寫入滿 REVIEW_CLOSE_GRACE（300）秒 → herdr tab close，
       移除該筆，patrol.log 記「review PR #<n> 已判定 <PASS|FAIL>（快速路徑）→ tab close」（與規則 10c 同一格式，review_queue.py 認得）；未閒置且未滿 → 待閒置（占名額）。
  ② 批次 PR 正在等 review（.pump/prstate-<id> 為純 PR WAIT、無判定、handoff/BATCH-<id>-platform.md 存在）→ 批次優先，交推進器規則 10b，結束（BATCH）。
  ③ 佇列＝上一輪 PR 掃描結果（.pump/prq-scan）中純 PR WAIT、目前 head 無判定、無分頁、未被 review_stuck.gated 擋下的 PR，依 review_prio.order。
     空位數 = REVIEW_CAP（review_state.cap，預設 3）− 占名額的分頁數；逐張（review_slots.dispatch）：同 head 600 秒內試過 → 下一張；
     gh pr view 重查（結果檔可能過期）：不是 OPEN 或 head 已變 → 下一張；reserve 成功 → touch review-try、背景 review-start.sh --reserved（pr_pump.spawn，去掉 herdr pane 變數）；
     上限或狀態不明 → 停止。開了或關了分頁時另啟動一次 PR 掃描 worker（prq-scan.started 30 秒節流）。
  狀態不明（.review-started 讀不到、herdr 查不到分頁）→ 不開新分頁（fail closed）。
最後一行：REVIEW-NEXT <BUSY|RUNNING|WAIT-IDLE|BATCH|EMPTY|NONE|STARTED #<n>[ #<m>…]|…>（closed #<n> 前綴表示本次關了分頁）。exit 一律 0。
"""
import fcntl
import os
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402
import pr_pump as P  # noqa: E402
import review_prio  # noqa: E402
import review_slots  # noqa: E402
import review_state as S  # noqa: E402
import review_stuck  # noqa: E402


def grace():
    try:
        return int(os.environ.get("REVIEW_CLOSE_GRACE") or 300)
    except ValueError:
        return 300


def agent_status(pane):
    j = L.run_json(["herdr", "agent", "get", pane], timeout=30)
    return ((((j or {}).get("result") or {}).get("agent") or {}).get("agent_status")) or "" if isinstance(j, dict) else ""


def close_done(ctx, now, panes):
    """逐分頁：判定成立且（閒置或寫入滿 grace）→ 保存判定、關該分頁、移除紀錄。→ (已關的 PR 編號, 有分頁待閒置)。"""
    closed, idle_wait = [], False
    for r in S.read(ctx.review_rec):
        if r.pane == "-":
            if now - r.epoch >= S.STARTING_MAX:
                review_slots.release(ctx, r.n, r.head, r.tok)
            continue
        if panes is None:
            continue   # herdr 查不到：不動作，交推進器
        tab = next((p.get("tab_id") for p in panes if isinstance(p, dict) and p.get("pane_id") == r.pane), "")
        if not tab:
            review_slots.release(ctx, r.n, r.head, r.tok)   # 分頁已不在
            continue
        v = L.review_verdict(ctx, r.n, r.head)
        if not v:
            continue   # 審查中（占名額）
        L.record_verdict(ctx, r.n, r.head, v)
        try:
            age = now - ctx.review_file(r.n).stat().st_mtime
        except OSError:
            age = 0
        if agent_status(r.pane) not in ("idle", "done") and age < grace():
            idle_wait = True
            continue
        if L.run(["herdr", "tab", "close", tab], timeout=30)[0] != 0:
            continue
        review_slots.release(ctx, r.n, r.head, r.tok)
        ctx.log("pump", f"review PR #{r.n} 已判定 {v}（快速路徑，head {r.head[:12]}）→ tab close")
        closed.append(r.n)
    return closed, idle_wait


def batch_waiting(ctx):
    for f in ctx.pump_dir.glob("prstate-*"):
        bid = f.name[len("prstate-"):]
        try:
            state = f.read_text(encoding="utf-8", errors="replace").strip()
        except OSError:
            continue
        if (ctx.handoff / f"BATCH-{bid}-platform.md").exists() and P.batch_pending(ctx, state):
            return True
    return False


def queue(ctx, rows, now, recs):
    """等審且尚無分頁（任何 head 都不在紀錄中）的 PR，依 review_prio.order。"""
    held = {(r.n, r.head) for r in recs}
    out = []
    for r in rows:
        m = P.RE_WAIT.match(r[3])
        if not m or m.group(1) != r[0] or r[4]:
            continue
        n, h = r[0], m.group(2)
        if (n, h) in held or L.review_verdict(ctx, n, h) or review_stuck.gated(ctx, n, h):
            continue
        try:
            t = (ctx.pump_dir / f"review-wait-{n}-{h[:12]}").stat().st_mtime
        except OSError:
            t = now
        out.append((t, int(n), n, r[1], h))
    return review_prio.order(ctx, out, now)


def pr_open_head(n):
    j = L.run_json(["gh", "pr", "view", str(n), "--json", "state,headRefOid"], timeout=60)
    if not isinstance(j, dict) or j.get("state") != "OPEN":
        return ""
    return str(j.get("headRefOid") or "")


def kick_worker(ctx, now):
    started = ctx.pump_dir / "prq-scan.started"
    if not P.older_than(started, 30, now):
        return
    started.touch()
    P.spawn([sys.executable, "-I", str(Path(P.__file__).resolve()), "--root", str(ctx.root), "worker",
             "--batch-pending", "1" if batch_waiting(ctx) else "0"], ctx.pump_dir / "prq-worker.log")


_LAZY = object()


def pane_id_set():
    ps = L.herdr_panes()
    return None if ps is None else {p.get("pane_id") for p in ps if isinstance(p, dict)}


def start_next(ctx, now, recs, ids=_LAZY):
    """→ STARTED #<n> [#<m>…] ｜ NONE（有空位但沒有可開的）｜ EMPTY（佇列空）｜ RUNNING（沒有空位，或狀態不明）。
    ids：本輪已查得的 herdr pane_id 集合（None＝查不到）；_LAZY＝尚未查，只在佇列非空、要開分頁時才查（空閒輪不呼叫 herdr）。"""
    q = queue(ctx, P.read_results(ctx) or [], now, recs)
    if not q:
        return "EMPTY"
    if ids is _LAZY:
        ids = pane_id_set()
    if S.cap() - len(S.running(recs, ids, now)) <= 0:   # 沒有空位；herdr 查不到 → 全部視為占用（fail closed）
        return "RUNNING"
    cands = [(br, n, h) for _, _, n, br, h in q]
    opened, stop = review_slots.dispatch(ctx, cands, now, lambda cmd: P.spawn(cmd, ctx.coord / "review-start.log"),
                                         live=lambda n, h: pr_open_head(n) == h, panes=ids)
    for n, br in opened:
        why = review_prio.reason(ctx, n, br, now)
        ctx.log("pump", f"PR #{n}（{br}）等 review → review-start.sh（快速路徑；{why or '等最久者先審'}）")
    if not opened:
        return "RUNNING" if stop else "NONE"   # 上限已滿或狀態不明（fail closed）→ RUNNING
    return "STARTED " + " ".join(f"#{n}" for n, _ in opened)


def run(ctx, now=None):
    now = now or time.time()
    ctx.pump_dir.mkdir(parents=True, exist_ok=True)
    with open(ctx.pump_dir / "review-next.lock", "w") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError:
            return "BUSY"
        return step(ctx, now)


def step(ctx, now):
    try:
        recs = S.read(ctx.review_rec)
    except S.StateError:
        return "RUNNING"   # 狀態不明：不開新分頁（fail closed）
    ids = _LAZY
    closed, idle_wait = [], False
    if recs:   # 有分頁紀錄才查 herdr（空閒輪不呼叫）
        ps = L.herdr_panes()
        ids = None if ps is None else {p.get("pane_id") for p in ps if isinstance(p, dict)}
        try:
            closed, idle_wait = close_done(ctx, now, ps)
            recs = S.read(ctx.review_rec)
        except S.StateError:
            return "RUNNING"
    if batch_waiting(ctx):
        res = "BATCH"
    else:
        res = start_next(ctx, now, recs, ids)
    if res == "RUNNING" and idle_wait:
        res = "WAIT-IDLE"
    if closed or res.startswith("STARTED"):
        kick_worker(ctx, now)
    return f"closed {' '.join(f'#{n}' for n in closed)} {res}" if closed else res


def main(argv):
    if len(argv) != 3 or argv[0] != "--root" or argv[2] != "run":
        print("用法：review_next.py --root R run", file=sys.stderr)
        return 0
    print(f"REVIEW-NEXT {run(L.Ctx(argv[1]))}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
