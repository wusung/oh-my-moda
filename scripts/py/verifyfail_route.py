#!/usr/bin/env -S python3 -I
"""推進器規則 10：verify-fail 呼叫 swe-fix-start.sh 之後，依其最後一行決定記不記 patrol.log、推不推 triage。

起因（2026-12-24 PUMP-paused-verifyfail）：D-225 的 verify-fail 有 lead 寫的 `**暫停：**` 行，swe-fix-start.sh 正確回
  `SWE-FIX SKIP D-225 暫停中（…）`，但 pump.sh 只把 STARTED／排隊／已在修當成正常，其餘一律推 triage
  `lead-verifyfail-<ID>`（每 1800 秒），等於要求 triage 繞過 lead 的暫停；暫停紀錄也每輪寫進 patrol.log
  （2026-12-07 SA-200 寫了 219 行）。

用法：verifyfail_route.py --state-dir <$CD> <TaskID> <swe-fix-start.sh 最後一行>
輸出一行（exit 一律 0）：
  skip        `SWE-FIX STARTED`* 或含「排隊」「已在修」，或暫停中且與上次記錄不同（首次／理由改了）→ 記 log、不推
  quiet       暫停中且與上次記錄相同 → 不記 log、不推
              停放中（`SWE-FIX SKIP <TaskID> 等前置 PR #N（停放中）`，TLA+ 缺陷 1）與暫停同等處理：首次／PR 編號改了 skip，之後 quiet
  triage      其他（含其他 SKIP 原因）→ 記 log、推 triage
  rel-triage  同上，Task ID 為 `RELEASE-v*`／`REGRESS-*`／`*-backport-*` → 推 rel-triage
暫停的判定只認開頭 `SWE-FIX SKIP <TaskID> 暫停中`／`SWE-FIX SKIP <TaskID> 等前置 PR #`（swe-fix-start.sh 暫停／停放那一行的格式）；
其他訊息含「暫停中」「停放中」字樣不算。
狀態檔：<state-dir>/vfpause-<TaskID>（內容＝上次記錄的暫停／停放行）；結果不是暫停／停放 → 刪除，下次再記一行。
"""
import argparse
import fnmatch
import re
import sys
from pathlib import Path

REL_PATTERNS = ("RELEASE-v*", "REGRESS-*", "*-backport-*")


def state_file(state_dir: str, task_id: str) -> Path:
    return Path(state_dir) / ("vfpause-" + re.sub(r"[^A-Za-z0-9_.-]", "_", task_id))


def route(state_dir: str, task_id: str, result: str) -> str:
    sf = state_file(state_dir, task_id)
    if result.startswith((f"SWE-FIX SKIP {task_id} 暫停中", f"SWE-FIX SKIP {task_id} 等前置 PR #", f"SWE-FIX SKIP {task_id} 停放中")):
        try:
            if sf.read_text(encoding="utf-8") == result:
                return "quiet"
        except OSError:
            pass
        try:
            sf.write_text(result, encoding="utf-8")
        except OSError:
            pass
        return "skip"
    try:
        sf.unlink()
    except OSError:
        pass
    if result.startswith("SWE-FIX STARTED") or "排隊" in result or "已在修" in result:
        return "skip"
    return "rel-triage" if any(fnmatch.fnmatchcase(task_id, p) for p in REL_PATTERNS) else "triage"


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--state-dir", required=True)
    ap.add_argument("task_id")
    ap.add_argument("result")
    a = ap.parse_args(argv)
    print(route(a.state_dir, a.task_id, a.result))
    return 0


if __name__ == "__main__":
    sys.exit(main())
