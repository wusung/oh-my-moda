#!/usr/bin/env bash
# 清理 oh-my-moda-wt/ 下的任務 worktree（降低磁碟用量）。預設 dry-run（唯讀），--apply 才執行。
# 決定：使用者 2026-12-08「sccache 跟清理 worktree 也做」；執行者 coordinator（審查 dry-run 後才 --apply）。規則正本：skill reference/lifecycle.md §7。
# 用法：bash scripts/wt-cleanup.sh [--apply]
# 分類（每個 worktree 一個，依序判定）：
#   KEEP    不得碰：主 tree、develop、release-v*／hotfix-v*（release.sh）、batch-*（批次腳本）、*-swe-ommd（swe-ommd 試跑，roles.md）、
#           *-backport-v*（backport-register.sh）、release/*・hotfix/* 分支；未合入但最後修改 6～24 小時；STALE 但沒有 target/
#   ACTIVE  不動：herdr pane cwd 或任何行程 cwd 在其中；有未提交改動（含未追蹤檔）或 git status 失敗；分支在進行中的批次
#           （handoff/BATCH-<id>-platform.md 但 main 沒有 docs/batches/<id>.md，或 batch-<id> PR 仍開著）；
#           合併單未結（分支未合入 main 且有對應合併單＝待批次）或 verify-fail 比分支最新 commit 新（等修正，原分支續做）；最後修改 < 6 小時
#   MERGED  分支 HEAD 是 main 的祖先、乾淨、非 ACTIVE → git worktree remove（不加 --force）＋git branch -d
#   STALE   未合入、乾淨、非 ACTIVE、最後修改 > 24 小時 → 只刪 <worktree>/oh-my-moda/target（保留原始碼與分支）
#   ORPHAN  oh-my-moda-wt/ 下的目錄不在 git worktree list，或 git 標 prunable → 只列出；--apply 只做 git worktree prune，不刪目錄
# 「最後修改」＝max(HEAD commit 時間、worktree reflog 最後一筆的時間戳、target/ 與 .git 以外檔案的 mtime)。
# --apply 前每個動作重查 cwd 與未提交改動；herdr 或 gh 查詢失敗時 --apply 拒絕執行（dry-run 印 WARN，相關條件視為未知）。
# 安全：刪 target 只接受嚴格的 <WT>/<名稱>/oh-my-moda/target（不是符號連結、realpath 相同、${var:?} 防空值）。
# 環境（測試用）：WT_CLEANUP_ROOT（主 repo）、WT_CLEANUP_DIR（worktree 上層目錄）、WT_CLEANUP_NOW（現在的 epoch 秒）。
# 每個 worktree 一行：<類別> <路徑> <分支> <大小> <理由>；--apply 動作行 DO|SKIP …
# 最後一行：WT-CLEANUP DRY|DONE merged=<n> stale=<n> active=<n> orphan=<n> freed=<估計GB> | WT-CLEANUP FAIL <原因>
set -u
ROOT=${WT_CLEANUP_ROOT:-/home/ubuntu/Workspace/oh-my-moda}
WTD=${WT_CLEANUP_DIR:-$ROOT-wt}
NOW=${WT_CLEANUP_NOW:-$(date +%s)}
HANDOFF=$ROOT/handoff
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

