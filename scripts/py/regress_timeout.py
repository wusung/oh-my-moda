#!/usr/bin/env -S python3 -I
"""驗收回歸：每支驗收腳本的時間上限（SA-196-regress-timeout，2026-12-23）。

起因：regress-acceptance.sh 原本所有腳本共用 `timeout ${REGRESS_TIMEOUT:-300}`。SA-196 的 G7（AC-196-07，互動模式 1000 回合）
單獨約 180～194 秒、高負載 278～287 秒，離 300 秒只剩約 20 秒（handoff/V0110-regress-scripts3-qa.md C 節）；
G7 自己的時限 `SA196_LIMIT_SECS`（預設 270）要提高到約 500，整支腳本上限須先放寬。

用法：
  regress_timeout.py get <TaskID｜驗收腳本路徑>
    路徑取檔名去掉 .sh／.py 為 TaskID（regress-acceptance.sh 直接傳腳本路徑）。
    stdout 一行：該腳本的上限秒數（正整數），exit 0。受測執行檔與基準執行檔（base_fails）用同一個值，
    否則基準版先逾時會被誤判為「基準也 FAIL → 既有缺口」。
    優先順序（由高到低）：
      1. 環境變數 REGRESS_TIMEOUT 明確設定為正整數 → 一律用它，清單不看（手動重跑、測試要整批同一上限）；
         設了但不是正整數 → stderr 一行警告、當作未設定。
      2. 下方 LIMITS 清單列的 TaskID → 清單值。
      3. 其他 → DEFAULT（300）。
  regress_timeout.py list
    印清單：每行 `<TaskID> <秒數> <理由>`。

外層時間上限（本單檢查結果）：推進器規則 6b 以 `setsid bash regress-acceptance.sh … &` 背景啟動，無整批 timeout；
`.regress.lock` 由本輪持有到結束，`.regress-try-<hash>` 只在 lock 空出時限制 1 小時內不重試，不會中斷執行中的回歸。
"""
import os
import sys

DEFAULT = 300

# 個別上限：一行一筆、依 TaskID 字母序插入，每筆附理由。只放需要比 DEFAULT 長的腳本。
LIMITS = {
    "D-106": (600, "舊腳本等待舊行為，可自行跑完（REGRESS-summary-20261231 R-ma-12，實測 439 秒、負載 34～61）；qa 修腳本後重量"),
    "D-114": (600, "舊腳本等待舊行為，可自行跑完（REGRESS-summary-20261231 R-ma-12，實測 378 秒、負載 34～61）；qa 修腳本後重量"),
    "D-156": (600, "舊腳本等待舊行為，可自行跑完（REGRESS-summary-20261231 R-ma-12，實測 392 秒、負載 34～61）；qa 修腳本後重量"),
    "D-184": (900, "舊腳本等待舊行為，可自行跑完（REGRESS-summary-20261231 R-ma-12，實測 666 秒、負載 34～61）；qa 修腳本後重量"),
    "D-217": (600, "舊腳本等待舊行為，可自行跑完（REGRESS-summary-20261231 R-ma-12，實測 383 秒、負載 34～61）；qa 修腳本後重量"),
    "SA-118": (900, "實測 590 秒（lead 2027-01-01 回報）"),
    "SA-196": (600, "G7 互動模式 1000 回合，高負載 278～287 秒；G7 自身時限 SA196_LIMIT_SECS 將提高到約 500 秒"),
}


def env_override(env=None):
    """REGRESS_TIMEOUT 為正整數 → 回傳該值；未設或無效 → None（無效時 stderr 警告）。"""
    raw = (os.environ if env is None else env).get("REGRESS_TIMEOUT", "")
    if raw == "":
        return None
    if raw.isdigit() and int(raw) > 0:
        return int(raw)
    print(f"REGRESS-TIMEOUT 忽略無效的 REGRESS_TIMEOUT={raw!r}，改用清單", file=sys.stderr)
    return None


def task_id_of(arg):
    b = os.path.basename(arg)
    for ext in (".sh", ".py"):
        if b.endswith(ext):
            return b[: -len(ext)]
    return b


def limit(task_id, env=None):
    o = env_override(env)
    if o is not None:
        return o
    return LIMITS.get(task_id, (DEFAULT, ""))[0]


def main(argv):
    if len(argv) == 2 and argv[0] == "get":
        print(limit(task_id_of(argv[1])))
        return 0
    if argv == ["list"]:
        for k in sorted(LIMITS):
            print(f"{k} {LIMITS[k][0]} {LIMITS[k][1]}")
        return 0
    print("用法：regress_timeout.py get <TaskID｜腳本路徑> | list", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
