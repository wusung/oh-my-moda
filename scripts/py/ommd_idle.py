#!/usr/bin/env -S python3 -I
"""推進器規則 2 swe-ommd 閒置計時（PUMP-ommd-idle-timer，2026-12-23）。

起因：pump.sh 只在輪詢當下狀態不是 idle 時刪計時檔 `docs/coordination/.pump/swe-ommd-idle`；
  任務在兩次輪詢之間開始並做完，計時檔不重置，閒置時間跨任務累計（D-190／D-178 實際閒置不到 3 分鐘，
  通知寫 13／22 分鐘並提早推送）。
規則：
  - 狀態不是 idle → 刪計時檔，BUSY。
  - 狀態 idle → 計時檔不存在就建立；閒置起點＝計時檔與 session 檔（`docs/coordination/.swe-ommd-session`）
    兩者 mtime 較晚者。swe-ommd-start.sh 每次派任務重寫 session 檔（swe-ommd-reload.sh／swe-ommd-ensure.sh
    重啟 ommd 時改寫 bin= 也會更新 mtime），所以換任務／重啟就重新計時。session 檔不存在只看計時檔。
  - 閒置秒數 ≥ --min → PUSH，否則 WAIT。
  herdr `state_change_seq` 不採用：swe-ommd 左 pane 跑 ommd，herdr 不認得為 agent（`herdr agent get wD:pDM`
  回 agent_not_found），狀態由 lib-roles.sh `ommd_status` 讀畫面判定，沒有該欄位可記。

用法：ommd_idle.py --timer <計時檔> --session <session 檔> --status <狀態> --min <秒> [--now <epoch>]
最後一行：`OMMD-IDLE BUSY 0` | `OMMD-IDLE WAIT <閒置秒>` | `OMMD-IDLE PUSH <閒置秒>`（exit 0）；參數錯誤 exit 2。
呼叫者：scripts/pump.sh 規則 2（swe-ommd 分支，一行呼叫）。測試 scripts/tests/test_ommd_idle.py。
"""
import argparse
import os
import sys
import time
from pathlib import Path


def mtime(p):
    try:
        return os.stat(p).st_mtime
    except OSError:
        return None


def decide(timer, session, status, min_s, now):
    """回傳 (動作, 閒置秒)；會刪除或建立計時檔。"""
    timer = Path(timer)
    if status != "idle":
        timer.unlink(missing_ok=True)
        return "BUSY", 0
    if not timer.exists():
        timer.parent.mkdir(parents=True, exist_ok=True)
        timer.touch()
        os.utime(timer, (now, now))
    starts = [t for t in (mtime(timer), mtime(session)) if t is not None]
    start = max(starts) if starts else now
    idle = max(0, int(now - start))
    return ("PUSH" if idle >= min_s else "WAIT"), idle


def main(argv):
    ap = argparse.ArgumentParser(description="swe-ommd 閒置計時")
    ap.add_argument("--timer", required=True)
    ap.add_argument("--session", required=True)
    ap.add_argument("--status", required=True)
    ap.add_argument("--min", type=int, required=True)
    ap.add_argument("--now", type=float)
    a = ap.parse_args(argv)
    act, idle = decide(a.timer, a.session, a.status, a.min, a.now if a.now is not None else time.time())
    print(f"OMMD-IDLE {act} {idle}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
