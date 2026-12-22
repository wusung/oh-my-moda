#!/usr/bin/env -S python3 -I
"""ommd 畫面判讀：固定底部區（v0.10.0-rc.3 起，SA-210／REQ-207 FR-207-11、14）。

用法（stdin＝`herdr pane read <pane> --source recent --lines 40` 的原始輸出，不要先刪空白列）：
  ommd_screen.py status    印 idle｜working｜blocked｜legacy（legacy＝不是固定底部區，呼叫端走舊版判斷）
  ommd_screen.py fixedbar  固定底部區 exit 0，否則 exit 1（不印）

固定底部區由上到下（oh-my-moda-cli/src/bottom_bar.rs、bottom_bar/layout.rs compose）：
  進度列、分隔線、輸入列（可多列）、分隔線、狀態列（可多列）、模式列。
判斷（2026-12-23 SA-210-ommd-status-fixedbar；呼叫端 lib-roles.sh ommd_status、ommd-agent-report.sh）：
  1. 最後一個非空白列是模式列（render.rs fixed_bottom_status：開頭 `⏵⏵` 或 plan 模式 `⏸`，
     含 `(shift+tab to cycle) esc to interrupt <N> agents`，其後可接 goal 狀態）→ 固定底部區；否則 legacy。
  2. 由下往上找第二條整列都是 `─` 的分隔線（輸入列可多列，不用固定列數）；找不到 → working。
  3. 分隔線上一列＝進度列；再往上最後一個非空白列以 `Allow this action? [y/n]:` 結尾 → blocked
     （權限詢問印在對話區，進度列仍停在 `✻ Thinking…`；已回答 `[y/n]: y` 不算）。
  4. 進度列空白 → idle，有字 → working。
herdr 的 pane.output_matched／wait-output 逐列比對（herdr 0.9.0 實測跨列 regex 不符合），所以工作中
改由 ommd-agent-report.sh 每 5 秒重讀畫面，不訂閱（固定底部區工作中也一直顯示 `[名稱] ❯`）。
"""
import re
import sys

MODE_RE = re.compile(r"^(?:⏵⏵|⏸) .*\(shift\+tab to cycle\) esc to interrupt \d+ agents(?:\s|$)")
ASK_RE = re.compile(r"Allow this action\? \[y/n\]:$")
DIVIDER_MIN = 20   # layout.rs MIN_COLS：底部區最窄 20 欄，分隔線＝整列 ─


def _is_divider(line):
    return len(line) >= DIVIDER_MIN and set(line) == {"─"}


def _last_nonblank(lines):
    return next((i for i in range(len(lines) - 1, -1, -1) if lines[i]), -1)


def status(text):
    lines = [ln.rstrip() for ln in text.split("\n")]
    end = _last_nonblank(lines)
    if end < 0 or not MODE_RE.match(lines[end]):
        return "legacy"
    dividers = [i for i in range(end - 1, -1, -1) if _is_divider(lines[i])][:2]
    if len(dividers) < 2:
        return "working"
    top = dividers[1]
    progress = lines[top - 1] if top > 0 else ""
    ask = _last_nonblank(lines[:max(top - 1, 0)])
    if ask >= 0 and ASK_RE.search(lines[ask]):
        return "blocked"
    return "working" if progress.strip() else "idle"


def main(argv):
    if len(argv) != 2 or argv[1] not in ("status", "fixedbar"):
        print("用法：ommd_screen.py status|fixedbar < 畫面", file=sys.stderr)
        return 2
    st = status(sys.stdin.read())
    if argv[1] == "fixedbar":
        return 0 if st != "legacy" else 1
    print(st)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
