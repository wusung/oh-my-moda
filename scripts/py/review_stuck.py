#!/usr/bin/env -S python3 -I
"""review tab 卡住的偵測與回收（推進器規則 10c 的一部分；pr_pump.review_tabs 逐分頁呼叫，pump.sh 不必改）。

事件 2026-12-18：PR #312 的 review tab 12:09 進入 herdr 狀態 blocked（對話框等人回答），14:50 才解除；規則 10c 只會在閒置時推
review-left，blocked 沒有人處理，當時只有一個 review 分頁，佇列（等最久者先審）讓 7 張 PR 等了 2.5～3.5 小時（2026-12-24 起多分頁，逐分頁回收）。

check(ctx, rec, now, panes)：rec 為單一分頁紀錄（review_state.Rec）；只在「該 PR head 尚無成立的判定」時由 review_tabs 呼叫。
  - herdr pane list 讀 review pane 的 agent_status 與 tab_id；blocked → 第一次看到時寫 .pump/review-blocked-<n>-<head12>
    （mtime＝開始 blocked 的時間），其他狀態刪掉該檔（herdr 查不到 → 狀態不明，不動 blocked 計時）。
  - blocked 滿 REVIEW_BLOCK_MAX（預設 600）秒，或開工滿 REVIEW_MAX_AGE（預設 2700）秒仍無判定，且 herdr 查得到該 pane 的 tab → abort（回傳 True）：
      ① herdr pane read <pane> --source recent --lines 40 → 追加到 .pump/review-stuck-<n>-<head12>.txt（診斷用）；
      ② herdr tab close <tab>（review tab 由推進器開，非常駐，可關；之後 review_running 為 False，佇列繼續）；
      ③ .pump/review-abort-<n>-<head12> 次數 +1；.pump/review-wait-<n>-<head12> 改成現在（排到佇列最後，讓其他 PR 先審）；
      ④ patrol.log 記一行 [pump]；
      ⑤ 同一 head 達 ABORT_MAX（2）次 → 寫 handoff/PR-<n>-review-stuck-coordinator.md（附最後 40 行；規則 15 work_audit 推 coordinator），
         此 head 之後不再自動開 review（gated()：pr_pump scan 跳過、review_start 拒絕）；PR 推新 head 即重新計數。
"""
import os
import time

import pr_lib as L
import review_slots

ABORT_MAX = 2
SNAP_LINES = 40


def _marks(ctx, n, h):
    k = f"{n}-{h[:12]}"
    d = ctx.pump_dir
    return d / f"review-blocked-{k}", d / f"review-abort-{k}", d / f"review-stuck-{k}.txt", d / f"review-wait-{k}"


def aborts(ctx, n, h):
    try:
        return int(_marks(ctx, n, h)[1].read_text(encoding="utf-8").split()[0])
    except (OSError, ValueError, IndexError):
        return 0


def gated(ctx, n, h):
    """同一 head 已因卡住被回收 ABORT_MAX 次 → True（不再自動開 review，交 coordinator）。"""
    return aborts(ctx, n, h) >= ABORT_MAX


def ticket_path(ctx, n):
    return ctx.handoff / f"PR-{n}-review-stuck-coordinator.md"


def pane_info(pane, panes=None):
    """(agent_status, tab_id)；herdr 失敗或找不到 → (None, None)。panes：呼叫端已取得的 herdr pane 列表（同一輪共用，省一次 herdr 呼叫）。"""
    if panes is None:
        panes = L.herdr_panes() or []
    for p in panes:
        if isinstance(p, dict) and p.get("pane_id") == pane:
            return p.get("agent_status") or "", p.get("tab_id") or ""
    return None, None


def snapshot(pane):
    rc, out, err = L.run(["herdr", "pane", "read", pane, "--source", "recent", "--lines", str(SNAP_LINES)], timeout=30)
    text = out if rc == 0 else f"（herdr pane read 失敗 rc={rc}：{(err or '').strip()[:200]}）"
    return "\n".join(text.rstrip("\n").splitlines()[-SNAP_LINES:])


