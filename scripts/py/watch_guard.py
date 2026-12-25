#!/usr/bin/env python3
"""coordinator-watch 存活監看（PROC-review-stall；使用者 2026-12-25 同意以 cron 實作）。

cron 每 5 分鐘執行一次（`*/5 * * * *`）：
  1. patrol.log 末筆距今 ≥ STALE（預設 900 秒）→ 判定停住；未達 → 什麼都不做（不寫 log）。
     900 秒 > pump 定時備援 600 秒（PUMP_FALLBACK），正常運作不會誤判。
  2. pump 正在執行（.pump.lock 拿不到鎖）→ 不重啟（長輪可能 20 分鐘無 log，見 pump.sh）；寫 log 後結束。
  3. 停舊的 coordinator-watch.sh：TERM，最久等 30 秒，仍在則 KILL；確認全數結束才繼續（避免重複執行）。
  4. 在 watchdog 分頁（herdr tab label「watchdog」）的 pane 執行 `bash scripts/coordinator-watch.sh`。
  5. 每個動作寫 patrol.log（前綴 [watch-guard]）。
不改 hooks、不改 settings；只用 herdr CLI、pgrep、kill、flock。

用法：
  watch_guard.py --root <repo>            正式執行（cron 用）
  watch_guard.py --root <repo> --dry-run  只印判定與會執行的動作，不停、不啟
"""
import argparse
import fcntl
import json
import os
import signal
import subprocess
import sys
import time
from pathlib import Path

STALE_SEC = 900
TAB_LABEL = "watchdog"
WS = "wD"
WATCH_CMD_MARK = "scripts/coordinator-watch.sh"
STOP_WAIT_SEC = 30


def last_log_epoch(patrol_log: Path) -> float:
    """patrol.log 末筆的時間（本機時區，行首 YYYY-MM-DD HH:MM:SS）；讀不到 → 0。"""
    try:
        with patrol_log.open("rb") as f:
            f.seek(0, os.SEEK_END)
            size = f.tell()
            f.seek(max(0, size - 4096))
            tail = f.read().decode("utf-8", "replace").strip().splitlines()
    except OSError:
        return 0.0
    for line in reversed(tail):
        try:
            return time.mktime(time.strptime(line[:19], "%Y-%m-%d %H:%M:%S"))
        except ValueError:
            continue
    return 0.0


def pump_running(lock: Path) -> bool:
    """pump.lock 被其他行程持有 → True。鎖檔不存在 → False（沒有 pump 在跑）。"""
    if not lock.exists():
        return False
    with lock.open("a") as f:
        try:
            fcntl.flock(f.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            return True
        fcntl.flock(f.fileno(), fcntl.LOCK_UN)
    return False


def watch_pids(run) -> list:
    """目前執行中的 coordinator-watch.sh 行程 pid（排除自己）。"""
    out = run(["pgrep", "-f", WATCH_CMD_MARK])
    me = os.getpid()
    return [int(p) for p in out.split() if p.isdigit() and int(p) != me]


def alive(pid: int) -> bool:
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        return True
    return True


def stop_watch(pids: list, kill, sleep, wait: int = STOP_WAIT_SEC) -> list:
    """TERM → 等 wait 秒 → 仍存活者 KILL；回傳仍存活的 pid（應為空）。"""
    for p in pids:
        kill(p, signal.SIGTERM)
    for _ in range(wait):
        if not any(alive(p) for p in pids):
            return []
        sleep(1)
    for p in pids:
        if alive(p):
            kill(p, signal.SIGKILL)
    sleep(1)
    return [p for p in pids if alive(p)]


def watchdog_pane(run):
    """label 為 watchdog 的 tab 中第一個 pane；找不到 → None。"""
    tabs = json.loads(run(["herdr", "tab", "list", "--workspace", WS]) or "{}")
    tab_ids = [t["tab_id"] for t in tabs.get("result", {}).get("tabs", []) if t.get("label") == TAB_LABEL]
    if not tab_ids:
        return None
    panes = json.loads(run(["herdr", "pane", "list", "--workspace", WS]) or "{}")
    for p in panes.get("result", {}).get("panes", []):
        if p.get("tab_id") in tab_ids:
            return p["pane_id"]
    return None


def decide(now: float, last: float, stale: int, busy: bool) -> str:
    """→ 'ok'（未停住）／'busy'（pump 執行中）／'restart'。"""
    if now - last < stale:
        return "ok"
    return "busy" if busy else "restart"


def log_line(patrol_log: Path, msg: str, now: float) -> None:
    stamp = time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(now))
    with patrol_log.open("a", encoding="utf-8") as f:
        f.write(f"{stamp} [watch-guard] {msg}\n")


def main(argv=None, run=None, kill=os.kill, sleep=time.sleep, now=None) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--stale", type=int, default=STALE_SEC)
    ap.add_argument("--dry-run", action="store_true")
    a = ap.parse_args(argv)
    root = Path(a.root)
    coord = root / "docs" / "coordination"
    patrol_log = coord / "patrol.log"
    lock = coord / ".pump.lock"
    now_t = now() if now else time.time()
    if run is None:
        def run(cmd):
            r = subprocess.run(cmd, capture_output=True, text=True, timeout=60)
            return r.stdout if r.returncode in (0, 1) else ""

    last = last_log_epoch(patrol_log)
    age = int(now_t - last) if last else -1
    verdict = decide(now_t, last, a.stale, pump_running(lock))
    if verdict == "ok":
        print(f"ok（patrol.log 末筆 {age} 秒前）")
        return 0
    if verdict == "busy":
        msg = f"patrol.log 已 {age} 秒無紀錄，但 pump 執行中（.pump.lock 被持有）；不重啟"
        print(msg)
        if not a.dry_run:
            log_line(patrol_log, msg, now_t)
        return 0

    pids = watch_pids(run)
    pane = watchdog_pane(run)
    plan = f"停住 {age} 秒；停舊 pid {pids}；在 watchdog 分頁（pane {pane}）執行 coordinator-watch.sh"
    print(("DRY-RUN " if a.dry_run else "") + plan)
    if a.dry_run:
        return 0
    if not pane:
        log_line(patrol_log, "停住但找不到 watchdog 分頁，未重啟", now_t)
        return 1
    log_line(patrol_log, f"停住 {age} 秒，重啟 coordinator-watch：{plan}", now_t)
    if pids:
        left = stop_watch(pids, kill, sleep)
        if left:
            log_line(patrol_log, f"舊 coordinator-watch 停不掉 pid {left}，未重啟", now_t)
            return 1
        log_line(patrol_log, f"舊 coordinator-watch 已停（pid {pids}）", now_t)
    run(["herdr", "pane", "run", pane, f"bash {root}/scripts/coordinator-watch.sh"])
    log_line(patrol_log, f"已在 pane {pane} 啟動 coordinator-watch", now_t)
    return 0


if __name__ == "__main__":
    sys.exit(main())
