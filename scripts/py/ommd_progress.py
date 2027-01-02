#!/usr/bin/env -S python3 -I
"""swe-ommd 停滯檢查（OMMD-PROGRESS-watch，2027-01-01）。

起因：swe-ommd 左 pane 一個回合跑超過 150 分鐘沒有 commit、沒有檔案改動，右 pane 的關鍵字 monitor
  沒有任何字樣可命中；畫面一直是 working，herdr 狀態事件與推進器閒置規則都不觸發。
觸發：沒有「沒有進展」這種事件，只能定時查——scripts/patrol.sh 每次執行呼叫一次（PATROL_INTERVAL，600 秒）。
進展＝左 pane 所在 worktree 的 HEAD、`git status --porcelain`、改動檔 mtime 任一改變。對話紀錄變長不算。
規則：左 pane 的 ommd 在跑且不是 idle，進展簽章連續 OMMD_STALL_SEC（1800）秒未變 →
  同 tab 的右 pane（agent claude）idle／done 時 `herdr agent prompt` 叫它查原因（忙碌 → 下一輪再送），
  並 `herdr notification show` 提醒使用者。同一段停滯每 OMMD_STALL_RENOTIFY（3600）秒最多一次。
  不對左 pane 送任何輸入。
狀態檔：docs/coordination/.pump/ommd-progress（JSON）。
用法：ommd_progress.py --root <repo>（測試另可帶 --now <epoch>）
最後一行：`OMMD-PROGRESS <OK|WAIT|STALLED|NOTIFIED|SKIP> …`（exit 0）。
測試 scripts/tests/test_ommd_progress.py。
"""
import argparse
import hashlib
import json
import os
import subprocess
import sys
import time
from pathlib import Path

WS = "wD"
TAB_LABEL = "swe-ommd"


def run(cmd, stdin=None, timeout=60):
    try:
        p = subprocess.run(cmd, input=stdin, capture_output=True, text=True, timeout=timeout, errors="replace")
    except (OSError, subprocess.TimeoutExpired):
        return None
    return p.stdout if p.returncode == 0 else None


def result(out, key):
    try:
        return json.loads(out)["result"][key]
    except (TypeError, ValueError, KeyError):
        return None


def panes():
    """(左 pane, 右 pane)；查不到回 (None, None)。右 pane＝同 tab 中 agent 是 claude 者。"""
    tabs = result(run(["herdr", "tab", "list", "--workspace", WS]), "tabs") or []
    tab = next((t["tab_id"] for t in tabs if t.get("label") == TAB_LABEL), None)
    all_panes = result(run(["herdr", "pane", "list", "--workspace", WS]), "panes") or []
    mine = [p for p in all_panes if p.get("tab_id") == tab]
    left = next((p for p in mine if p.get("agent") != "claude"), None)
    right = next((p for p in mine if p.get("agent") == "claude"), None)
    return left, right


def ommd_running(pane_id):
    info = result(run(["herdr", "pane", "process-info", "--pane", pane_id]), "process_info") or {}
    return any("ommd" in json.dumps(p) for p in info.get("foreground_processes", []))


def screen_status(root, pane_id):
    screen = run(["herdr", "pane", "read", pane_id, "--source", "recent", "--lines", "40"])
    if screen is None:
        return None
    out = run([sys.executable, "-I", str(root / "scripts/py/ommd_screen.py"), "status"], stdin=screen)
    return (out or "").strip() or "legacy"


def signature(cwd):
    git = ["git", "--no-optional-locks", "-C", cwd]
    head = run(git + ["rev-parse", "HEAD"])
    status = run(git + ["status", "--porcelain", "-z", "--untracked-files=all"])
    top = run(git + ["rev-parse", "--show-toplevel"])
    if head is None or status is None or top is None:
        return None
    parts = [head.strip(), status]
    for entry in status.split("\0"):
        try:
            parts.append(str(os.lstat(os.path.join(top.strip(), entry[3:])).st_mtime_ns))
        except OSError:
            pass
    return hashlib.sha256("\n".join(parts).encode()).hexdigest()


def load(path):
    try:
        return json.loads(path.read_text())
    except (OSError, ValueError):
        return {}


def notify(root, right, cwd, minutes):
    """右 pane 收到才算通知成功（回 True）。"""
    if not right or right.get("agent_status") not in ("idle", "done"):
        return False
    msg = (f"停滯檢查（事實核對）：swe-ommd 左 pane 仍在工作中，但 {cwd} 已 {minutes} 分鐘沒有 commit 也沒有檔案改動。"
           "請查原因：左 pane 畫面、~/.moda/sessions 對應紀錄、子行程（含殭屍）。只觀察，不得對左 pane 輸入；"
           "回覆寫明是正常長時間調查、卡住或缺陷，缺陷依 OMMD-WATCH 流程開單。")
    if run(["herdr", "agent", "prompt", right["pane_id"], msg]) is None:
        return False
    run(["herdr", "notification", "show", "swe-ommd 停滯",
         "--body", f"{Path(cwd).parent.name}：{minutes} 分鐘沒有進展", "--sound", "request"])
    return True


def check(root, now, stall, renotify):
    state_file = root / "docs/coordination/.pump/ommd-progress"
    left, right = panes()
    if not left or not ommd_running(left["pane_id"]):
        state_file.unlink(missing_ok=True)
        return "SKIP 沒有執行中的 swe-ommd"
    status = screen_status(root, left["pane_id"])
    if status in (None, "idle"):
        state_file.unlink(missing_ok=True)
        return "SKIP 閒置或讀不到畫面"
    cwd = left.get("foreground_cwd") or left.get("cwd")
    sig = signature(cwd) if cwd else None
    if sig is None:
        return "SKIP 讀不到 worktree"
    state = load(state_file)
    if state.get("cwd") != cwd or state.get("sig") != sig:
        state = {"cwd": cwd, "sig": sig, "since": now, "notified": 0}
    idle_for = int(now - state["since"])
    verdict = f"WAIT {idle_for}"
    if idle_for >= stall:
        verdict = f"STALLED {idle_for}"
        if (not state["notified"] or now - state["notified"] >= renotify) and notify(root, right, cwd, idle_for // 60):
            state["notified"] = now
            verdict = f"NOTIFIED {idle_for}"
    elif idle_for == 0:
        verdict = "OK"
    state_file.parent.mkdir(parents=True, exist_ok=True)
    state_file.write_text(json.dumps(state))
    return verdict


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True, type=Path)
    ap.add_argument("--now", type=float)
    a = ap.parse_args(argv)
    stall = int(os.environ.get("OMMD_STALL_SEC", "1800"))
    renotify = int(os.environ.get("OMMD_STALL_RENOTIFY", "3600"))
    print("OMMD-PROGRESS", check(a.root, a.now or time.time(), stall, renotify))
    return 0


if __name__ == "__main__":
    sys.exit(main())