def check(ctx, rec, now=None, panes=None):
    """rec＝review_state.Rec（單一分頁的紀錄，逐分頁判斷）；panes＝herdr pane 列表（None → 自行查）。回傳 True＝已回收（tab 已關）。"""
    now = now or time.time()
    n, h, pane = rec[0], rec[1], rec[2]
    if pane == "-" or len(h) != 40:
        return False
    try:
        age = now - int(rec[3])
    except ValueError:
        return False
    blk, _, _, _ = _marks(ctx, n, h)
    status, tab = pane_info(pane, panes)
    if status == "blocked":
        if not blk.exists():
            ctx.pump_dir.mkdir(parents=True, exist_ok=True)
            blk.touch()
            os.utime(blk, (now, now))
    elif status is not None:
        blk.unlink(missing_ok=True)
    blocked_for = now - blk.stat().st_mtime if status == "blocked" and blk.exists() else 0
    bmax = int(os.environ.get("REVIEW_BLOCK_MAX") or 600)
    amax = int(os.environ.get("REVIEW_MAX_AGE") or 2700)
    if blocked_for >= bmax:
        why = f"herdr 狀態 blocked 已 {int(blocked_for // 60)} 分（對話框等人回答）"
    elif age >= amax:
        why = f"開工 {int(age // 60)} 分仍無判定（狀態 {status or '不明'}）"
    else:
        return False
    if not tab:   # herdr 查不到 pane／tab → 關不了，不計次（下一輪再判斷）
        return False
    abort(ctx, n, h, pane, tab, why, now, rec.tok)
    return True


def abort(ctx, n, h, pane, tab, why, now, tok=""):
    blk, cnt, stuck, wait = _marks(ctx, n, h)
    snap = snapshot(pane)
    k = aborts(ctx, n, h) + 1
    ctx.pump_dir.mkdir(parents=True, exist_ok=True)
    stamp = time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(now))
    with open(stuck, "a", encoding="utf-8") as f:
        f.write(f"== {stamp} 第 {k} 次 PR #{n} head {h} pane {pane}：{why}\n{snap}\n")
    closed = L.run(["herdr", "tab", "close", tab], timeout=30)[0] == 0
    if closed:
        review_slots.release(ctx, n, h, tok)   # 分頁已關：移除此筆紀錄（同 token；其他分頁不受影響）
    cnt.write_text(f"{k}\n", encoding="utf-8")
    blk.unlink(missing_ok=True)
    wait.touch()
    os.utime(wait, (now, now))   # 排到佇列最後：其他等 review 的 PR 先審
    nxt = "交 coordinator（不再自動重審此 head）" if k >= ABORT_MAX else "排到佇列最後，之後重審"
    ctx.log("pump", f"review PR #{n}（head {h[:12]}）卡住：{why} → tab {'close' if closed else 'close 失敗'}（第 {k} 次，{nxt}）；"
                    f"最後 {SNAP_LINES} 行見 {stuck}")
    if k >= ABORT_MAX:
        write_ticket(ctx, n, h, why, k, snap, stuck)


def write_ticket(ctx, n, h, why, k, snap, stuck):
    f = ticket_path(ctx, n)
    try:
        if f"**PR head：** {h}" in f.read_text(encoding="utf-8"):
            return
    except OSError:
        pass
    body = f"""**Task ID:** PR-{n}-review-stuck
**From:** 推進器（scripts/py/review_stuck.py，規則 10c）
**To:** coordinator
**Assignee:** coordinator
**Background:** PR #{n} 的 review tab 同一 head 已被回收 {k} 次（最後一次：{why}）。推進器不再自動為此 head 開 review，其他 PR 照常審查。
**PR head：** {h}
**review pane 最後 {SNAP_LINES} 行（每次回收的完整紀錄見 {stuck}）：**
```
{snap}
```
**Steps:**
1. 依上方畫面判斷卡住原因（權限或問題對話框、模型不回應、審查資料過大等），修正流程（scripts/py/review_start.py 的啟動參數或 review 單）。
2. 重新開放自動 review：刪除 {ctx.pump_dir}/review-abort-{n}-{h[:12]}（推進器下一輪重開 review tab）；或 PR 推新 head（自動重新計數）。
3. 決定與理由寫在 Reply 區，結案寫「**Done：** …」。

## Reply
"""
    try:
        tmp = f.with_name(f".{f.name}.tmp")
        tmp.write_text(body, encoding="utf-8")
        os.replace(tmp, f)
    except OSError:
        pass
