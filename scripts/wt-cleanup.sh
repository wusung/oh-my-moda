#!/usr/bin/env bash
# 清理 oh-my-moda-wt/ 下的任務 worktree（降低磁碟用量）。預設 dry-run（唯讀），--apply 才執行。
# 決定：使用者 2026-12-08「sccache 跟清理 worktree 也做」；執行者 coordinator（審查 dry-run 後才 --apply）。規則正本：skill reference/lifecycle.md §7。
# 用法：bash scripts/wt-cleanup.sh [--apply]
# 分類（每個 worktree 一個，依序判定）：
#   SKIP    名稱不是 ^[A-Za-z0-9._-]+$（含 |、空白、換行…）→ 一律不處理，只列出
#   KEEP    develop、release-v*／hotfix-v*（release.sh）、batch-*（批次腳本）、*-backport-v*（backport-register.sh 登記，release.sh 合併）、
#           release/*・hotfix/* 分支；HEAD 在 main 上但沒有證據顯示分支有自己的 commit（剛派工、尚未 commit）；未合入但最後修改 6～24 小時；可刪但沒有 target/
#   ACTIVE  不動：herdr pane 或任何行程的 cwd 在其中；有未提交改動、未追蹤檔或 gitignored 檔（oh-my-moda/target、oh-my-moda/Cargo.lock、scripts/{py,tests}/__pycache__ 除外）或 git status 失敗；
#           分支本身有開著的 PR；分支在進行中的批次（handoff/BATCH-<id>-platform.md 而 main 沒有 docs/batches/<id>.md，或 batch-<id> PR 仍開著）；
#           合併單未結（分支未合入 main、合併單對應本 worktree；*-swe-ommd 試跑的合併單不進批次，不算）；verify-fail 未結；
#           派工／fix／redo 單（handoff/<TaskID>-swe*.md）指向本 worktree 或分支、比分支最新 commit 新且 backlog 該任務不是 Done；最後修改 < 6 小時
#   MERGED  分支 HEAD 是 main 的祖先、分支有自己的 commit 已進 main（branch reflog 有 commit 類紀錄，或 main 有 Merge branch '<分支>'）、乾淨、非 ACTIVE
#           → git worktree remove（不加 --force）＋git branch -d
#   STALE   未合入、乾淨、非 ACTIVE、最後修改 > 24 小時 → 只刪 <worktree>/oh-my-moda/target（保留原始碼與分支）
#   ORPHAN  oh-my-moda-wt/ 下的目錄不在 git worktree list → 只列出（不明目錄交 coordinator 決定）；
#           git 標 prunable（目錄已不存在）且路徑在 oh-my-moda-wt/ 下 → --apply 以 git worktree remove 個別清掉登記（不用全域 prune）
#   SWEOMMD *-swe-ommd（非 prunable）不走上面分類，交 scripts/py/wt_sweommd.py（lead 2026-12-20）：留 swe-ommd tab 所在＋最近修改 2 個，
#           pane／行程 cwd 或開著 PR 的不動，其餘有改動／領先 main 先備份到 handoff/backup/swe-ommd/<名稱>/ 再 remove＋branch -D（輸出 SWEOMMD 行）
# 判準與 lib-roles.sh 一致（batch_open：BATCH 單＋main 無報告；mr_wt：合併單 **Worktree:** 欄優先，其次 <TaskID>-* 非 swe-ommd，最後 swe-ommd；
#   backlog_status 同一正規式）。不直接 source lib-roles.sh：它寫死 ROOT、source 時會在真 repo 建目錄，無法在拋棄式 repo 測試。
# 「最後修改」＝max(HEAD commit 時間、worktree reflog 最後一筆的時間戳、target/ 與 .git 以外檔案的 mtime)；不用 reflog 檔 mtime（gc 會整批改寫）。
# --apply：herdr 或 gh 查詢失敗就拒絕；每個動作前重新收集事實並重跑完整分類，類別不同或查詢失敗就 SKIP。
# 安全：名稱白名單；刪 target 只接受嚴格的 <WT>/<名稱>/oh-my-moda/target（非符號連結、realpath 相同、${var:?} 防空值）；動作清單用平行陣列。
# 環境（測試用）：WT_CLEANUP_ROOT（主 repo）、WT_CLEANUP_DIR（worktree 上層目錄）、WT_CLEANUP_NOW（現在的 epoch 秒）。
# 每個 worktree 一行：<類別> <路徑> <分支> <大小> <理由>（路徑含特殊字元時以 %q 輸出）；--apply 動作行 DO|SKIP …
# 最後一行：WT-CLEANUP DRY merged=<n> stale=<n> active=<n> orphan=<n> freed=<估計GB>GB
#         | WT-CLEANUP DONE|PARTIAL merged=<實際移除數> stale=<實際刪 target 數> pruned=<n> skipped=<n> active=<n> orphan=<n> freed=<GB>GB（PARTIAL exit 1）
#         | WT-CLEANUP FAIL <原因>
set -u
ROOT=${WT_CLEANUP_ROOT:-/home/ubuntu/Workspace/oh-my-moda}
WTD=${WT_CLEANUP_DIR:-$ROOT-wt}
NOW=${WT_CLEANUP_NOW:-$(date +%s)}
HANDOFF=$ROOT/handoff
SELF_DIR=$(cd "$(dirname "$0")" && pwd)
BACKLOG=$ROOT/oh-my-moda/docs/requirements/backlog.md
APPLY=0
case "${1:-}" in --apply) APPLY=1 ;; "") ;; *) echo "WT-CLEANUP FAIL 用法：wt-cleanup.sh [--apply]"; exit 1 ;; esac
fail() { echo "WT-CLEANUP FAIL $*"; exit 1; }
export GIT_OPTIONAL_LOCKS=0   # 唯讀查詢不刷新 index（避免改動 mtime 與搶鎖）
g() { git -C "$ROOT" "$@"; }
[ -d "$ROOT/.git" ] || fail "$ROOT 不是主 repo"
WTD=$(cd "$WTD" 2>/dev/null && pwd -P) || fail "$WTD 不存在"
g rev-parse -q --verify main >/dev/null || fail "沒有 main 分支"
if [ $APPLY = 1 ]; then
  mkdir -p "$HOME/.local/state/oh-my-moda" && exec 8>>"$HOME/.local/state/oh-my-moda/wt-cleanup.lock"; flock -n 8 || fail "另一個 wt-cleanup 正在執行"