# ── 事實收集 ──────────────────────────────────────────────────────────
WARN=0
# 1 使用中的 cwd：herdr 所有 pane（cwd、foreground_cwd）＋本使用者所有行程的 /proc/*/cwd
CWDS=$(herdr pane list 2>/dev/null | jq -r '.result.panes[]? | .cwd // empty, .foreground_cwd // empty' 2>/dev/null)
if [ -z "$CWDS" ]; then echo "WARN herdr pane list 查詢失敗或沒有 pane（無法確認 agent cwd）"; WARN=1; fi
proc_cwds() { local p; for p in /proc/[0-9]*; do [ "${p#/proc/}" = $$ ] && continue; readlink "$p/cwd" 2>/dev/null; done | sed 's/ (deleted)$//'; }
PCWDS=$(proc_cwds | sort -u)
in_use() { # $1=worktree 路徑：任何 cwd 等於它或在它底下
  local c; while IFS= read -r c; do { [ "$c" = "$1" ] || [[ "$c" == "$1"/* ]]; } && return 0; done <<<"$CWDS
$PCWDS"; return 1; }
# 2 進行中的批次：BATCH 單存在但 main 沒有報告，或 batch-<id> PR 仍開著
OPENPR=$(cd "$ROOT" && gh pr list --state open --limit 200 --json headRefName --jq '.[].headRefName' 2>/dev/null); prc=$?
[ $prc = 0 ] || { echo "WARN gh pr list 查詢失敗（無法確認開著的批次 PR）"; WARN=1; }
OPENB=()
for f in "$HANDOFF"/BATCH-*-platform.md; do
  [ -f "$f" ] || continue
  id=$(basename "$f" -platform.md); id=${id#BATCH-}
  if ! g cat-file -e "main:docs/batches/$id.md" 2>/dev/null || grep -qxF "batch-$id" <<<"$OPENPR"; then OPENB+=("$f"); fi
done
in_open_batch() { # $1=worktree $2=分支
  local f; for f in "${OPENB[@]}"; do
    grep -qP "\Q$1\E(?![\w.-])" "$f" && return 0
    [ -n "$2" ] && grep -qP "\|\s*\Q$2\E\s*\|" "$f" && return 0
  done; return 1; }
# 3 合併單／退回單（以分支名、Task ID、合併單 **Worktree:** 欄對應）
task_id() { grep -oP '^[A-Za-z]+-[0-9]+[a-z]?' <<<"$1" | head -1; }
merge_orders() { # $1=worktree $2=分支 → 對應的合併單路徑
  local id; id=$(task_id "$2")
  { [ -f "$HANDOFF/$2-merge-platform.md" ] && echo "$HANDOFF/$2-merge-platform.md"
    [ -n "$id" ] && [ -f "$HANDOFF/$id-merge-platform.md" ] && echo "$HANDOFF/$id-merge-platform.md"
    grep -lP "^\*\*Worktree( path)?(：|:)\*\*\s*\`?\Q$1\E(/oh-my-moda)?/?\`?\s*$" "$HANDOFF"/*-merge-platform.md 2>/dev/null; } | sort -u; }
verify_fails() { local id; id=$(task_id "$2")
  { [ -f "$HANDOFF/$2-verify-fail.md" ] && echo "$HANDOFF/$2-verify-fail.md"
    [ -n "$id" ] && [ -f "$HANDOFF/$id-verify-fail.md" ] && echo "$HANDOFF/$id-verify-fail.md"; } | sort -u; }
# verify-fail 未結＝比分支最新 commit 新，且之後沒有重交合併單、main 也沒有該任務更新的批次合併；
#   單內寫了別的 worktree／分支而沒提到本 worktree 時不算本 worktree 的（同任務常有多個 swe worktree）
vf_open() { # $1=verify-fail $2=worktree $3=分支 $4=分支最新 commit 時間
  local vf=$1 W=$2 BR=$3 hc=$4 t id mt mr
  t=$(stat -c %Y "$vf"); [ "$t" -gt "$hc" ] || return 1
  id=$(basename "$vf" -verify-fail.md); id=$(task_id "$id")
  for mr in "$HANDOFF/$id"*-merge-platform.md; do [ -f "$mr" ] && [ "$(stat -c %Y "$mr")" -gt "$t" ] && return 1; done
  mt=$(g log -1 main --merges --grep "^Merge branch '$id-" --format=%ct 2>/dev/null); [ -n "$mt" ] && [ "$mt" -gt "$t" ] && return 1
  if ! grep -qP "\Q$W\E(?![\w.-])" "$vf" && { [ -z "$BR" ] || ! grep -qP "(?<![\w.-])\Q$BR\E(?![\w.-])" "$vf"; }; then
    grep -qP "oh-my-moda-wt/\Q$id\E-|(?<![\w.-])\Q$id\E-swe-" "$vf" && return 1
  fi
  return 0; }
# 合併單本身指向別的 worktree（**Worktree:** 欄存在且不是本 worktree）就不算本 worktree 的
mr_points_elsewhere() { local w; w=$(grep -oP '^\*\*Worktree( path)?(：|:)\*\*\s*`?\K[^`\s]+' "$1" 2>/dev/null | head -1); w=${w%/}; w=${w%/oh-my-moda}
  [ -n "$w" ] && [ "$w" != "$2" ]; }

size_b() { du -sb "$1" 2>/dev/null | cut -f1; }
human() { awk -v b="${1:-0}" 'BEGIN{ if (b >= 1073741824) printf "%.1fG", b/1073741824; else printf "%dM", b/1048576 }'; }
last_mod() { # $1=worktree $2=gitdir
  local c r f
  c=$(git -C "$1" log -1 --format=%ct HEAD 2>/dev/null || echo 0)
  # reflog 取最後一筆的時間戳（內容），不用檔案 mtime：gc／reflog expire 會整批改寫 logs/HEAD 的 mtime（2026-12-08 實測全部同一秒）
  r=$(tail -1 "$2/logs/HEAD" 2>/dev/null | cut -f1 | awk '{print $(NF-1)}')
  f=$(find "$1" \( -name target -o -name 'target-*' -o -name .git \) -prune -o -type f -printf '%T@\n' 2>/dev/null | sort -n | tail -1)
  printf '%s\n%s\n%s\n' "${c:-0}" "${r:-0}" "${f%.*}" | sort -n | tail -1; }
safe_target() { # 回傳嚴格合法的 target 路徑，否則失敗
  local w=$1 name t
  name=${w#"$WTD"/}
  case "$name" in ""|*/*|.|..) return 1 ;; esac
  [ "$w" = "$WTD/$name" ] && [ ! -L "$w" ] && [ ! -L "$w/oh-my-moda" ] || return 1
  t=$w/oh-my-moda/target
  [ -d "$t" ] && [ ! -L "$t" ] && [ "$(realpath -e -- "$t" 2>/dev/null)" = "$WTD/$name/oh-my-moda/target" ] || return 1
  echo "$t"; }
dirty() { local s; s=$(git -C "$1" status --porcelain 2>/dev/null) || { echo "ERR"; return; }; [ -n "$s" ] && wc -l <<<"$s"; }

# ── 分類 ─────────────────────────────────────────────────────────────
declare -A REG=()
n_m=0 n_s=0 n_a=0 n_o=0 n_k=0 freed=0
ACTS=()
out() { printf '%s %s %s %s %s\n' "$1" "$2" "${3:--}" "$(human "$4")" "$5"; }
PORC=$(g worktree list --porcelain)
while IFS=$'\t' read -r W BR PRUNE; do
  [ -n "$W" ] || continue
  REG[$W]=1
  case "$W" in "$WTD"/*) ;; *) continue ;; esac   # 只處理 oh-my-moda-wt/ 下（主 tree 與其他位置的 worktree 不碰）
  name=${W#"$WTD"/}
  if [ -n "$PRUNE" ] || [ ! -d "$W" ]; then n_o=$((n_o + 1)); out ORPHAN "$W" "$BR" 0 "git 已登記但目錄不存在（prunable）→ --apply 只做 git worktree prune"; continue; fi
  sz=$(size_b "$W")
  case "$name" in */*) n_k=$((n_k + 1)); out KEEP "$W" "$BR" 0 "不是 $WTD 的直接子目錄，不處理"; continue ;; esac
  case "$name|$BR" in
    develop\|*|release-v*|hotfix-v*|batch-*|*-swe-ommd\|*|*\|*-swe-ommd|*-backport-v*|*\|release/*|*\|hotfix/*)
      n_k=$((n_k + 1)); out KEEP "$W" "$BR" "$sz" "受保護（develop／release／hotfix／batch／swe-ommd／backport，由各自腳本或角色管理）"; continue ;;
  esac
  gd=$(git -C "$W" rev-parse --absolute-git-dir 2>/dev/null)
  lm=$(last_mod "$W" "$gd"); age=$(( (NOW - lm) / 3600 ))
  reason=""
  in_use "$W" && reason="有 agent／行程的 cwd 在其中"
  if [ -z "$reason" ]; then d=$(dirty "$W"); [ "$d" = ERR ] && reason="git status 失敗（無法確認是否乾淨）"; [ -n "$d" ] && [ "$d" != ERR ] && reason="有 $d 個未提交改動／未追蹤檔"; fi
  [ -z "$reason" ] && in_open_batch "$W" "$BR" && reason="在進行中的批次（批次單或開著的 PR）"
  merged=0
  if [ -n "$BR" ]; then g merge-base --is-ancestor "refs/heads/$BR" main 2>/dev/null && merged=1
  else g merge-base --is-ancestor "$(git -C "$W" rev-parse HEAD 2>/dev/null)" main 2>/dev/null && merged=1; fi
  if [ -z "$reason" ]; then
    hc=$(git -C "$W" log -1 --format=%ct HEAD 2>/dev/null || echo 0)
    for vf in $(verify_fails "$W" "$BR"); do vf_open "$vf" "$W" "$BR" "$hc" && { reason="verify-fail 未結，等修正（$(basename "$vf")）"; break; }; done
  fi
  if [ -z "$reason" ] && [ $merged = 0 ]; then
    for mr in $(merge_orders "$W" "$BR"); do mr_points_elsewhere "$mr" "$W" && continue; reason="合併單未結，待批次（$(basename "$mr")）"; break; done
  fi
  [ -z "$reason" ] && [ "$age" -lt 6 ] && reason="最後修改 ${age} 小時前（< 6 小時）"
  if [ -n "$reason" ]; then n_a=$((n_a + 1)); out ACTIVE "$W" "$BR" "$sz" "$reason"; continue; fi
  if [ $merged = 1 ]; then
    n_m=$((n_m + 1)); freed=$((freed + sz)); out MERGED "$W" "$BR" "$sz" "HEAD 已在 main、乾淨、最後修改 ${age} 小時前 → worktree remove＋branch -d"
    ACTS+=("MERGED|$W|$BR|$sz"); continue
  fi
  if [ "$age" -lt 24 ]; then n_k=$((n_k + 1)); out KEEP "$W" "$BR" "$sz" "未合入、最後修改 ${age} 小時前（6～24 小時，保留）"; continue; fi
  if t=$(safe_target "$W"); then
    ts=$(size_b "$t"); n_s=$((n_s + 1)); freed=$((freed + ts))
    out STALE "$W" "$BR" "$ts" "未合入、乾淨、最後修改 ${age} 小時前 → 只刪 oh-my-moda/target（worktree 共 $(human "$sz")）"
    ACTS+=("STALE|$W|$BR|$ts")
  elif [ -e "$W/oh-my-moda/target" ] || [ -L "$W/oh-my-moda/target" ]; then
    n_a=$((n_a + 1)); out ACTIVE "$W" "$BR" "$sz" "target 路徑不合格（符號連結或逃逸），拒絕刪除，請人工確認"
  else n_k=$((n_k + 1)); out KEEP "$W" "$BR" "$sz" "未合入、最後修改 ${age} 小時前，但沒有 target/ 可刪"; fi
done < <(awk '/^worktree /{if(w!="")print w"\t"b"\t"p; w=substr($0,10); b=""; p=""} /^branch /{b=substr($0,8); sub(/^refs\/heads\//,"",b)} /^prunable/{p="prunable"} END{if(w!="")print w"\t"b"\t"p}' <<<"$PORC")
# 目錄存在但不在 git worktree list
for d in "$WTD"/*/; do
  d=${d%/}; [ -e "$d" ] || continue
  [ -n "${REG[$d]:-}" ] && continue
  n_o=$((n_o + 1)); out ORPHAN "$d" - "$(size_b "$d")" "目錄不在 git worktree list（不明目錄，不刪，交 coordinator 決定）"
done

echo "KEEP-TOTAL $n_k"
# ── 執行 ─────────────────────────────────────────────────────────────
if [ $APPLY = 0 ]; then
  echo "WT-CLEANUP DRY merged=$n_m stale=$n_s active=$n_a orphan=$n_o freed=$(awk -v b=$freed 'BEGIN{printf "%.1f", b/1073741824}')GB"
  exit 0
fi
[ $WARN = 0 ] || fail "herdr 或 gh 查詢失敗，無法確認 ACTIVE 條件，拒絕 --apply"
done_b=0
for a in "${ACTS[@]}"; do
  IFS='|' read -r kind W BR sz <<<"$a"
  # 動作前重查：cwd 與未提交改動（分類到執行之間可能有人進來）
  CWDS=$(herdr pane list 2>/dev/null | jq -r '.result.panes[]? | .cwd // empty, .foreground_cwd // empty' 2>/dev/null); PCWDS=$(proc_cwds | sort -u)
  if in_use "$W"; then echo "SKIP $W 執行前發現 cwd 在使用中"; continue; fi
  d=$(dirty "$W"); if [ -n "$d" ]; then echo "SKIP $W 執行前發現未提交改動（$d）"; continue; fi
  case "$kind" in
    MERGED)
      case "$W" in "$WTD"/*/*|"$WTD"/) echo "SKIP $W 路徑不在 $WTD/<名稱>"; continue ;; "$WTD"/?*) ;; *) echo "SKIP $W 路徑逃逸"; continue ;; esac
      if g worktree remove -- "${W:?}" 2>&1; then
        done_b=$((done_b + sz)); echo "DO worktree remove $W"
        if [ -n "$BR" ] && g merge-base --is-ancestor "refs/heads/$BR" main 2>/dev/null; then g branch -d -- "$BR" >/dev/null 2>&1 && echo "DO branch -d $BR" || echo "SKIP branch -d $BR（git 拒絕）"; fi
      else echo "SKIP $W git worktree remove 失敗（未加 --force）"; fi ;;
    STALE)
      t=$(safe_target "$W") || { echo "SKIP $W target 路徑不合格，拒絕刪除"; continue; }
      rm -rf -- "${t:?}" && { done_b=$((done_b + sz)); echo "DO rm -rf $t"; } ;;
  esac
done
[ $n_o -gt 0 ] && g worktree prune && echo "DO git worktree prune"
echo "WT-CLEANUP DONE merged=$n_m stale=$n_s active=$n_a orphan=$n_o freed=$(awk -v b=$done_b 'BEGIN{printf "%.1f", b/1073741824}')GB"
