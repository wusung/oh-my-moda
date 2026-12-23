#!/usr/bin/env bash
# PM 出版計畫（一個指令完成，避免「裁決寫了、計畫檔沒建」）。release.sh 只讀 main 上已 commit 的計畫，所以每個指令都直接 commit。
#   release-plan.sh <X.Y.0|-> [排除的 TaskID…]   開放線（新功能）版號與排除（排除套用所有版號線）。新功能版號升 MINOR／MAJOR（第三碼須為 0），
#                                                  須大於所有既有版號；「-」＝不指定（自動升 MINOR）。
#   release-plan.sh --hotfix v<正式版> [TaskID…]  為用戶手上的正式版出 hotfix（任務須已在 main 驗收 Done）；不給 TaskID＝移除該系列的 Hotfix 行
#   release-plan.sh --abandon <X.Y.Z>              放棄一條待正式線（含已凍結但 rc.1 尚未成功的線；不再出 rc、不擋後面的正式版；
#                                                  任務歸下一條更新的待正式線，沒有才回開放線）；--abandon -<X.Y.Z> 取消放棄
#   release-plan.sh --skip <sha…>                  main 上不 cherry-pick 到任何主線／hotfix 的合併（取代整個「**略過：**」欄；不給 sha＝清除）。
#                                                  sha 須為 main 上的合併 commit（7～40 位）；不是任務合併（task／fix PR 或批次合併：任務／回歸／出版修正）時只警告；跨版延續直到移除
#   release-plan.sh --include <TaskID[@X.Y.Z]|sha@X.Y.Z…>
#                                                  破例歸線（取代整個「**納入：**」欄；不給＝清除）：TaskID 不寫 @ 歸最舊的待正式線；
#                                                  sha＝main 上的合併（例：DEVELOP-REGRESS-*、INTEGRATE-* 等非 <TaskID>- 分支的修正），須寫 @版號；
#                                                  task 合併的 sha 納入優先於任務歸線；不會生效（不是批次合併、該線仍不挑、不是待正式線…）→ PLAN FAIL
#   release-plan.sh --not-deliver <TaskID@X.Y.0…> <理由…>  本版不交付（每個任務一行，scripts/py/plan_undeliver.py 檢查；Deployed 拒絕）；-<TaskID@X.Y.0>＝取消
#   release-plan.sh --clear                        刪除計畫檔
# 其他欄位原樣保留。只 commit docs/releases/next.md，印 release.sh --dry-check。
# 最後一行：PLAN OK <摘要> <commit> | PLAN FAIL <原因>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
. "$(dirname "$0")/lib-release.sh"
REL=docs/releases/next.md; P=$ROOT/$REL
field() { grep -P "$(plan_re "$1")" "$P" 2>/dev/null; }
# TaskID 檢查（形狀＋在 backlog）：scripts/py/task_ids.py check（ID 文法正本；MAIN-CI-fail-<hex>、OMMD-UTF8-ERROR 等也認）
FIELDS=(版號 排除 納入 放棄 略過 Hotfix 本版不交付)
rewrite() { # <欄位> <新內容（可多行；空＝刪除該欄）>：依固定順序寫回各欄位，其餘欄位原樣保留
  local f
  { echo "# 出版計畫（PM，$(date '+%F %T')；scripts/release-plan.sh 產生）"; echo
    for f in "${FIELDS[@]}"; do if [ "$f" = "$1" ]; then [ -n "$2" ] && echo "$2"; else field "$f"; fi; done; true; } > "$P.tmp" && mv "$P.tmp" "$P"; }
