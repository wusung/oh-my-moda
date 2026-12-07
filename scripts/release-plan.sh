#!/usr/bin/env bash
# PM 定版號與排除（一個指令完成，避免「裁決寫了、計畫檔沒建」——2026-12-07 PM 裁決排除 8 個 Redo 任務，但沒建 next.md，rc.2 照全部任務出版）。
# 用法：release-plan.sh <X.Y.Z> [排除的 TaskID…]   ｜ release-plan.sh --clear（刪除計畫，回到自動 PATCH）
# 做：驗證版號（大於最新正式版）與 TaskID（backlog 有、且在 main 上有合併）→ 寫 docs/releases/next.md → 只 commit 這個檔 → 印出 release.sh --dry-check 結果
# 最後一行：PLAN OK v<版號> 排除:<…> <commit> | PLAN FAIL <原因>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
PLAN=docs/releases/next.md
if [ "${1:-}" = --clear ]; then
  git -C $ROOT rm -q "$PLAN" 2>/dev/null && git -C $ROOT commit -q -m "release plan: 清除計畫（回到自動 PATCH）" -- "$PLAN" && { echo "PLAN OK cleared $(git -C $ROOT log -1 --format=%h)"; exit 0; }
  echo "PLAN FAIL 沒有計畫檔可清除"; exit 1; fi
ver=${1:-}; shift || true
[[ $ver =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "PLAN FAIL 版號格式應為 X.Y.Z：${ver:-（空）}"; exit 1; }
lf=$(git -C $ROOT tag -l 'v*' | grep -xP 'v\d+\.\d+\.\d+' | sort -V | tail -1); lf=${lf:-v0.0.0}
[ "$(printf '%s\n%s\n' "${lf#v}" "$ver" | sort -V | tail -1)" = "$ver" ] && [ "$ver" != "${lf#v}" ] || { echo "PLAN FAIL v$ver 不大於最新正式版 $lf"; exit 1; }
ids=(); for x in "$@"; do x=${x//,/}; [ -n "$x" ] || continue
  grep -qP "^\|\s*$x\s*\|" "$BACKLOG" || { echo "PLAN FAIL $x 不在 backlog"; exit 1; }
  git -C $ROOT log --merges --format=%h --grep "^Merge branch '$x-" -1 main | grep -q . || echo "（注意：$x 在 main 上沒有「Merge branch '$x-…'」合併，排除不會生效）"
  ids+=("$x"); done
{ echo "# 出版計畫（PM，$(date '+%F %T')；scripts/release-plan.sh 產生）"; echo
  echo "**版號：** $ver"; echo "**排除：** ${ids[*]:-}"; } > "$ROOT/$PLAN"
git -C $ROOT add -- "$PLAN" && git -C $ROOT commit -q -m "release plan: v$ver 排除 ${ids[*]:-無}" -- "$PLAN" || { echo "PLAN FAIL commit 失敗"; exit 1; }
h=$(git -C $ROOT log -1 --format=%h)
echo "release.sh --dry-check：$(bash "$ROOT/scripts/release.sh" --dry-check 2>&1 | tail -1)"
echo "PLAN OK v$ver 排除:${ids[*]:-無} $h"
