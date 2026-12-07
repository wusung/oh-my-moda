#!/usr/bin/env bash
# 出版：多版號線並行＋舊正式版 hotfix（使用者 2026-12-07：「併行做 0.1.5，但要在 0.1.4 正式版出後 rebase 到 0.1.5」
#   「不是只有這2個版本，而是本來就可以多版本出版的作法」「而且還要考慮 hotfix 。舊版，用戶手上的版本的」；
#   lead／PM 裁決 handoff/MULTI-LINE-RELEASE-design-lead-pm.md：新功能升 MINOR、hotfix 升 PATCH、hotfix 支援最近 2 個正式版、
#   正式版不限每天數量但依序、新版號線沿用候選版最短間隔、驗收在主執行檔做、舊線只跑回歸）。
#
# 版號線：
#   待正式線（mainline）：已出 rc、尚未打正式版的版號（計畫檔 **放棄：** 列出的除外），可同時多條。
#     任務第一次出現在哪條線的 rc（報告「- 任務：」），就屬於那條線；已打正式版的任務之後的修正屬於「已出版任務」，所有線都納入。
#     每條線從 main 切 release/v<版號>，revert「屬於更新的線＋尚未歸屬」的任務（報告「- 凍結排除：」）＋計畫排除 → build＋test → rc。
#     新線一定包含舊線的任務與修正（修正先進 main）；舊線打正式版後立即讓其餘待正式線重出 rc（rebase）。
#   開放線：尚未歸屬的新任務。版號＝計畫檔「**版號：**」（須為 X.Y.0、大於所有既有版號），否則自動升 MINOR。
#     出了 rc.1 就成為待正式線；新開一條線的最短間隔＝候選版最短間隔（以最近一次新線的 rc.1 起算）。
#   hotfix 線：計畫檔「**Hotfix：** v<正式版> <TaskID…>」（可多行）。<正式版> 須是該系列（X.Y）最新的主線正式版，且屬最近 HOTFIX_SUPPORT 個主線正式版的系列；
#     從該系列最新正式版 tag 切 hotfix/v<X.Y.Z+1>，依合入順序 cherry-pick 任務在 main 上的合併（任務須已 Done）；
#     衝突時 swe 從該正式版 tag 開 <TaskID>-backport-v<X.Y.Z+1> 分支做 backport，release.sh 改合併該分支。
# 部署：最新一條主線的 rc＝主執行檔（qa 驗收在此）；較舊主線與 hotfix 裝到 ~/.local/state/oh-my-moda/lines/v<版號>/（回歸用）。
# 旗標（repo 外）：~/.local/state/oh-my-moda/release/hold（暫停出版與正式版）、rebase（正式版後重出）、hotfix-lines（hotfix 版號帳本）。
# 用法：release.sh | --dry-check | --lines（唯讀）| --promote-check（唯讀）| --promote [--now]
# 最後一行：RELEASE PASS <rc…> | RELEASE FAIL <rc…> | RELEASE SKIP <原因> | RELEASE WOULD-RUN <rc…> main <hash>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
. "$(dirname "$0")/lib-release.sh"
say() { echo "== $*"; log release "$*"; }
CODE=("$RS/crates" "$RS/Cargo.toml" "$RS/Cargo.lock")
CAD=$ROOT/docs/releases/cadence.md
RELEASE_MIN_INTERVAL=${RELEASE_MIN_INTERVAL:-$(( $(plan_field 候選版最短間隔（分鐘） "$CAD" | grep -oP '^\d+' || echo 120) * 60 ))}
PROMOTE_AFTER=${PROMOTE_AFTER:-$(plan_field 正式版時間（每天幾點後） "$CAD" | grep -oP '^\d+' || echo 18)}
PROMOTE_MAX=${PROMOTE_MAX:-$(plan_field 每天正式版上限 "$CAD" | grep -oP '^\d+' || echo 0)}   # 0＝不限（裁決 #3：只限依序）
HOTFIX_SUPPORT=${HOTFIX_SUPPORT:-$(plan_field 'Hotfix 支援正式版數' "$CAD" | grep -oP '^\d+' || echo 2)}
M=$(git -C $ROOT rev-parse --short main)
g() { git -C $ROOT "$@"; }
last_rc() { g tag -l "v$1-rc.*" | sort -V | tail -1; }
tag_ts()  { g for-each-ref --format='%(creatordate:unix)' "refs/tags/$1"; }
in_backlog() { grep -xF -f <(grep -oP '^\|\s*\K[A-Z]+-[0-9]+[a-z]?(?=\s*\|)' "$BACKLOG" | sort -u); }
uniq_ids() { tr ' ' '\n' | grep -oP "$TASK_RE" | sort -u | paste -sd' '; }
minus()    { comm -23 <(tr ' ' '\n' <<<"$1" | grep . | sort -u) <(tr ' ' '\n' <<<"$2" | grep . | sort -u) | paste -sd' '; }
has()      { [[ " $1 " == *" $2 "* ]]; }
rc_field() { grep -oP "^- $2：\K.*" "$ROOT/docs/releases/$1.md" 2>/dev/null | sed -E 's/（.*$//' | uniq_ids; }   # <rc tag> <欄位>
is_final() { g rev-parse -q --verify "refs/tags/v$1" >/dev/null; }

