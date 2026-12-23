#!/usr/bin/env -S python3 -I
"""審查收尾快速路徑：判定寫入後「記錄判定 → 關 review tab → 開下一張」，不等推進器整輪（REVIEW-QUEUE-throughput，2026-12-23）。

起因（2026-12-22）：PR #604 22:22:31 寫入判定，推進器每輪 9～18 分鐘、規則 10c 在輪末，判定到 22:32:46 才記錄、22:40 分頁仍未關，
  單一 review tab 佔住，10 張以上 PR 排在後面要等 2 小時以上。
觸發事件：coordinator-watch.sh 的審查快速路徑 runner 監看同一個觸發檔 $COORD/.pump-trigger（event-watch.sh：handoff/*.md 寫入＝判定寫回、
  herdr agent idle／done＝review agent 寫完停下），不經 pump 的去抖動與 .pump.lock；備援間隔 REVIEW_NEXT_FALLBACK（預設 300 秒）。
  推進器規則 10b／10b-pr／10c 照舊（本檔只是提前做同一件事；兩邊重複執行無害：關 tab 失敗不記、review-start.sh 自帶 flock 與單一實例檢查）。

用法：review_next.py --root R run
步驟（flock .pump/review-next.lock，拿不到 → 印 REVIEW-NEXT BUSY 結束）：
  ① 開工紀錄 .review-started（<n> <head> <pane> <epoch> <對象>）的 pane 還在：
     - 目前 head 的判定未成立（pr_lib.review_verdict，判定須對應開工紀錄的 PR 與 head）→ review 進行中，結束；
     - 判定成立 → pr_lib.record_verdict 保存（記錄判定）；review agent 閒置（idle／done）或判定寫入滿 REVIEW_CLOSE_GRACE（300）秒
       → herdr tab close，patrol.log 記「review PR #<n> 已判定 <PASS|FAIL>（快速路徑）→ tab close」（與規則 10c 同一格式，review_queue.py 認得）；
       未閒置且未滿 → 結束（agent 轉 idle 的事件會再叫醒本檔）。
     pane 為 -（建立中）且開工 300 秒內 → 結束。
  ② review tab 已空：批次 PR 正在等 review（.pump/prstate-<id> 為純 PR WAIT、無判定、handoff/BATCH-<id>-platform.md 存在）→ 批次優先，交推進器規則 10b，結束。
  ③ 佇列＝上一輪 PR 掃描結果（.pump/prq-scan）中純 PR WAIT、目前 head 無判定、未被 review_stuck.gated 擋下的 PR，
     依 review_prio.order（擋出版先審，同級等最久者先審）；逐張：同一 head 600 秒內試過（review-try-<n>-<head12>，與推進器共用）→ 下一張；
     gh pr view 重查（結果檔可能過期）：不是 OPEN 或 head 已變 → 下一張；否則 touch review-try、背景 review-start.sh <分支> <n> <head>（pr_pump.spawn，
     去掉 herdr pane 變數）、touch review-next.spawned、記 log、結束。
     ③ 之前先查 starting（PR #657 review 2026-12-23：背景啟動後 review_start.py 要先 ensure_commit／build 才寫開工紀錄，期間再觸發會耗掉
     下一張的 review-try）：.review-start.lock 被持有，或 review-next.spawned 未滿 START_GRACE（120）秒且開工紀錄未比它新 → RUNNING。開了 review 或關了 tab 時另啟動一次 PR 掃描 worker（prq-scan.started 30 秒節流，同 pr_pump.scan），
     讓 PASS 的 PR 盡快進合併流程。
  維持：單一 review tab（review-start.sh 的 flock＋review_running）、判定須對應目前 head、敏感路徑由使用者合併（合併仍只經 pr-merge.sh）。
最後一行：REVIEW-NEXT <BUSY|RUNNING|WAIT-IDLE|BATCH|EMPTY|STARTED #<n>|NONE>（closed #<n> 前綴表示本次關了 tab）。exit 一律 0。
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
import review_stuck  # noqa: E402


START_GRACE = 120   # 背景 review-start.sh 啟動到拿鎖／寫開工紀錄的寬限（拿鎖後由 .review-start.lock 判定）


def grace():
    try:
        return int(os.environ.get("REVIEW_CLOSE_GRACE") or 300)
    except ValueError:
        return 300


def panes():
    j = L.run_json(["herdr", "pane", "list", "--workspace", L.WS], timeout=30)
    ps = ((j or {}).get("result") or {}).get("panes") if isinstance(j, dict) else None
    return ps if isinstance(ps, list) else None


def agent_status(pane):
    j = L.run_json(["herdr", "agent", "get", pane], timeout=30)
    return ((((j or {}).get("result") or {}).get("agent") or {}).get("agent_status")) or "" if isinstance(j, dict) else ""


def close_done(ctx, now):
    """→ (狀態, 關掉的 PR 編號)。狀態：free（review tab 已空）｜running｜wait-idle。"""
    rec = L.read_rec(ctx)
    if not rec:
        return "free", ""
    n, h, pane = rec[0], rec[1], rec[2]
    if pane == "-":
        try:
            return ("running" if now - int(rec[3]) < 300 else "free"), ""
        except ValueError:
            return "free", ""
    v = L.review_verdict(ctx, n, h)
    ps = panes()
    if ps is None:
        return "running", ""   # herdr 查不到：不動作，交推進器
    tab = next((p.get("tab_id") for p in ps if isinstance(p, dict) and p.get("pane_id") == pane), "")
    if not tab:
        return "free", ""
    if not v:
        return "running", ""
    L.record_verdict(ctx, n, h, v)
    try:
        age = now - ctx.review_file(n).stat().st_mtime
    except OSError:
        age = 0
    if agent_status(pane) not in ("idle", "done") and age < grace():
        return "wait-idle", ""
    if L.run(["herdr", "tab", "close", tab], timeout=30)[0] != 0:
        return "running", ""
    ctx.log("pump", f"review PR #{n} 已判定 {v}（快速路徑，head {h[:12]}）→ tab close")
    return "free", n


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


def queue(ctx, rows, now):
    out = []
    for r in rows:
        m = P.RE_WAIT.match(r[3])
        if not m or m.group(1) != r[0] or r[4]:
            continue
        n, h = r[0], m.group(2)
        if L.review_verdict(ctx, n, h) or review_stuck.gated(ctx, n, h):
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


def starting(ctx, now):
    """review-start.sh 執行中（.review-start.lock 被持有），或本檔剛啟動它（review-next.spawned 未滿 START_GRACE 秒）而開工紀錄尚未更新 → True。"""
    try:
        with open(ctx.coord / ".review-start.lock", "a") as f:
            fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError:
        return True
    m = ctx.pump_dir / "review-next.spawned"
    try:
        t = m.stat().st_mtime
    except OSError:
        return False
    try:
        rec_newer = ctx.review_rec.stat().st_mtime > t
    except OSError:
        rec_newer = False
    return not rec_newer and now - t < START_GRACE


def start_next(ctx, now):
    if batch_waiting(ctx):
        return "BATCH"
    q = queue(ctx, P.read_results(ctx) or [], now)
    if not q:
        return "EMPTY"
    for _, _, n, br, h in q:
        rtry = ctx.pump_dir / f"review-try-{n}-{h[:12]}"
        if not P.older_than(rtry, 600, now):
            continue
        live = pr_open_head(n)
        if live != h:
            continue   # 已關閉／合併或 head 已變：結果檔過期，等 PR 掃描 worker 更新
        rtry.touch()
        P.spawn(["bash", str(ctx.root / "scripts" / "review-start.sh"), br, n, h], ctx.coord / "review-start.log")
        (ctx.pump_dir / "review-next.spawned").touch()
        why = review_prio.priority(ctx, br, review_prio.blocker_ids(ctx, now))[1]
        ctx.log("pump", f"PR #{n}（{br}）等 review → review-start.sh（快速路徑；{why or '等最久者先審'}）")
        return f"STARTED #{n}"
    return "NONE"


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
    st, closed = close_done(ctx, now)
    if st != "free":
        return {"running": "RUNNING", "wait-idle": "WAIT-IDLE"}[st]
    res = "RUNNING" if starting(ctx, now) else start_next(ctx, now)
    if closed or res.startswith("STARTED"):
        kick_worker(ctx, now)
    return f"closed #{closed} {res}" if closed else res


def main(argv):
    if len(argv) != 3 or argv[0] != "--root" or argv[2] != "run":
        print("用法：review_next.py --root R run", file=sys.stderr)
        return 0
    print(f"REVIEW-NEXT {run(L.Ctx(argv[1]))}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