fi
NAME_RE='^[A-Za-z0-9._-]+$'
qp() { if [[ "$1" =~ ^[A-Za-z0-9._/+-]+$ ]]; then printf '%s' "$1"; else printf '%q' "$1"; fi; }

# ── 事實收集（每次 --apply 動作前重跑）────────────────────────────────
# FACT_ERR 非空＝herdr 或 gh 查詢失敗
collect_facts() {
  FACT_ERR=""
  local hj f id
  if hj=$(herdr pane list 2>/dev/null) && CWDS=$(jq -er '.result.panes | map(.cwd // empty, .foreground_cwd // empty) | .[]' <<<"$hj" 2>/dev/null); then :
  else CWDS=""; FACT_ERR+="herdr pane list 失敗；"; fi
  # 本使用者所有行程的 cwd（find 一次讀完，比逐一 readlink 快約 50 倍）；排除本程序
  PCWDS=$(find /proc -maxdepth 2 -path '/proc/[0-9]*/cwd' ! -path "/proc/$BASHPID/cwd" -printf '%l\n' 2>/dev/null | sed 's/ (deleted)$//' | sort -u)
  # ommd 登記的工作目錄與執行檔（D-187：ommd 的 /proc 連結不可讀，只能靠登記）；讀不到或格式錯誤 → FACT_ERR，--apply 拒絕（失敗關閉）
  if REGC=$(python3 -I "$SELF_DIR/../scripts/py/ommd_active.py" paths 2>&1); then PCWDS="$PCWDS"$'\n'"$REGC"; else FACT_ERR+="${REGC:-ommd 登記讀取失敗}；"; fi
  python3 -I "$(dirname "$0")/py/proc_guard.py" list >&2 2>/dev/null || true   # D-187：讀不到 cwd／exe 的同使用者行程（列 UNKNOWN）
  if ! OPENPR=$(cd "$ROOT" && gh pr list --state open --limit 500 --json headRefName --jq '.[].headRefName' 2>/dev/null); then OPENPR=""; FACT_ERR+="gh pr list 失敗；"; fi
  OPENB=()
  for f in "$HANDOFF"/BATCH-*-platform.md; do
    [ -f "$f" ] || continue
    id=$(basename "$f" -platform.md); id=${id#BATCH-}
    if ! g cat-file -e "main:docs/batches/$id.md" 2>/dev/null || grep -qxF "batch-$id" <<<"$OPENPR"; then OPENB+=("$f"); fi
  done
  WTS=$(g worktree list --porcelain | sed -n 's#^worktree ##p')
  UNKCOV=$(printf '%s\n' "$WTS" | python3 -I "$(dirname "$0")/py/proc_guard.py" covers 2>/dev/null) || UNKCOV=ALL   # D-187：證據失敗＝全部涵蓋
}
in_use() { # $1=worktree 路徑：任何 cwd 等於它或在它底下
  local c; while IFS= read -r c; do { [ "$c" = "$1" ] || [[ "$c" == "$1"/* ]]; } && return 0; done <<<"$CWDS
$PCWDS"; return 1; }
in_open_batch() { # $1=worktree $2=分支
  local f; for f in "${OPENB[@]}"; do
    grep -qP "\Q$1\E(?![\w.-])" "$f" && return 0
    [ -n "$2" ] && grep -qP "\|\s*\Q$2\E\s*\|" "$f" && return 0
  done; return 1; }
task_id() { grep -oP '^[A-Za-z]+-[0-9]+[a-z]?' <<<"$1" | head -1; }
backlog_status() { grep -oP "^\|\s*$1\s*\|(?:[^|]*\|){1,2}?\s*\K(Pending-Impact|Pending|In Progress|Deployed|Done|Redo|Verified)(?=\s*\|)" "$BACKLOG" 2>/dev/null | head -1; }
mentions() { # $1=檔案 $2=worktree $3=分支：檔案提到本 worktree 路徑或分支名（整詞）
  grep -qP "\Q$2\E(?![\w.-])" "$1" 2>/dev/null && return 0
  [ -n "$3" ] && grep -qP "(?<![\w.-])\Q$3\E(?![\w.-])" "$1" 2>/dev/null; }
# 同 lib-roles.sh mr_wt：合併單對應的 worktree（**Worktree:** 欄且實際存在 → <TaskID>-* 非 swe-ommd → <TaskID>-*）
mr_wt() { local mr=$1 id=$2 w
  w=$(grep -oP '^\*\*Worktree( path)?(：|:)\*\*\s*`?\K[^`\s]+' "$mr" 2>/dev/null | head -1); w=${w%/}; w=${w%/oh-my-moda}
  [ -n "$w" ] && grep -qxF -- "$w" <<<"$WTS" && { echo "$w"; return; }
  w=$(grep -E -- "/$id-[^/]+\$" <<<"$WTS" | grep -v -- '-swe-ommd$' | head -1)
  [ -n "$w" ] || w=$(grep -E -- "/$id-[^/]+\$" <<<"$WTS" | head -1)
  echo "$w"; }
# verify-fail 未結＝比分支最新 commit 新，且之後沒有重交合併單、main 也沒有該任務更新的批次合併；
#   單內寫了別的 worktree／分支而沒提到本 worktree 時不算本 worktree 的（同任務常有多個 swe worktree）
vf_open() { # $1=verify-fail $2=worktree $3=分支 $4=分支最新 commit 時間
  local vf=$1 W=$2 BR=$3 hc=$4 t id mt mr
  t=$(stat -c %Y "$vf"); [ "$t" -gt "$hc" ] || return 1
  id=$(task_id "$(basename "$vf" -verify-fail.md)")
  for mr in "$HANDOFF/$id"*-merge-platform.md; do [ -f "$mr" ] && [ "$(stat -c %Y "$mr")" -gt "$t" ] && return 1; done
  mt=$(g log -1 main --merges --grep "^Merge branch '$id-" --format=%ct 2>/dev/null); [ -n "$mt" ] && [ "$mt" -gt "$t" ] && return 1
  if ! mentions "$vf" "$W" "$BR"; then grep -qP "\Q$WTD/$id\E-|(?<![\w.-])\Q$id\E-swe-" "$vf" && return 1; fi
  return 0; }
# 分支有自己的 commit 已進 main：branch reflog 有 commit／merge／cherry-pick 類紀錄，或 main 有 Merge branch '<分支>'
own_commits_merged() { # $1=分支
  [ -n "$1" ] || return 1
  g log -1 main --merges --format=%h --grep "^Merge branch '$1'" 2>/dev/null | grep -q . && return 0
  g reflog show --format=%gs "refs/heads/$1" -- 2>/dev/null | grep -qE '^(commit|merge|cherry-pick|rebase|pull)'; }
size_b() { du -sb "$1" 2>/dev/null | cut -f1; }
human() { awk -v b="${1:-0}" 'BEGIN{ if (b >= 1073741824) printf "%.1fG", b/1073741824; else printf "%dM", b/1048576 }'; }
last_mod() { # $1=worktree $2=gitdir
  local c r f
  c=$(git -C "$1" log -1 --format=%ct HEAD 2>/dev/null || echo 0)
  r=$(tail -1 "$2/logs/HEAD" 2>/dev/null | cut -f1 | awk '{print $(NF-1)}')
  f=$(find "$1" \( -name target -o -name 'target-*' -o -name .git \) -prune -o -type f -printf '%T@\n' 2>/dev/null | sort -n | tail -1)
  printf '%s\n%s\n%s\n' "${c:-0}" "${r:-0}" "${f%.*}" | sort -n | tail -1; }
safe_target() { # 回傳嚴格合法的 target 路徑，否則失敗
  local w=$1 name t
  name=${w#"$WTD"/}
  [[ "$name" =~ $NAME_RE ]] && [ "$name" != . ] && [ "$name" != .. ] || return 1
  [ "$w" = "$WTD/$name" ] && [ ! -L "$w" ] && [ ! -L "$w/oh-my-moda" ] || return 1
  t=$w/oh-my-moda/target
  [ -d "$t" ] && [ ! -L "$t" ] && [ "$(realpath -e -- "$t" 2>/dev/null)" = "$WTD/$name/oh-my-moda/target" ] || return 1
  echo "$t"; }
# 未提交改動＋未追蹤＋gitignored（建置產物 oh-my-moda/target/、cargo 產生的 oh-my-moda/Cargo.lock、python 的 scripts/{py,tests}/__pycache__/ 除外，2026-12-20）；輸出空＝乾淨，ERR＝git 失敗
dirty() { local s m i
  s=$(git -C "$1" status --porcelain --ignored 2>/dev/null) || { echo ERR; return; }
  s=$(grep -vxE '!! (oh-my-moda/(target/?|Cargo\.lock)|scripts/(py|tests)/__pycache__/)' <<<"$s" | grep .)   # target 為符號連結時沒有結尾 /：交給 safe_target 拒絕
  [ -n "$s" ] || return 0
  m=$(grep -vc '^!!' <<<"$s"); i=$(grep '^!!' <<<"$s" | head -3 | cut -c4- | tr '\n' ' ')
  if [ "$m" -gt 0 ]; then echo "有 $m 個未提交改動／未追蹤檔"; else echo "有 gitignored 檔：${i% }"; fi; }

# classify <worktree> <分支> <prunable> [nosize] → C_CLS C_REASON C_SZ
classify() {
  local W=$1 BR=$2 PRUNE=$3 nosize=${4:-} name gd lm age d merged hc vf mr id st f t
  C_CLS=""; C_REASON=""; C_SZ=0
  name=${W#"$WTD"/}
  if ! [[ "$name" =~ $NAME_RE ]] || [ "$name" = . ] || [ "$name" = .. ]; then C_CLS=SKIP; C_REASON="名稱含不允許的字元（只接受 A-Z a-z 0-9 . _ -），不處理"; return; fi
  if [ -n "$PRUNE" ] || [ ! -d "$W" ]; then C_CLS=ORPHAN; C_REASON="git 已登記但目錄不存在（prunable）→ --apply 以 git worktree remove 清掉登記"; return; fi
  [ -n "$nosize" ] || C_SZ=$(size_b "$W")
  case "$name|$BR" in
    develop\|*|release-v*|hotfix-v*|*\|release/*|*\|hotfix/*) C_CLS=KEEP; C_REASON="受保護（develop／release／hotfix，release.sh 管理）"; return ;;
    batch-*) C_CLS=KEEP; C_REASON="受保護（batch-*，批次腳本 batch-merge／batch-done／batch-abandon 管理）"; return ;;
    *-backport-v*) C_CLS=KEEP; C_REASON="受保護（*-backport-v*，backport-register.sh 登記、release.sh 合併）"; return ;;
  esac
  gd=$(git -C "$W" rev-parse --absolute-git-dir 2>/dev/null)
  lm=$(last_mod "$W" "$gd"); age=$(( (NOW - lm) / 3600 ))
  id=$(task_id "$BR")
  hc=$(git -C "$W" log -1 --format=%ct HEAD 2>/dev/null || echo 0)
  if in_use "$W"; then C_REASON="有 agent／行程的 cwd 在其中"
  elif U=$(grep -F -- "$W"$'\t' <<<"$UNKCOV" | cut -f2) && [ -n "$U" ] || [ "$UNKCOV" = ALL ]; then C_REASON="讀不到 cwd／exe 的同使用者行程 pid ${U:-?}（D-187，不確定就不刪）"
  else
    d=$(dirty "$W")
    [ "$d" = ERR ] && C_REASON="git status 失敗（無法確認是否乾淨）"
    [ -n "$d" ] && [ "$d" != ERR ] && C_REASON=$d
  fi
  [ -z "$C_REASON" ] && [ -n "$BR" ] && grep -qxF -- "$BR" <<<"$OPENPR" && C_REASON="分支有開著的 PR"
  [ -z "$C_REASON" ] && in_open_batch "$W" "$BR" && C_REASON="在進行中的批次（批次單或開著的 PR）"
  merged=0
  if [ -n "$BR" ]; then g merge-base --is-ancestor "refs/heads/$BR" main 2>/dev/null && merged=1
  else g merge-base --is-ancestor "$(git -C "$W" rev-parse HEAD 2>/dev/null)" main 2>/dev/null && merged=1; fi
  if [ -z "$C_REASON" ]; then
    for vf in $( { [ -f "$HANDOFF/$BR-verify-fail.md" ] && echo "$HANDOFF/$BR-verify-fail.md"; [ -n "$id" ] && [ -f "$HANDOFF/$id-verify-fail.md" ] && echo "$HANDOFF/$id-verify-fail.md"; } | sort -u); do
      vf_open "$vf" "$W" "$BR" "$hc" && { C_REASON="verify-fail 未結，等修正（$(basename "$vf")）"; break; }
    done
  fi
  if [ -z "$C_REASON" ] && [ $merged = 0 ] && [ -n "$id" ] && [[ "$BR" != *-swe-ommd ]]; then   # swe-ommd 試跑的合併單不進批次（lib-roles merge_facts trial）
    for mr in "$HANDOFF/$id"*-merge-platform.md; do
      [ -f "$mr" ] || continue
      [ "$(mr_wt "$mr" "$(basename "$mr" -merge-platform.md)")" = "$W" ] && { C_REASON="合併單未結，待批次（$(basename "$mr")）"; break; }
    done
  fi
  if [ -z "$C_REASON" ] && [ -n "$id" ]; then
    st=$(backlog_status "$id")
    if [ "$st" != Done ]; then
      for f in "$HANDOFF/$id"-swe*.md; do
        [ -f "$f" ] || continue
        case "$f" in *-merge-platform.md|*-verify-fail.md) continue ;; esac
        [ "$(stat -c %Y "$f")" -gt "$hc" ] || continue
        { [[ "$(basename "$f")" == "$BR"* ]] || mentions "$f" "$W" "$BR"; } && { C_REASON="派工單未結（$(basename "$f") 比最新 commit 新，backlog ${st:-無此列}）"; break; }
      done
    fi
  fi
  [ -z "$C_REASON" ] && [ "$age" -lt 6 ] && C_REASON="最後修改 ${age} 小時前（< 6 小時）"
  if [ -n "$C_REASON" ]; then C_CLS=ACTIVE; return; fi
  if [ $merged = 1 ]; then
    if own_commits_merged "$BR"; then C_CLS=MERGED; C_REASON="分支的 commit 已進 main、乾淨、最後修改 ${age} 小時前 → worktree remove＋branch -d"
    else C_CLS=KEEP; C_REASON="HEAD 在 main 上，但沒有證據顯示分支有自己的 commit（可能剛派工尚未 commit），不移除"; fi
    return
  fi
  if [ "$age" -lt 24 ]; then C_CLS=KEEP; C_REASON="未合入、最後修改 ${age} 小時前（6～24 小時，保留）"; return; fi
  if t=$(safe_target "$W"); then
    [ -n "$nosize" ] || C_SZ=$(size_b "$t")
    C_CLS=STALE; C_REASON="未合入、乾淨、最後修改 ${age} 小時前 → 只刪 oh-my-moda/target"
  elif [ -e "$W/oh-my-moda/target" ] || [ -L "$W/oh-my-moda/target" ]; then
    C_CLS=ACTIVE; C_REASON="target 路徑不合格（符號連結或逃逸），拒絕刪除，請人工確認"
  else C_CLS=KEEP; C_REASON="未合入、最後修改 ${age} 小時前，但沒有 target/ 可刪"; fi
}

# ── 分類 ─────────────────────────────────────────────────────────────
collect_facts
[ -n "$FACT_ERR" ] && echo "WARN ${FACT_ERR%；}（相關 ACTIVE 條件無法確認）"
declare -A REG=()
declare -A CNT=([MERGED]=0 [STALE]=0 [ACTIVE]=0 [ORPHAN]=0 [KEEP]=0 [SKIP]=0)
freed=0
A_KIND=() A_W=() A_BR=() A_PR=() A_SZ=()   # 動作清單（平行陣列，不用分隔字元串接）
out() { printf '%s %s %s %s %s\n' "$1" "$(qp "$2")" "$(qp "${3:--}")" "$(human "$4")" "$5"; }
W="" BR="" PR=""
handle() {
  [ -n "$W" ] || return
  REG[$W]=1
  case "$W" in "$WTD"/*) ;; *) return ;; esac   # 只處理 oh-my-moda-wt/ 下（主 tree 與其他位置的 worktree 不碰）
  if [[ "${W#"$WTD"/}" == */* ]]; then out KEEP "$W" "$BR" 0 "不是 $WTD 的直接子目錄，不處理"; CNT[KEEP]=$((CNT[KEEP] + 1)); return; fi
  [ -z "$PR" ] && [[ "$W" == *-swe-ommd ]] && return   # SWEOMMD：交 wt_sweommd.py
  classify "$W" "$BR" "$PR"
  CNT[$C_CLS]=$((CNT[$C_CLS] + 1)); out "$C_CLS" "$W" "$BR" "$C_SZ" "$C_REASON"
  case "$C_CLS" in
    MERGED|STALE|ORPHAN) A_KIND+=("$C_CLS"); A_W+=("$W"); A_BR+=("$BR"); A_PR+=("$PR"); A_SZ+=("$C_SZ"); freed=$((freed + C_SZ)) ;;
  esac
}
# git worktree list --porcelain -z：欄位以 NUL 分隔、紀錄以空欄位分隔（路徑含換行也正確）
while IFS= read -r -d '' fld; do
  case "$fld" in
    "worktree "*) handle; W=${fld#worktree }; BR=""; PR="" ;;
    "branch refs/heads/"*) BR=${fld#branch refs/heads/} ;;
    prunable*) PR=prunable ;;
    "") handle; W="" ;;
  esac
