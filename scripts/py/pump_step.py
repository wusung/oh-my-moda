#!/usr/bin/env -S python3 -I
"""推進器單輪結束後的診斷行（coordinator-watch.sh pump_once 一行呼叫；規則正本：reference/automation.md watchdog 第 5 層）。

起因（2026-12-19）：05:24 開始的一輪 pump 跑到 06:52（約 88 分），期間主機記憶體耗盡（swap 100%、%system 93%、
  load 150～220、OOM killer 每數分鐘殺一次 litellm／python3），每個子程序都極慢；pump.sh 沒有單輪上限、
  也沒有「正在跑哪條規則」的紀錄，PR #359 核准後 90 分鐘未合併、PR 掃描 worker 也沒有重啟，事後無法判定停在哪一步。
現行：pump.sh 以 DEBUG trap 把目前執行的行號與時間寫進 $COORD/.pump/round-step（`<行號> <epoch>`）；
  pump_once 以 `timeout -k 30 $PUMP_MAX`（預設 1200 秒）執行 pump.sh，結束後呼叫本檔決定要記的 log。

用法：pump_step.py --rc <pump 結束碼> --secs <本輪秒數> --max <PUMP_MAX> [--slow <秒，預設 300>]
                    --step-file <round-step> --pump <pump.sh 路徑>
輸出（一行，或沒有輸出＝不記 log）：
  rc 124／137（timeout 結束）→ `pump 逾時（<max>s 強制結束）：停在 <步驟>`
  其他 rc≠0                  → `pump 執行失敗（exit <rc>）`（沿用 2026-12-09 的寫法）
  rc 0 且 secs ≥ slow         → `pump 本輪 <secs>s（慢，最後步驟 <步驟>）`
  <步驟>＝`規則 <編號>（pump.sh:<行號>，<n>s 前：<該行前 60 字>）`；編號取該行以上最近一個規則標題註解
  （`# <編號> …`、`# 規則 <編號>：…`）；round-step 讀不到 → `未知（沒有 round-step）`。
exit 一律 0（診斷不得影響 watchdog）。
"""
import argparse
import re
import sys
import time
from pathlib import Path

HEAD_RE = re.compile(r"^\s*#\s*(?:規則\s*)?(\d{1,2}[a-z]?(?:-pr)?)(?:\s|：|:)")
TIMEOUT_RC = (124, 137)


def rule_of(lines, ln):
    """→ 第 ln 行（1 起算）以上最近的規則編號；找不到 → '?'。"""
    for i in range(min(ln, len(lines)) - 1, -1, -1):
        m = HEAD_RE.match(lines[i])
        if m:
            return m.group(1)
    return "?"


def step_text(step_file, pump, now=None):
    try:
        ln_s, ts_s = Path(step_file).read_text(encoding="utf-8").split()[:2]
        ln, ts = int(ln_s), int(ts_s)
    except (OSError, ValueError):
        return "未知（沒有 round-step）"
    try:
        lines = Path(pump).read_text(encoding="utf-8", errors="replace").splitlines()
    except OSError:
        lines = []
    code = lines[ln - 1].strip()[:60] if 0 < ln <= len(lines) else "?"
    age = int((now if now is not None else time.time()) - ts)
    return f"規則 {rule_of(lines, ln)}（pump.sh:{ln}，{age}s 前：{code}）"


def report(rc, secs, mx, slow, step_file, pump, now=None):
    if rc in TIMEOUT_RC:
        return f"pump 逾時（{mx}s 強制結束）：停在 {step_text(step_file, pump, now)}"
    if rc != 0:
        return f"pump 執行失敗（exit {rc}）"
    if secs >= slow:
        return f"pump 本輪 {secs}s（慢，最後步驟 {step_text(step_file, pump, now)}）"
    return ""


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("--rc", type=int, required=True)
    ap.add_argument("--secs", type=int, required=True)
    ap.add_argument("--max", type=int, required=True)
    ap.add_argument("--slow", type=int, default=300)
    ap.add_argument("--step-file", required=True)
    ap.add_argument("--pump", required=True)
    try:
        a = ap.parse_args(argv)
    except SystemExit:
        return 0
    msg = report(a.rc, a.secs, a.max, a.slow, a.step_file, a.pump)
    if msg:
        print(msg)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