FINALS=$(g tag -l 'v*' | grep -oP '^v\K\d+\.\d+\.\d+$' | sort -V)
MFINALS=$(for f in $FINALS; do is_hotfix "$f" || echo "$f"; done)
lastfinal=$(tail -1 <<<"$MFINALS"); lastfinal=v${lastfinal:-0.1.0}
RCVERS=$(g tag -l 'v*-rc.*' | grep -oP '^v\K\d+\.\d+\.\d+(?=-rc\.\d+$)' | sort -uV)
ABANDON=$(plan_field 放棄 | grep -oP '\d+\.\d+\.\d+' | paste -sd' ')
PENDING=$(for x in $RCVERS; do is_final "$x" || is_hotfix "$x" || has "$ABANDON" "$x" || ! vgt "$x" "${lastfinal#v}" || echo "$x"; done | paste -sd' ')
HOTPEND=$(for x in $RCVERS; do is_final "$x" || ! is_hotfix "$x" || echo "$x"; done | paste -sd' ')
excl=$(plan_field 排除 | uniq_ids)
INCL=$(plan_field 納入 | grep -oP "$TASK_RE(@[0-9]+\.[0-9]+\.[0-9]+)?" | paste -sd' ')
first_pending=${PENDING%% *}; newest_pending=${PENDING##* }

# ── 任務歸屬 ─────────────────────────────────────────────────────────────
declare -A OWNER=()
for v in $PENDING; do
  own=$( { grep -hoP '^- 任務：\K.*' "$ROOT"/docs/releases/v$v-rc.*.md 2>/dev/null
           for tok in $INCL; do t=${tok%@*}; tv=${tok#*@}; [ "$tok" = "$t" ] && tv=$first_pending; [ "$tv" = "$v" ] && echo "$t"; done; } | uniq_ids)
  for t in $own; do [ -n "${OWNER[$t]:-}" ] || OWNER[$t]=$v; done
done
# 已出版任務：打成正式版的 rc 列出的任務（其後的修正屬修補，所有線都納入，不 revert）
SHIPPED=$(for f in $MFINALS; do r=$(last_rc "$f"); [ -n "$r" ] && rc_field "$r" 任務; done | uniq_ids)
# 上一個正式版延後的任務（當時被排除或凍結排除，合併在 lastfinal 歷史裡但已 revert，lastfinal..main 看不到）：讀打成正式版的那個 rc
lr=$(last_rc "${lastfinal#v}"); prev_excl=$( [ -n "$lr" ] && { rc_field "$lr" 排除; rc_field "$lr" 凍結排除; } | uniq_ids)
SHIPPED=$(minus "$SHIPPED" "$prev_excl")
ALL=$( { g log --full-history "$lastfinal..main" --no-merges --format='%s' -- "${CODE[@]}" | grep -oP "$TASK_RE"; tr ' ' '\n' <<<"$prev_excl"; } | grep . | sort -u | in_backlog | paste -sd' ')
UNASSIGNED=$(for t in $ALL; do [ -n "${OWNER[$t]:-}" ] || has "$SHIPPED $(plan_all Hotfix | grep -oP "$TASK_RE" | paste -sd' ')" "$t" || echo "$t"; done | paste -sd' '); UNASSIGNED=$(minus "$UNASSIGNED" "$excl")
HFTASKS=$(plan_all Hotfix | grep -oP "$TASK_RE" | uniq_ids)   # hotfix 的修正也要進所有更新的線（用戶升級後不能消失）
FIXES=$(for t in $ALL; do [ -z "${OWNER[$t]:-}" ] && { has "$SHIPPED" "$t" || has "$HFTASKS" "$t"; } && echo "$t"; done | paste -sd' '); FIXES=$(minus "$FIXES" "$excl")
# 開放線版號：計畫（X.Y.0 且大於所有既有版號）或自動 MINOR
maxv=0.0.0; for v in $(g tag -l 'v*' | grep -oP '^v\K\d+\.\d+\.\d+'); do vgt "$v" "$maxv" && maxv=$v; done
OPEN=$(plan_field 版號 | grep -oP '^v?\K[0-9]+\.[0-9]+\.0\b'); OSRC="PM 計畫 $PLAN"
if [ -z "$OPEN" ] || ! vgt "$OPEN" "$maxv"; then IFS=. read -r MA MI _ <<<"$maxv"; OPEN=$MA.$((MI+1)).0; OSRC="自動 MINOR（最大版號 v$maxv）"; fi

# line_calc <ver> <pending|open>：IDS（本線任務）PRIOR（含前版任務與已出版任務的修正）REV（revert）FEXCL（延到更新版號線）
line_calc() {
  local v=$1 t newer=""
  if [ "$2" = open ]; then IDS=$UNASSIGNED; PRIOR=$(minus "${!OWNER[*]} $FIXES" "$excl"); FEXCL=""; REV=$excl; return; fi
  IDS=""; PRIOR="$FIXES "
  for t in "${!OWNER[@]}"; do
    if [ "${OWNER[$t]}" = "$v" ]; then IDS+="$t "; elif vgt "$v" "${OWNER[$t]}"; then PRIOR+="$t "; else newer+="$t "; fi
  done
  IDS=$(minus "$IDS" "$excl"); PRIOR=$(minus "$PRIOR" "$excl")
  FEXCL=$(minus "$newer $UNASSIGNED" "$excl"); REV=$(uniq_ids <<<"$excl $FEXCL")
}
stamp_for() { # <X.Y.Z-rc.N> → 「<semver> <hash> <執行檔> <紀錄檔>」（主執行檔或並行槽，且通過驗證），沒部署則空
  local dj r; for dj in "$MAIN_STAMP" "$LINES/v${1%-rc.*}/deployed.json"; do r=$(stamp_ok "$dj") && [ "${r%% *}" = "$1" ] && { echo "$r $dj"; return; }; done; }

# ── --lines：唯讀列出各線 ─────────────────────────────────────────────────
if [ "${1:-}" = --lines ]; then
  for v in $PENDING; do line_calc "$v" pending; r=$(last_rc "$v"); s=$(stamp_for "${r#v}")
    echo "LINE $v mainline last=$r slot=$([ "$v" = "$newest_pending" ] && echo primary || echo side) deployed=$([ -n "$s" ] && awk '{print ($4 ~ /\/lines\//) ? "side" : "primary"}' <<<"$s" || echo no) tasks=${IDS// /,} prior=$(wc -w <<<"$PRIOR") deferred=${FEXCL// /,}"; done
  [ -n "$UNASSIGNED" ] && { line_calc "$OPEN" open; echo "LINE $OPEN open last=- slot=primary deployed=no tasks=${IDS// /,} prior=$(wc -w <<<"$PRIOR") deferred="; }
  for v in $HOTPEND; do r=$(last_rc "$v"); echo "LINE $v hotfix last=$r slot=side deployed=$([ -n "$(stamp_for "${r#v}")" ] && echo side || echo no) tasks=$(rc_field "$r" 任務 | tr ' ' ',') prior=0 deferred="; done
  echo "LINES pending=${PENDING:-無} open=v$OPEN hotfix=${HOTPEND:-無} lastfinal=$lastfinal abandoned=${ABANDON:-無}"; exit 0
fi

# ── 正式版 ──────────────────────────────────────────────────────────────
#   主線：只打最舊的待正式線（依序）；條件：①最新 rc 已部署（通過驗證）②最新 rc 是依目前計畫的排除建置 ③回歸沒有新失敗 ④任務皆 Done／Redo
#        ⑤已過 PROMOTE_AFTER 點、今天主線正式版數未達上限（0＝不限）。hotfix：①③＋任務皆 Done＋時間窗（不受每日上限）。
promote_check() { # <版號> <mainline|hotfix> → 「OK <rc> <hash>」或「WAIT／SKIP 原因」
  local v=$1 SV s H rt i st open="" ids
  SV=$(last_rc "$v"); SV=${SV#v}; [ -n "$SV" ] || { echo "SKIP v$v 沒有候選版"; return; }
  s=$(stamp_for "$SV"); [ -n "$s" ] || { echo "SKIP v$SV 尚未部署（主執行檔與並行槽都不是它，或部署紀錄驗證不過）"; return; }
  H=$(awk '{print $2}' <<<"$s")
  [ "$2" = hotfix ] || [ "$(rc_field "v$SV" 排除)" = "$excl" ] || { echo "WAIT v$SV 的排除（$(rc_field "v$SV" 排除 | sed 's/^$/無/')）與目前計畫（${excl:-無}）不同，等依目前計畫建置的候選版"; return; }
  rt=$(g show "main:$RS/docs/bootstrap/regress-$H.md" 2>/dev/null | tail -1)
  [ -n "$rt" ] || { echo "WAIT v$SV（$H）的回歸還沒跑完"; return; }
  [[ $rt == "REGRESS PASS" || $rt == *"新出現：無）" ]] || { echo "WAIT v$SV 回歸有新失敗（$rt），等 triage 修正後的候選版"; return; }
  ids=$(rc_field "v$SV" 任務)
  for i in $ids; do st=$(task_status "$i")
    if [ "$2" = hotfix ]; then [ "$st" = Done ] || open+="$i "; else [[ $st == Done || $st == Redo ]] || open+="$i "; fi; done
  [ -z "$open" ] || { echo "WAIT v$v 任務尚未$([ "$2" = hotfix ] && echo " Done" || echo "驗收判定")：${open% }"; return; }
  echo "OK $SV $H"; }
promote_window() { # 主線時間窗與每日上限 → 空字串＝可打，否則印 WAIT 原因
  [ "$(date +%-H)" -ge "$PROMOTE_AFTER" ] || { echo "WAIT 每天 $PROMOTE_AFTER:00 後才打正式版"; return; }
  [ "$PROMOTE_MAX" -gt 0 ] || return 0
  local n; n=$(for f in $MFINALS; do g for-each-ref --format='%(creatordate:short)' "refs/tags/v$f"; done | grep -cx "$(date +%F)")
  [ "$n" -lt "$PROMOTE_MAX" ] || echo "WAIT 今天已打 $n 個主線正式版（上限 $PROMOTE_MAX）"; }
do_promote() { # <版號> <rc> <hash> <mainline|hotfix>
  local FV=$1 SV=$2 kind=$4 REL=$RS/docs/bootstrap/regress-$3.md ids PF=() pv hf="" note=""
  [ "$kind" = hotfix ] && hf="（hotfix）"; [ "$kind" = mainline ] && note="其餘待正式版號線將以 v$FV 為基礎重出候選版（rebase）。"
  ids=$(rc_field "v$SV" 任務)
  OMMD_RELEASE_TAG=1 g tag -a "v$FV" -m "ommd v$FV 正式版$hf（候選版 v$SV；回歸 $REL）" "v$SV^{commit}" || { echo "PROMOTE FAIL 打 tag v$FV 失敗"; return 1; }
  log release "正式版 v$FV ← v$SV（$3，$kind）"
  printf '\n- 正式版 v%s（%s）：回歸 %s 沒有新失敗，任務皆已判定（%s）\n' "$FV" "$(date '+%F %T')" "$REL" "$ids" >> "$ROOT/docs/releases/v$SV.md"
  PF=("docs/releases/v$SV.md")
  if [ "$kind" = mainline ] && [ -f "$PLAN" ]; then
    cp -p "$PLAN" "$ROOT/docs/releases/v$FV-plan.md"; g add -- "docs/releases/v$FV-plan.md"; PF+=("docs/releases/v$FV-plan.md")
    pv=$(plan_field 版號 | grep -oP '[0-9]+\.[0-9]+\.[0-9]+')
    if [ -n "$pv" ] && ! vgt "$pv" "$FV"; then grep -vP "$(plan_re 版號)" "$PLAN" > "$PLAN.tmp" && mv "$PLAN.tmp" "$PLAN"; PF+=(docs/releases/next.md); fi   # 版號用完；排除／Hotfix 保留
  fi
  g commit -q -m "release: 正式版 v$FV（候選版 v$SV）" -- "${PF[@]}" >/dev/null 2>&1 || true
  [ "$kind" = mainline ] && echo "$FV" > "$RFLAGS/rebase"
  setsid bash $ROOT/scripts/push-remote.sh >"$COORD/push-last.log" 2>&1 </dev/null 9>&- &
  command herdr agent prompt "${RESIDENT[lead]}" "正式版 v$FV$hf：候選版 v$SV 回歸沒有新失敗、任務皆已判定，已打 tag v$FV。$note$NS" >/dev/null 2>&1
  command herdr agent prompt "${RESIDENT[pm]}" "正式版 v$FV$hf 已打（候選版 v$SV）。請照 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-NOTES-procedure-pm.md 在 changelog 補正式版標記。$NS" >/dev/null 2>&1
  echo "PROMOTE PASS v$FV $3"; }

if [ "${1:-}" = --promote-check ]; then   # 唯讀（release-status.sh 用）
  for v in $HOTPEND; do r=$(promote_check "$v" hotfix); [[ $r == OK* ]] && [ "$(date +%-H)" -lt "$PROMOTE_AFTER" ] && r="WAIT 每天 $PROMOTE_AFTER:00 後才打正式版"; echo "PCHECK $v hotfix $r"; done
  [ -z "$first_pending" ] && { echo "PCHECK - mainline SKIP 沒有待正式的主線版號"; exit 0; }
  r=$(promote_check "$first_pending" mainline); w=$(promote_window)
  [[ $r == OK* && -n $w ]] && r=$w
  echo "PCHECK $first_pending mainline $r"; exit 0
fi
if [ "${1:-}" = --promote ]; then
  [ -f "$RFLAGS/hold" ] && { echo "PROMOTE SKIP 出版暫停中（$RFLAGS/hold）"; exit 0; }
  exec 9>"$COORD/.release.lock"; flock -n 9 || { echo "PROMOTE SKIP 出版進行中"; exit 0; }
  NOW=${2:-}; res=""
  if [ "$NOW" = --now ] || [ "$(date +%-H)" -ge "$PROMOTE_AFTER" ]; then   # hotfix：同樣等時間窗，但不受每日上限（裁決 B／#3）
    for v in $HOTPEND; do r=$(promote_check "$v" hotfix); if [[ $r == OK* ]]; then read -r _ sv h <<<"$r"; res+="$(do_promote "$v" "$sv" "$h" hotfix | tail -1)；"; fi; done; fi
  [ -n "$first_pending" ] || { echo "${res}PROMOTE SKIP 沒有待正式的主線版號"; exit 0; }
  r=$(promote_check "$first_pending" mainline)
  if [[ $r == OK* ]] && [ "$NOW" != --now ]; then w=$(promote_window); [ -n "$w" ] && r=$w; fi
  if [[ $r == OK* ]]; then read -r _ sv h <<<"$r"; echo "$res$(do_promote "$first_pending" "$sv" "$h" mainline | tail -1)"; exit 0; fi
  echo "${res}PROMOTE ${r}"; exit 0
fi

# ── 出版 ─────────────────────────────────────────────────────────────────
DRY=""; [ "${1:-}" = --dry-check ] && DRY=1
[ -f "$RFLAGS/hold" ] && { echo "RELEASE SKIP 出版暫停中（$RFLAGS/hold：$(head -1 "$RFLAGS/hold")）"; exit 0; }
[ -n "$DRY" ] || { exec 9>"$COORD/.release.lock"; flock -n 9 || { echo "RELEASE SKIP 已有出版在跑"; exit 0; }; }
REBASE=$(cat "$RFLAGS/rebase" 2>/dev/null); [ "v$REBASE" = "$lastfinal" ] || REBASE=""   # 只認「剛打的最新主線正式版」
FWD=""   # 同一輪較舊的線出了新 rc → 較新的待正式線不等間隔（讓主執行檔儘快帶上修正，qa 驗收才準）

# 指紋：線＋與該線相關的程式碼 commit＋排除／納入（不含未歸屬任務：更新線的新任務不會讓舊線重出）
fingerprint() { # <ver> <kind> [base]
  case $2 in
    open)    { echo "open v$1 $lastfinal $excl"; g rev-parse "${CODE[@]/#/main:}" 2>/dev/null; } | sha1sum | cut -c1-40 ;;
    pending) { echo "line v$1 $lastfinal $excl $INCL"
               g log --full-history "$lastfinal..main" --no-merges --format='%H %s' -- "${CODE[@]}" | while read -r h s; do
                 ids=$(grep -oP "$TASK_RE" <<<"$s" | paste -sd' '); [ -z "$ids" ] && { echo "$h"; continue; }
                 for i in $ids; do has "$IDS $PRIOR" "$i" && { echo "$h"; break; }; done; done; } | sha1sum | cut -c1-40 ;;
    hotfix)  { echo "hotfix v$1 $3 $IDS"; printf '%s\n' "${PICKS[@]}"; } | sha1sum | cut -c1-40 ;;
  esac; }
# hotfix 要套用的東西（依 main 合入順序，舊→新）：「merge <hash> <task>」或 backport 分支「branch <名稱> <task> <head>」
hotfix_picks() { # <hv> <base>
  PICKS=(); local t c bb
  for t in $IDS; do
    bb="$t-backport-v$1"
    if g rev-parse -q --verify "refs/heads/$bb" >/dev/null; then
      g merge-base --is-ancestor "v$2" "$bb" && PICKS+=("branch $bb $t $(g rev-parse --short "$bb")"); continue; fi
    for c in $(g log --merges --format=%H --grep "^Merge branch '$t-" main); do
      if g merge-base --is-ancestor "$c" "v$2" && ! g log --format=%H --grep "This reverts commit $c" "v$2" | grep -q .; then continue; fi
      g log --format=%H --grep "cherry picked from commit $c" "v$2" | grep -q . && continue
      PICKS+=("merge $c $t")
    done
  done
  [ ${#PICKS[@]} -gt 0 ] || return 0
  mapfile -t PICKS < <(printf '%s\n' "${PICKS[@]}" | awk 'NR==FNR{o[$1]=NR; next} {k=($1=="merge")?o[$2]:1e9; print k"\t"$0}' <(g rev-list --topo-order --reverse main) - | sort -n | cut -f2-)
}

# release_line <ver> <pending|open|hotfix> [hotfix 基底正式版]：在子 shell 執行，fail 只結束該線
release_line() {
  local ver=$1 kind=$2 base=${3:-} last lt_ts hot wait_s n rc B WT OUT CT LCT R SHA summary dl rep x c slot cur cv bin from revs
  if [ "$kind" = hotfix ]; then IDS=$HFIDS; PRIOR=""; FEXCL=""; REV=""; hotfix_picks "$ver" "$base"
    [ ${#PICKS[@]} -gt 0 ] || { echo "RELEASE SKIP v$ver hotfix 任務已在 v$base 裡"; return 0; }
  else line_calc "$ver" "$kind"; fi
  [ "$kind" = open ] && [ -z "$IDS" ] && { echo "RELEASE SKIP v$ver 開放線沒有新任務"; return 0; }
  CT=$(fingerprint "$ver" "$kind" "$base")
  if [ "$kind" = pending ] && [ "$ver" = "$first_pending" ]; then   # 切換前（單線）的指紋格式：沿用先前的失敗紀錄
    LCT=$( { g rev-parse "${CODE[@]/#/main:}" 2>/dev/null; cat "$PLAN" 2>/dev/null; } | sha1sum | cut -c1-40)
    grep -qxF "$LCT" "$COORD/.release-failed" 2>/dev/null && { echo "RELEASE SKIP v$ver 同一程式碼＋計畫先前出版失敗，等修正"; return 0; }
    grep -qxF "$LCT" "$COORD/.release-done" 2>/dev/null && { echo "RELEASE SKIP v$ver 同一程式碼＋計畫已出版過"; return 0; }
  fi
  grep -qxF "$CT" "$COORD/.release-failed" 2>/dev/null && { echo "RELEASE SKIP v$ver 同一狀態 ${CT:0:7} 先前出版失敗，等修正"; return 0; }
  grep -qxF "$CT" "$COORD/.release-done" 2>/dev/null && { echo "RELEASE SKIP v$ver 沒有新的相關變動"; return 0; }
  # 間隔：待正式線＝本線上一個 rc；開放線＝最近一次新開線（任何版號的 rc.1）。hotfix 不受限
  if [ "$kind" = open ]; then last=$(g for-each-ref --sort=-creatordate --count=1 --format='%(refname:short)' 'refs/tags/v*-rc.1'); else last=$(last_rc "$ver"); fi
  lt_ts=$( [ -n "$last" ] && tag_ts "$last"); lt_ts=${lt_ts:-0}
  wait_s=$(( lt_ts + RELEASE_MIN_INTERVAL - $(date +%s) ))
  if [ "$kind" = pending ]; then
    hot=$(find "$HANDOFF_DIR" -maxdepth 1 \( -name "RELEASE-fail-v$ver-rc.*-triage.md" -o -name 'REGRESS-*-triage.md' \) -newermt "@$lt_ts" 2>/dev/null | head -1)
    [ "$wait_s" -le 0 ] || [ -n "$hot" ] || [ -n "${RELEASE_NOW:-}" ] || [ -n "$REBASE" ] || [ -n "$FWD" ] \
      || { echo "RELEASE SKIP v$ver 距 $last 未滿 $(( RELEASE_MIN_INTERVAL/60 )) 分鐘（還要 $((wait_s/60)) 分鐘）"; return 0; }
  elif [ "$kind" = open ]; then
    [ "$wait_s" -le 0 ] || [ -n "${RELEASE_NOW:-}" ] || { echo "RELEASE SKIP 新版號 v$ver 距上一次新開版號 ${last:-?} 未滿 $(( RELEASE_MIN_INTERVAL/60 )) 分鐘（還要 $((wait_s/60)) 分鐘）"; return 0; }
  fi
  n=$(g tag -l "v$ver-rc.*" | sed -E 's/.*-rc\.//' | sort -n | tail -1); rc=$ver-rc.$(( ${n:-0} + 1 ))
  if [ "$kind" = hotfix ]; then B=hotfix/v$ver; WT=$ROOT-wt/hotfix-v$ver; else B=release/v$ver; WT=$ROOT-wt/release-v$ver; fi
  [ -n "$DRY" ] && { echo "RELEASE WOULD-RUN v$rc main $M"; return 0; }
  OUT=$COORD/release-last-v$ver.log; : > "$OUT"
  say "出版 v$rc（$kind${base:+，基於 v$base}）：main $M，任務：${IDS:-無}，revert：${REV:-無}"
  fail() {
    echo "$CT" >> "$COORD/.release-failed"
    local f=$HANDOFF_DIR/RELEASE-fail-v$rc-triage.md
    { echo "**Task ID:** RELEASE-v$rc（卡出版：只擋 v$ver 這條版號線）"
      echo "**From:** release.sh（自動）"
      echo "**To:** triage（出版阻斷優先，TRIAGE-procedure.md 步驟 0）"
      echo "**Background:** 出版 v$rc（$kind${base:+，基於正式版 v$base}；main $M，分支 $B）失敗：$1。主執行檔未變動（$(jq -r '.semver // .hash' "$MAIN_STAMP" 2>/dev/null)）。本線任務：${IDS:-（無）}；revert：${REV:-無}。"
      if [ "$kind" = hotfix ]; then
        echo "**Scope:** hotfix 套用衝突或測試失敗。backport：lead 從正式版建分支 \`git -C $ROOT worktree add -b <TaskID>-backport-v$ver $ROOT-wt/<TaskID>-backport-v$ver v$base\`，派 swe 在該分支做 backport 並 commit（不寫合併單）；release.sh 下一輪會改合併這個分支。或請 PM 用 \`release-plan.sh --hotfix v$base <其餘 TaskID>\` 移除該任務。"
      else
        echo "**Scope:** 派 swe 從 main 開分支修正，經批次合入 main 後自動重新出版。修正若是新的 Task ID（例：新登錄的 defect），請 PM 在計畫檔加 \`**納入：** <新 TaskID>@$ver\`，否則它會被當成新功能從本線 revert。也可請 PM 用 \`release-plan.sh - <TaskID…>\` 排除肇事任務（排除套用所有版號線）；要放棄整條線：\`release-plan.sh --abandon $ver\`。revert 衝突常因後來的任務依賴被 revert 的任務。release 分支由 release.sh 管理，不要在上面改。"
      fi
      echo "**Evidence（$OUT 最後 40 行）：**"; echo '```'; tail -40 "$OUT"; echo '```'
      echo "**Notes:** 不要載入任何 skill；triage 不自己改程式碼。裁決需要別的角色執行時，直接 herdr agent prompt 該角色（不要只寫在 Reply）。"; echo; echo "## Reply"; } > "$f"
    command herdr agent prompt "${RESIDENT[triage]}" "請執行 $f（出版 v$rc 失敗；卡出版，優先處理）" >/dev/null 2>&1
    log release "FAIL v$rc：$1 → $f"; echo "RELEASE FAIL v$rc $1"; exit 1
  }
  g worktree remove --force "$WT" >/dev/null 2>&1; g branch -D "$B" >/dev/null 2>&1
  if [ "$kind" = hotfix ]; then
    is_hotfix "$ver" || echo "$ver" >> "$RFLAGS/hotfix-lines"
    g worktree add -b "$B" "$WT" "v$base" >>"$OUT" 2>&1 || fail "無法從 v$base 建立 $B"
    for x in "${PICKS[@]}"; do set -- $x
      if [ "$1" = branch ]; then git -C "$WT" merge --no-ff --no-edit "$2" >>"$OUT" 2>&1 || { git -C "$WT" merge --abort >/dev/null 2>&1; fail "hotfix $3：合併 backport 分支 $2 衝突"; }
      else git -C "$WT" cherry-pick -x -m 1 "$2" >>"$OUT" 2>&1 || { git -C "$WT" cherry-pick --abort >/dev/null 2>&1; fail "hotfix $3：cherry-pick ${2:0:7} 到 v$base 衝突（需要 backport 分支 $3-backport-v$ver）"; }; fi
    done
    say "hotfix v$rc：套用 ${#PICKS[@]} 項到 v$base"
  else
    g worktree add -b "$B" "$WT" main >>"$OUT" 2>&1 || fail "無法建立 $B worktree"
    # 收集所有要 revert 的合併（本正式版之後的，加上上一正式版時已被 revert 的），依拓撲順序新→舊 revert，避免相依任務衝突
    revs=$(for x in $REV; do
             git -C "$WT" log --merges --format="%H $x" --grep "^Merge branch '$x-" "$lastfinal..HEAD"
             git -C "$WT" log --merges --format="%H $x" --grep "^Merge branch '$x-" "$lastfinal" | while read -r c t; do
               g log --format=%H --grep "This reverts commit $c" "$lastfinal" | grep -q . && echo "$c $t"; done; done)
    if [ -n "$revs" ]; then
      while read -r c x; do
        git -C "$WT" revert --no-edit -m 1 "$c" >>"$OUT" 2>&1 || { git -C "$WT" revert --abort >/dev/null 2>&1; fail "排除 $x 時 revert ${c:0:7} 衝突（後來的任務依賴它）"; }
      done < <(awk 'NR==FNR{o[$1]=NR; next} ($1 in o){print o[$1]"\t"$0}' <(git -C "$WT" rev-list --topo-order HEAD) - <<<"$revs" | sort -n | cut -f2-)
      say "v$rc revert $(wc -l <<<"$revs") 個合併（$(awk '{print $2}' <<<"$revs" | sort -u | paste -sd' ')）"
    fi
  fi
  SHA=$(git -C "$WT" rev-parse HEAD); R=${SHA:0:7}
  say "cargo build／test --workspace（$B @ $R）"
  export CARGO_TARGET_DIR=$ROOT/target-release
  ( cd "$WT/$RS" && timeout 1800 cargo build --workspace ) </dev/null >>"$OUT" 2>&1 || fail "cargo build 失敗"
  ( cd "$WT/$RS" && timeout 2400 cargo test --workspace --no-fail-fast ) </dev/null >>"$OUT" 2>&1 \
    || fail "cargo test 失敗（$(grep -oP '^test \K\S+(?= \.\.\. FAILED$)' "$OUT" | sort -u | head -8 | tr '\n' ' ')）"
  [ "$(git -C "$WT" rev-parse HEAD)" = "$SHA" ] || fail "測試期間 $B 被改動（只部署測過的 $R）"
  summary=$(grep -oP '^test result: \w+\. \K\d+ passed; \d+ failed; \d+ ignored' "$OUT" | awk '{p+=$1; f+=$3; i+=$5} END {printf "passed=%d,failed=%d,ignored=%d", p, f, i}')
  # 部署槽：最新一條主線（沒有更新的待正式線）→ 主執行檔；較舊主線與 hotfix → 並行槽
  slot=primary; [ "$kind" = hotfix ] && slot=side
  [ "$kind" = pending ] && for x in $PENDING; do vgt "$x" "$ver" && slot=side; done
  if [ "$slot" = primary ]; then   # 主執行檔上若是另一條仍待正式的線，先搬到它的並行槽（回歸／正式版判定要用）
    if cur=$(stamp_ok "$MAIN_STAMP"); then read -r cur _ bin <<<"$cur"; cv=${cur%-rc.*}; bin=${bin##*/}
      if [ "$cv" != "$ver" ] && has "$PENDING" "$cv" && [ -x "$HOME/.cargo/bin/$bin" ]; then
        mkdir -p "$LINES/v$cv/bin" && cp -p "$HOME/.cargo/bin/$bin" "$LINES/v$cv/bin/$bin" && jq --arg p "$LINES/v$cv/bin/$bin" '.path=$p' "$MAIN_STAMP" > "$LINES/v$cv/deployed.json" \
          && say "主執行檔 v$cur 移到並行槽 $LINES/v$cv"; fi; fi
    say "deploy-ommd.sh（$B @ $R → v$rc，主執行檔）"
    DEPLOY_REF=$SHA SEMVER_SET=$rc bash $ROOT/scripts/deploy-ommd.sh ${IDS:-RELEASE-v$rc} >>"$OUT" 2>&1
  else
    say "deploy-ommd.sh（$B @ $R → v$rc，並行槽 $LINES/v$ver）"
    DEPLOY_LINE=$ver DEPLOY_REF=$SHA SEMVER_SET=$rc bash $ROOT/scripts/deploy-ommd.sh ${IDS:-RELEASE-v$rc} >>"$OUT" 2>&1
  fi
  dl=$(tail -1 "$OUT")
  if [[ "$dl" != "DEPLOY PASS"* ]]; then
    [ "$slot" = primary ] && { bash $ROOT/scripts/deploy-ommd.sh --rollback >>"$OUT" 2>&1; dl="$dl（已自動 --rollback：$(tail -1 "$OUT")）"; }
    fail "部署失敗：$dl"
  fi
  g worktree remove --force "$WT" >/dev/null 2>&1   # 分支保留（tag v$rc 指向它）
  from=$lastfinal; [ "$kind" = hotfix ] && from=v$base
  rep=docs/releases/v$rc.md; mkdir -p "$ROOT/docs/releases"
  { echo "# 出版 v$rc（候選版，$(date '+%F %T')）"; echo
    case $kind in
      hotfix)  echo "- 版號線：hotfix（基於正式版 v$base，用戶手上的版本）" ;;
      open)    echo "- 版號線：新版號（$OSRC）；本 rc 起功能凍結，之後的新任務歸下一個版號" ;;
      pending) echo "- 版號線：待正式（功能凍結）" ;;
    esac
    echo "- 分支：$B @ $R（$([ "$kind" = hotfix ] && echo "從 v$base 套用 ${#PICKS[@]} 項" || echo "從 main $M 切出")）"
    echo "- 任務：${IDS:-無}"
    [ -n "$PRIOR" ] && echo "- 含前版任務：$PRIOR"
    echo "- 排除：${excl:-無}"
    [ -n "$FEXCL" ] && echo "- 凍結排除：$FEXCL（屬於更新的版號線，本線 revert）"
    echo "- cargo build／test --workspace --no-fail-fast：PASS（$summary）"
    echo "- 部署：$dl；$([ "$slot" = primary ] && echo "主執行檔" || echo "並行槽 $LINES/v$ver")；tag v$rc。回歸沒有新失敗且任務皆已判定後打 v$ver（release.sh --promote）"; echo
    echo "## 本版程式碼 commit（$from..$B）"; echo '```'; g log --no-merges --format='%h %s' "$from..$B" -- "${CODE[@]}"; echo '```'; } > "$ROOT/$rep"
  g add -- "$rep" && g commit -q -m "release: v$rc（$B @ $R）PASS（${IDS:-無任務}）" -- "$rep" || say "（出版報告 commit 失敗，部署已完成）"
  setsid bash $ROOT/scripts/push-remote.sh >"$COORD/push-last.log" 2>&1 < /dev/null 9>&- &
  command herdr agent prompt "${RESIDENT[lead]}" "出版 PASS：v$rc（$kind；$B @ $R）已部署到$([ "$slot" = primary ] && echo "主執行檔" || echo "並行槽")。任務：${IDS:-無}。請把尚未標的任務在 backlog 標 Deployed（§4.2 C.1），報告 $ROOT/$rep。$NS" >/dev/null 2>&1
  echo "$CT" >> "$COORD/.release-done"
  [ "$kind" = open ] && fingerprint "$ver" pending >> "$COORD/.release-done"   # 出了 rc.1 後本線改以待正式線指紋判斷；同狀態不重出 rc.2
  mkdir -p "$HANDOFF_DIR/archive"; for f in "$HANDOFF_DIR"/RELEASE-fail-v"$ver"-rc.*-triage.md; do [ -f "$f" ] && { printf '\n（release.sh %s：v%s 出版 PASS，本單結案歸檔）\n' "$(date '+%F %T')" "$rc" >> "$f"; mv "$f" "$HANDOFF_DIR/archive/"; }; done
  log release "PASS v$rc $R，$dl"
  echo "RELEASE PASS v$rc $R"
}

# 依序：待正式主線（舊→新）→ 開放線 → hotfix
results=(); LOGF=$COORD/release-last.log; [ -n "$DRY" ] && LOGF=/dev/null
run() { local r; r=$( (release_line "$@") 2>&1 | tee -a "$LOGF" | tail -1 ); results+=("$r"); echo "$r"; [[ $r == "RELEASE PASS"* ]] && FWD=1; true; }
[ -n "$DRY" ] || : > "$LOGF"
for v in $PENDING; do run "$v" pending; done
run "$OPEN" open
SUPSER=$(tail -n "$HOTFIX_SUPPORT" <<<"$MFINALS" | sed 's/\.[0-9]*$//' | sort -u)
while read -r hl; do
  [ -n "$hl" ] || continue
  hb=$(grep -oP '^v?\K[0-9]+\.[0-9]+\.[0-9]+' <<<"$hl"); HFIDS=$(grep -oP "$TASK_RE" <<<"$hl" | uniq_ids)
  [ -n "$hb" ] && [ -n "$HFIDS" ] || { echo "RELEASE SKIP Hotfix 行格式應為「v<正式版> <TaskID…>」：$hl"; continue; }
  is_final "$hb" && ! is_hotfix "$hb" || { echo "RELEASE SKIP Hotfix v$hb 不是主線正式版"; continue; }
  ser=${hb%.*}
  grep -qxF "$ser" <<<"$SUPSER" || { echo "RELEASE SKIP Hotfix v$hb 不在支援範圍（最近 $HOTFIX_SUPPORT 個主線正式版：$(tail -n "$HOTFIX_SUPPORT" <<<"$MFINALS" | paste -sd' ')）"; continue; }
  lm=$(grep -P "^${ser//./\\.}\.\d+$" <<<"$MFINALS" | tail -1)
  [ "$lm" = "$hb" ] || { echo "RELEASE SKIP Hotfix v$hb：系列 $ser 已有較新的正式版 v$lm，請改 hotfix v$lm"; continue; }
  for v in $PENDING; do [ "${v%.*}" = "$ser" ] && { echo "RELEASE SKIP Hotfix v$hb：系列 $ser 還有待正式的 v$v，請把任務納入該版"; continue 2; }; done
  hbase=$(grep -P "^${ser//./\\.}\.\d+$" <<<"$FINALS" | tail -1)                    # 該系列最新正式版（含先前的 hotfix）
  hv=""; for v in $HOTPEND; do [ "${v%.*}" = "$ser" ] && hv=$v; done               # 已有未正式的 hotfix 就沿用
  [ -n "$hv" ] || { z=$(g tag -l "v$ser.*" | grep -oP "^v${ser//./\\.}\.\K\d+" | sort -n | tail -1); hv=$ser.$((z+1)); }
  nd=""; for t in $HFIDS; do [ "$(task_status "$t")" = Done ] || nd+="$t "; done
  [ -z "$nd" ] || { echo "RELEASE SKIP hotfix v$hv：任務須先在 main 驗收 Done：${nd% }"; continue; }
  run "$hv" hotfix "$hbase"
done < <(plan_all Hotfix)
[ -n "$DRY" ] || rm -f "$RFLAGS/rebase"

pass=$(printf '%s\n' "${results[@]}" | grep -oP '^RELEASE PASS \K\S+' | paste -sd' ')
failr=$(printf '%s\n' "${results[@]}" | grep -oP '^RELEASE FAIL \K\S+' | paste -sd' ')
would=$(printf '%s\n' "${results[@]}" | grep -oP '^RELEASE WOULD-RUN \K\S+' | paste -sd' ')
if [ -n "$would" ]; then sum="RELEASE WOULD-RUN $would main $M"
elif [ -n "$pass" ]; then sum="RELEASE PASS $pass${failr:+（FAIL：$failr）}"
elif [ -n "$failr" ]; then sum="RELEASE FAIL $failr"
else sum="RELEASE SKIP $(printf '%s；' "${results[@]#RELEASE SKIP }" | head -c 400)"; fi
[ -n "$DRY" ] || echo "$sum" >> "$LOGF"
echo "$sum"