done < <(g worktree list --porcelain -z); handle
# 目錄存在但不在 git worktree list：只列出
for d in "$WTD"/*/; do
  d=${d%/}; [ -e "$d" ] || continue
  [ -n "${REG[$d]:-}" ] && continue
  CNT[ORPHAN]=$((CNT[ORPHAN] + 1)); out ORPHAN "$d" - "$(size_b "$d")" "目錄不在 git worktree list（不明目錄，不刪，交 coordinator 決定）"
done
echo "KEEP-TOTAL ${CNT[KEEP]} SKIP-TOTAL ${CNT[SKIP]}"
SWA=(); [ $APPLY = 1 ] && SWA=(--apply)
python3 -I "$(dirname "$0")/py/wt_sweommd.py" --root "$ROOT" --wtd "$WTD" --now "$NOW" "${SWA[@]}"; SWRC=$?
gb() { awk -v b="$1" 'BEGIN{printf "%.1f", b/1073741824}'; }

# ── 執行 ─────────────────────────────────────────────────────────────
if [ $APPLY = 0 ]; then
  echo "WT-CLEANUP DRY merged=${CNT[MERGED]} stale=${CNT[STALE]} active=${CNT[ACTIVE]} orphan=${CNT[ORPHAN]} freed=$(gb $freed)GB"
  exit 0
fi
[ -z "$FACT_ERR" ] || fail "${FACT_ERR%；}，無法確認 ACTIVE 條件，拒絕 --apply"
done_b=0 dm=0 ds=0 dp=0 sk=0
skip() { sk=$((sk + 1)); echo "SKIP $(qp "$1") $2"; }
for i in "${!A_KIND[@]}"; do
  kind=${A_KIND[$i]} W=${A_W[$i]} BR=${A_BR[$i]} PR=${A_PR[$i]} sz=${A_SZ[$i]}
  name=${W#"$WTD"/}
  [[ "$name" =~ $NAME_RE ]] && [ "$W" = "$WTD/$name" ] || { skip "$W" "路徑不是 $WTD/<合格名稱>"; continue; }
  # 動作前重新收集事實並重跑完整分類（分類到執行之間可能有人開工、派工或開 PR）
  collect_facts
  [ -z "$FACT_ERR" ] || { skip "$W" "執行前重查失敗（${FACT_ERR%；}）"; continue; }
  classify "$W" "$BR" "$PR" nosize
  [ "$C_CLS" = "$kind" ] || { skip "$W" "執行前重查變成 $C_CLS：$C_REASON"; continue; }
  case "$kind" in
    MERGED)
      if g worktree remove -- "${W:?}" 2>&1; then
        dm=$((dm + 1)); done_b=$((done_b + sz)); echo "DO worktree remove $W"
        if [[ "$BR" =~ ^[A-Za-z0-9._/-]+$ ]] && g merge-base --is-ancestor "refs/heads/$BR" main 2>/dev/null; then
          if g branch -d -- "$BR" >/dev/null 2>&1; then echo "DO branch -d $BR"; else skip "$W" "branch -d $BR 被 git 拒絕"; fi
        fi
      else skip "$W" "git worktree remove 失敗（未加 --force）"; fi ;;
    STALE)
      t=$(safe_target "$W") || { skip "$W" "target 路徑不合格，拒絕刪除"; continue; }
      if rm -rf -- "${t:?}"; then ds=$((ds + 1)); done_b=$((done_b + sz)); echo "DO rm -rf $t"; else skip "$W" "rm -rf $t 失敗"; fi ;;
    ORPHAN)   # 只清 $WTD 下、目錄已不存在的登記（不用全域 git worktree prune）
      [ -e "$W" ] && { skip "$W" "目錄存在，不清登記"; continue; }
      if g worktree remove -- "${W:?}" >/dev/null 2>&1; then dp=$((dp + 1)); echo "DO worktree remove（清登記）$W"; else skip "$W" "清登記失敗"; fi ;;
  esac
done
res=DONE; { [ $sk -gt 0 ] || [ $SWRC != 0 ]; } && res=PARTIAL
echo "WT-CLEANUP $res merged=$dm stale=$ds pruned=$dp skipped=$sk active=${CNT[ACTIVE]} orphan=${CNT[ORPHAN]} freed=$(gb $done_b)GB"
[ $sk = 0 ] && [ $SWRC = 0 ]
