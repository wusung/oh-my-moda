#!/usr/bin/env bash
# 自舉測試用沙盒：從本機 main 複製一份獨立的 repo（獨立 .git、移除 remote），
# 讓 ommd 在裡面改檔、跑 cargo、commit，不會碰到主 working tree、release 或其他 worktree。
# 用法：boot-sandbox.sh            → 先清舊沙盒（訊息印到 stderr），再建立新沙盒，最後一行印出路徑
#       boot-sandbox.sh --clean    → 只清舊沙盒
# 清理規則（independent-dev-20261227，2026-12-27：累積 213G）：交給 scripts/py/sandbox_gc.py --stamps-only，只處理 YYYYMMDD-HHMMSS 沙盒：
#   最新 SANDBOX_KEEP_MAX（預設 3）個照一般保留時數；其餘閒置 SANDBOX_CAP_IDLE_H（預設 2）小時就刪；有 pane／行程在用的不刪。
set -euo pipefail
ROOT=/home/ubuntu/Workspace/oh-my-moda
BASE=/home/ubuntu/Workspace/ommd-sandbox
mkdir -p "$BASE"

GC=(python3 -I "$(dirname "$(readlink -f "$0")")/py/sandbox_gc.py" --root "$ROOT" --base "$BASE" --stamps-only --apply)

if [ "${1:-}" = --clean ]; then "${GC[@]}" >&2; exit 0; fi
"${GC[@]}" >&2 || echo "sandbox clean 失敗（不影響建立）" >&2
d=$BASE/$(date +%Y%m%d-%H%M%S)
git clone -q --no-hardlinks --branch main "$ROOT" "$d"
git -C "$d" remote remove origin          # 沙盒內 push/fetch 無處可去
git -C "$d" switch -q -c probe
echo "SANDBOX $d（main @ $(git -C "$d" rev-parse --short HEAD)）"
