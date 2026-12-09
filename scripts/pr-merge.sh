#!/usr/bin/env bash
# 批次分支（batch-<YYYYMMDD-HHMM>）與 coordinator 的 pr/<slug> 分支經 GitHub PR 合入 main，review 通過才合併；碰敏感路徑只審不合（等使用者在 GitHub 按 Merge）。
# 實作與完整規格（用法、模式、判定、最後一行）：scripts/py/pr_merge.py 檔頭；敏感路徑清單正本：scripts/py/pr_policy.py（2026-12-09 由 bash 改寫為 Python）。
# 用法：pr-merge.sh [--check|--status] <batch-<YYYYMMDD-HHMM>|pr/<slug>>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
exec python3 -I "$ROOT/scripts/py/pr_merge.py" --root "$ROOT" "$@"
