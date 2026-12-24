#!/usr/bin/env bash
# 開 review tab 審查 PR（swe 的 task PR、批次 PR 與 coordinator 的 pr/* PR；非常駐、同時最多 REVIEW_CAP 個、不佔 swe 名額；判定寫回後由推進器規則 10c 關 tab，不重啟）。
# 實作與完整規格：scripts/py/review_start.py 檔頭（2026-12-09 由 bash 改寫為 Python）。由推進器規則 10b 呼叫。
# 用法：review-start.sh <batch id | pr/<slug> | <TaskID>-…> <PR 編號> <PR head 40 位>
# 最後一行：REVIEW STARTED <pane> PR #<n> | REVIEW SKIP <原因>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
exec python3 -I "$ROOT/scripts/py/review_start.py" --root "$ROOT" "$@"