merge_sha() { # <選項> <sha> → 12 位（main 上的合併 commit），否則 PLAN FAIL
  local c o=$1; shift
  [[ $1 =~ ^[0-9a-f]{7,40}$ ]] || { echo "PLAN FAIL $o 需要 7～40 位小寫 hex 的 commit sha：$1"; exit 1; }
  c=$(git -C $ROOT rev-parse -q --verify "$1^{commit}") || { echo "PLAN FAIL $1 不是 commit（或縮寫不唯一）"; exit 1; }
  git -C $ROOT merge-base --is-ancestor "$c" main || { echo "PLAN FAIL $1 不在 main 上"; exit 1; }
  is_merge "$c" || { echo "PLAN FAIL $1 不是合併 commit（只能指定 main 上的合併）"; exit 1; }
  git -C $ROOT rev-parse --short=12 "$c"; }
commit() { git -C $ROOT add -- "$REL" && git -C $ROOT commit -q -m "release plan: $1" -- "$REL" || { echo "PLAN FAIL commit 失敗"; exit 1; }
  echo "release.sh --dry-check：$(bash "$ROOT/scripts/release.sh" --dry-check 2>&1 | tail -1)"; echo "PLAN OK $1 $(git -C $ROOT log -1 --format=%h)"; }

case "${1:-}" in
  --clear)
    git -C $ROOT rm -q "$REL" 2>/dev/null && git -C $ROOT commit -q -m "release plan: 清除計畫" -- "$REL" && { echo "PLAN OK cleared $(git -C $ROOT log -1 --format=%h)"; exit 0; }
    echo "PLAN FAIL 沒有計畫檔可清除"; exit 1 ;;
  --hotfix)
    base=${2:-}; base=${base#v}; shift; [ $# -gt 0 ] && shift
    [[ $base =~ $SEMVER_RE ]] && git -C $ROOT rev-parse -q --verify "refs/tags/v$base" >/dev/null || { echo "PLAN FAIL --hotfix 需要既有正式版 v<X.Y.Z>：${base:-（空）}"; exit 1; }
    ids=(); for x in "$@"; do x=${x//,/}; [ -n "$x" ] && ids+=("$x"); done; [ ${#ids[@]} -eq 0 ] || python3 -I "$ROOT/scripts/py/task_ids.py" check "$BACKLOG" "${ids[@]}" || exit 1
    nd=""; for x in "${ids[@]}"; do [ "$(task_status "$x")" = Done ] || nd+="$x "; done
    [ -z "$nd" ] || echo "（注意：${nd% } 尚未 Done，release.sh 會等它在 main 驗收 Done 才出 hotfix）"
    ser=${base%.*}
    hot=$(field Hotfix | grep -vP "$(plan_re Hotfix)\s*v?${ser//./\\.}\.\d+\b")   # 同系列只留一行
    [ ${#ids[@]} -gt 0 ] && hot=$(printf '%s\n%s' "$hot" "**Hotfix：** v$base ${ids[*]}" | grep .)
    rewrite Hotfix "$hot"
    commit "hotfix v$base ${ids[*]:-（移除）}" ;;
  --skip)
    shift; ss=()
    for x in "$@"; do x=${x//,/}; [ -n "$x" ] || continue; c=$(merge_sha --skip "$x") || { echo "$c"; exit 1; }
      [ -n "$(batch_merges | awk -v c="$c" 'index($1, c)==1')" ] || echo "（注意：$x 不是 main 上的批次合併（任務／回歸／出版修正），release.sh 本來就不會挑它，略過沒有作用）"
      ss+=("$c"); done
    rewrite 略過 "${ss[*]:+**略過：** ${ss[*]}}"
    commit "略過 ${ss[*]:-（清除）}" ;;
  --include)
    shift; ii=()
    for x in "$@"; do x=${x//,/}; [ -n "$x" ] || continue
      if [[ $x =~ ^([A-Z][A-Za-z0-9.-]*)(@([0-9]+\.[0-9]+\.[0-9]+))?$ ]]; then python3 -I "$ROOT/scripts/py/task_ids.py" check "$BACKLOG" "${BASH_REMATCH[1]}" || exit 1; ii+=("$x")
      elif [[ $x =~ ^([0-9a-f]{7,40})@([0-9]+\.[0-9]+\.[0-9]+)$ ]]; then v=${BASH_REMATCH[2]}; c=$(merge_sha --include "${BASH_REMATCH[1]}") || { echo "$c"; exit 1; }; ii+=("$c@$v")
      else echo "PLAN FAIL --include 需要 <TaskID>[@X.Y.Z] 或 <main 合併 sha>@X.Y.Z：$x"; exit 1; fi
      v=${x#*@}; [ "$v" = "$x" ] || [ -n "$(git -C $ROOT tag -l "v$v-rc.*")" ] || cut_record "$v" >/dev/null || echo "（注意：v$v 還沒切 release 分支，不是待正式線；納入要等它切分支（凍結）才生效）"
    done
    python3 -I "$ROOT/scripts/py/release_include.py" --root "$ROOT" --plan "$P" "${ii[@]}" || exit 1   # sha 納入不會生效 → PLAN FAIL（不回靜默的 PLAN OK）
    rewrite 納入 "${ii[*]:+**納入：** ${ii[*]}}"
    commit "納入 ${ii[*]:-（清除）}" ;;
  --not-deliver)
    shift; nd=$(python3 -I "$ROOT/scripts/py/plan_undeliver.py" set --root "$ROOT" --backlog "$BACKLOG" --plan "$P" "$@") || { echo "$nd"; exit 1; }
    rewrite 本版不交付 "$nd"; commit "本版不交付 $*" ;;
  --abandon)
    a=${2:-}; undo=""; [[ $a == -* ]] && { undo=1; a=${a#-}; }; a=${a#v}
    [[ $a =~ $SEMVER_RE ]] || { echo "PLAN FAIL --abandon 需要版號 X.Y.Z：${2:-（空）}"; exit 1; }
    cur=$(plan_field 放棄 | grep -oP '\d+\.\d+\.\d+' | grep -vxF "$a")
    [ -n "$undo" ] || { { git -C $ROOT tag -l "v$a-rc.*" | grep -q . || cut_record "$a" >/dev/null; } && ! git -C $ROOT rev-parse -q --verify "refs/tags/v$a" >/dev/null \
      || { echo "PLAN FAIL v$a 不是待正式線（沒有 rc、沒有切點紀錄，或已是正式版）"; exit 1; }; cur=$(printf '%s\n%s' "$cur" "$a"); }
    cur=$(grep . <<<"$cur" | sort -uV | paste -sd' ')
    rewrite 放棄 "${cur:+**放棄：** $cur}"
    commit "$([ -n "$undo" ] && echo 取消放棄 || echo 放棄) v$a" ;;
  *)
    ver=${1:-}; shift || true
    if [ "$ver" = - ]; then vline=""; else
      [[ $ver =~ ^[0-9]+\.[0-9]+\.0$ ]] || { echo "PLAN FAIL 新功能版號須為 X.Y.0（升 MINOR／MAJOR；hotfix 用 --hotfix）或 -：${ver:-（空）}"; exit 1; }
      maxv=0.0.0; for v in $(known_versions); do vgt "$v" "$maxv" && maxv=$v; done   # 含凍結線（切點紀錄）
      vgt "$ver" "$maxv" || { echo "PLAN FAIL v$ver 不大於既有最大版號 v$maxv"; exit 1; }
      vline="**版號：** $ver"; fi
    ids=(); for x in "$@"; do x=${x//,/}; [ -n "$x" ] || continue; python3 -I "$ROOT/scripts/py/task_ids.py" check "$BACKLOG" "$x" || exit 1
      [ -n "$(task_merges_of "$x")" ] || echo "（注意：$x 在 main 上沒有批次合併「Merge branch '$x-…' into batch-…」，排除不會生效）"
      ids+=("$x"); done
    rewrite 版號 "$vline"; rewrite 排除 "**排除：** ${ids[*]:-}"
    commit "${ver/#-/自動版號} 排除 ${ids[*]:-無}" ;;
esac
