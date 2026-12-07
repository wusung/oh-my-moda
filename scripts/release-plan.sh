#!/usr/bin/env bash
# PM 出版計畫（一個指令完成，避免「裁決寫了、計畫檔沒建」）。2026-12-07 起多版號線（handoff/MULTI-LINE-RELEASE-design-lead-pm.md）：
#   release-plan.sh <X.Y.0|-> [排除的 TaskID…]   開放線（新功能）版號與排除（排除套用所有版號線）。新功能版號升 MINOR／MAJOR（第三碼須為 0），
#                                                  須大於所有既有版號；「-」＝不指定（自動升 MINOR）。
#   release-plan.sh --hotfix v<正式版> [TaskID…]  為用戶手上的正式版出 hotfix（任務須已在 main 驗收 Done）；不給 TaskID＝移除該系列的 Hotfix 行
#   release-plan.sh --abandon <X.Y.Z>              放棄一條待正式線（不再出 rc、不擋後面的正式版）；--abandon -<X.Y.Z> 取消放棄
#   release-plan.sh --clear                        刪除計畫檔
# 其他欄位（**納入：**、**Hotfix：**、**放棄：**）原樣保留。只 commit docs/releases/next.md，印 release.sh --dry-check。
# 最後一行：PLAN OK <摘要> <commit> | PLAN FAIL <原因>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
. "$(dirname "$0")/lib-release.sh"
REL=docs/releases/next.md; P=$ROOT/$REL
field() { grep -P "$(plan_re "$1")" "$P" 2>/dev/null; }
check_ids() { local x; for x in "$@"; do [[ $x =~ ^[A-Z]+-[0-9]+[a-z]?$ ]] || { echo "PLAN FAIL TaskID 格式不符：$x"; exit 1; }
  grep -qP "^\|\s*$x\s*\|" "$BACKLOG" || { echo "PLAN FAIL $x 不在 backlog"; exit 1; }; done; }
write() { # 依固定順序寫回各欄位（空的省略）
  { echo "# 出版計畫（PM，$(date '+%F %T')；scripts/release-plan.sh 產生）"; echo
    for l in "$@"; do [ -n "$l" ] && echo "$l"; done; true; } > "$P"; }
commit() { git -C $ROOT add -- "$REL" && git -C $ROOT commit -q -m "release plan: $1" -- "$REL" || { echo "PLAN FAIL commit 失敗"; exit 1; }
  echo "release.sh --dry-check：$(bash "$ROOT/scripts/release.sh" --dry-check 2>&1 | tail -1)"; echo "PLAN OK $1 $(git -C $ROOT log -1 --format=%h)"; }

case "${1:-}" in
  --clear)
    git -C $ROOT rm -q "$REL" 2>/dev/null && git -C $ROOT commit -q -m "release plan: 清除計畫" -- "$REL" && { echo "PLAN OK cleared $(git -C $ROOT log -1 --format=%h)"; exit 0; }
    echo "PLAN FAIL 沒有計畫檔可清除"; exit 1 ;;
  --hotfix)
    base=${2:-}; base=${base#v}; shift; [ $# -gt 0 ] && shift
    [[ $base =~ $SEMVER_RE ]] && git -C $ROOT rev-parse -q --verify "refs/tags/v$base" >/dev/null || { echo "PLAN FAIL --hotfix 需要既有正式版 v<X.Y.Z>：${base:-（空）}"; exit 1; }
    ids=(); for x in "$@"; do x=${x//,/}; [ -n "$x" ] && ids+=("$x"); done; [ ${#ids[@]} -eq 0 ] || check_ids "${ids[@]}"
    nd=""; for x in "${ids[@]}"; do [ "$(task_status "$x")" = Done ] || nd+="$x "; done
    [ -z "$nd" ] || echo "（注意：${nd% } 尚未 Done，release.sh 會等它在 main 驗收 Done 才出 hotfix）"
    ser=${base%.*}
    hot=$(field Hotfix | grep -vP "$(plan_re Hotfix)\s*v?${ser//./\\.}\.\d+\b")   # 同系列只留一行
    [ ${#ids[@]} -gt 0 ] && hot=$(printf '%s\n%s' "$hot" "**Hotfix：** v$base ${ids[*]}" | grep .)
    write "$(field 版號)" "$(field 排除)" "$(field 納入)" "$(field 放棄)" "$hot"
    commit "hotfix v$base ${ids[*]:-（移除）}" ;;
  --abandon)
    a=${2:-}; undo=""; [[ $a == -* ]] && { undo=1; a=${a#-}; }; a=${a#v}
    [[ $a =~ $SEMVER_RE ]] || { echo "PLAN FAIL --abandon 需要版號 X.Y.Z：${2:-（空）}"; exit 1; }
    cur=$(plan_field 放棄 | grep -oP '\d+\.\d+\.\d+' | grep -vxF "$a")
    [ -n "$undo" ] || { git -C $ROOT tag -l "v$a-rc.*" | grep -q . && ! git -C $ROOT rev-parse -q --verify "refs/tags/v$a" >/dev/null || { echo "PLAN FAIL v$a 不是待正式線（沒有 rc 或已是正式版）"; exit 1; }; cur=$(printf '%s\n%s' "$cur" "$a"); }
    cur=$(grep . <<<"$cur" | sort -uV | paste -sd' ')
    write "$(field 版號)" "$(field 排除)" "$(field 納入)" "${cur:+**放棄：** $cur}" "$(field Hotfix)"
    commit "$([ -n "$undo" ] && echo 取消放棄 || echo 放棄) v$a" ;;
  *)
    ver=${1:-}; shift || true
    if [ "$ver" = - ]; then vline=""; else
      [[ $ver =~ ^[0-9]+\.[0-9]+\.0$ ]] || { echo "PLAN FAIL 新功能版號須為 X.Y.0（升 MINOR／MAJOR；hotfix 用 --hotfix）或 -：${ver:-（空）}"; exit 1; }
      maxv=0.0.0; for v in $(git -C $ROOT tag -l 'v*' | grep -oP '^v\K\d+\.\d+\.\d+'); do vgt "$v" "$maxv" && maxv=$v; done
      vgt "$ver" "$maxv" || { echo "PLAN FAIL v$ver 不大於既有最大版號 v$maxv"; exit 1; }
      vline="**版號：** $ver"; fi
    ids=(); for x in "$@"; do x=${x//,/}; [ -n "$x" ] || continue; check_ids "$x"
      git -C $ROOT log --merges --format=%h --grep "^Merge branch '$x-" -1 main | grep -q . || echo "（注意：$x 在 main 上沒有「Merge branch '$x-…'」合併，排除不會生效）"
      ids+=("$x"); done
    write "$vline" "**排除：** ${ids[*]:-}" "$(field 納入)" "$(field 放棄)" "$(field Hotfix)"
    commit "${ver/#-/自動版號} 排除 ${ids[*]:-無}" ;;
esac
