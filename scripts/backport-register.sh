#!/usr/bin/env bash
# backport 分支登記（lead／triage 用；agent 不得自行以 git 建立 *-backport-v* 分支，git-guard 只放行本腳本）。
# release.sh 只合併登記過、head 與登記相符的 backport 分支（$RFLAGS/backports，repo 外）。
#   backport-register.sh <TaskID|main 上的合併 sha> <X.Y.Z>
#       建分支 <TaskID|sha12>-backport-v<X.Y.Z> 與 worktree <ROOT>-wt/<分支>，並登記（尚未封存）。TaskID 不必已合入 main（出版阻斷修正先修本線，
#       使用者 2026-12-09；同一修正再以 RELEASE-v<X.Y.Z>-<slug> 分支走批次 forward-merge 到 main）。
#       基底：待正式線＝該線最新 rc tag；hotfix 線＝該系列最新正式版（release.sh 每個 hotfix rc 都從它重建）。
#       登記當下 main 的位置記下來：backport 只取代那時 main 上已有的該任務（或該合併）合併，之後才合入 main 的修正照常 cherry-pick。
#   backport-register.sh --seal <分支> [--allow-sensitive]
#       swe commit 後封存：記下 head。檢查：從基底開出、有新 commit、與 main 的 merge-base 等於基底的切點（不得合併 main）、
#       沒改到 scripts/、.claude/、.github/、build.rs、Cargo.lock（--allow-sensitive 例外，需 lead 判斷）。之後再改分支須重新 --seal。
#   backport-register.sh --unseal <分支> [--reason <說明>]：撤銷封存（本線不再需要；不動分支與 worktree）＝追加一筆 head「-」的登記，release.sh 不再採用也不再 REJECT
# 最後一行：BACKPORT OK <分支> <基底|head> | BACKPORT FAIL <原因>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
. "$(dirname "$0")/lib-release.sh"
. "$(dirname "$0")/lib-batch.sh"
PLAN_TEXT=$(git -C $ROOT show main:docs/releases/next.md 2>/dev/null)   # 計畫以 main 上已 commit 的版本為準（同 release.sh）
g() { git -C $ROOT "$@"; }
die() { echo "BACKPORT FAIL $*"; exit 1; }
base_of() { # <X.Y.Z> → 基底 tag（凍結線沒有 rc 時＝切點 main commit）
  local v=$1 ser f r
  if is_hotfix "$v"; then ser=${v%.*}
    f=$(g tag -l "v$ser.*" | grep -oP '^v\K\d+\.\d+\.\d+$' | while read -r f; do vgt "$v" "$f" && echo "$f"; done | sort -V | tail -1)
    [ -n "$f" ] || return 1; echo "v$f"; return 0; fi
  g rev-parse -q --verify "refs/tags/v$v" >/dev/null && return 1   # 已是正式版
  plan_field 放棄 | grep -oP '\d+\.\d+\.\d+' | grep -qxF "$v" && return 1   # 計畫放棄的線不再出 rc
  r=$(g tag -l "v$v-rc.*" | sort -V | tail -1); [ -n "$r" ] && { echo "$r"; return 0; }
  cut_main "$v"; }   # 凍結但 rc.1 尚未成功：基底＝切點紀錄的 main commit

if [ "${1:-}" = --unseal ]; then br=${2:-}; why=""; [ "${3:-}" = --reason ] && why=${4:-}
  read -r _ key v head tip _ < <(bp_entry "$br"); [ -n "${key:-}" ] || die "登記檔沒有 ${br:-（空）}"; [ "$head" != - ] || die "$br 尚未封存或已撤銷封存"
  echo "$br $key $v - $tip -" >> "$BPREG"; log release "backport 撤銷封存 $br（原 head ${head:0:7}${why:+；$why}）"; echo "BACKPORT OK $br unsealed"; exit 0; fi
if [ "${1:-}" = --seal ]; then
  br=${2:-}; flags=-; [ "${3:-}" = --allow-sensitive ] && flags=allow-sensitive
  read -r key v < <(python3 -I "$ROOT/scripts/py/task_ids.py" backport-branch "$BACKLOG" "$br") || die "分支名須為 <TaskID|sha12>-backport-v<X.Y.Z>：${br:-（空）}"   # TaskID 文法正本 task_ids.py
  head=$(g rev-parse -q --verify "refs/heads/$br") || die "沒有分支 $br"
  bt=$(base_of "$v") || die "v$v 不是待正式線或 hotfix 線"; base=$(g rev-parse "$bt^{commit}")
  [ "$head" != "$base" ] && g merge-base --is-ancestor "$base" "$head" || die "$br 不是從 $bt 開出或沒有新 commit"
  [ "$(g merge-base "$head" main)" = "$(g merge-base "$base" main)" ] || die "$br 合併過 main（與 main 的 merge-base 不等於 $bt 的切點）；請從 $bt 重開，只套該修正"
  if [ "$flags" = - ] && bad=$(g diff --no-renames --name-only "$base" "$head" | grep -E "$SENSITIVE_RE"); then die "$br 改到受保護路徑：$(paste -sd' ' <<<"$bad")（確認必要後加 --allow-sensitive）"; fi
  # rustfmt 式整檔變動（非新增檔單檔 > GUARD_FIX_MAX_LINES 行，預設 300）：拆單（使用者 2026-12-09；與 merge-guard.sh 第 4 項同一函式）
  if [ "$flags" = - ] && bad=$(fix_scope_check $ROOT "$base" "$head" | grep -v "^改到 .github"); then die "$br $bad——請拆單：backport 只留讓本線恢復的最小修正（確認必要後加 --allow-sensitive）"; fi
  tip=$(awk -v b="$br" '$1==b && $5!="-" {t=$5} END {print t}' "$BPREG" 2>/dev/null)
  [ -n "$tip" ] || tip=$(g rev-parse main)   # 未經本腳本建立的分支：以封存當下的 main 為準
  echo "$br $key $v $head $tip $flags" >> "$BPREG"
  log release "backport 封存 $br @ ${head:0:7}（$bt；main ${tip:0:7}；$flags）"
  # 封存當下就預警：release.sh 不會採用（任務合併已在本線基底等）→ 印同一行 BPSKIP（release.sh --plan-picks 唯讀；2026-12-22 BACKPORT-silent-skip）
  bash "$(dirname "$0")/release.sh" --plan-picks "$v" 2>/dev/null | grep -F "BPSKIP $br " | while read -r w; do echo "⚠ $w"; log release "封存預警 $w"; done
  echo "BACKPORT OK $br ${head:0:12}"; exit 0
fi

key=${1:-}; v=${2:-}; v=${v#v}; front=""
[[ $v =~ $SEMVER_RE ]] || die "用法：backport-register.sh <TaskID|main 合併 sha> <X.Y.Z> ｜ --seal <分支> [--allow-sensitive] ｜ --unseal <分支> [--reason <說明>]"
if python3 -I "$ROOT/scripts/py/task_ids.py" key "$BACKLOG" "$key"; then   # backlog 的 ID（OMMD-UTF8-ERROR 等）或舊格式 <大寫>-<數字>
  [ -n "$(task_merges_of "$key")" ] || front=1   # 先修本線（2026-12-09）：main 上還沒有該任務的合併也可登記
elif [[ $key =~ ^[0-9a-f]{7,40}$ ]]; then
  c=$(main_merge "$key") || die "$key 不是 main 上的合併"; key=${c:0:12}
else die "第一個參數須為 TaskID 或 main 上的合併 sha：${key:-（空）}"; fi
bt=$(base_of "$v") || die "v$v 不是待正式線或 hotfix 線（開放線尚未切分支，不需要 backport）"
br=$key-backport-v$v; wt=$ROOT-wt/$br
g rev-parse -q --verify "refs/heads/$br" >/dev/null && die "分支 $br 已存在（要重做請先由 lead 刪除該分支與 worktree）"
g worktree add -b "$br" "$wt" "$bt" >/dev/null 2>&1 || die "無法從 $bt 建立 $br"
echo "$br $key $v - $(g rev-parse main) -" >> "$BPREG"
log release "backport 建立 $br（$bt；worktree $wt）"
echo "worktree：$wt（swe 在這裡 commit，不寫合併單、不合併 main；完成後 lead 執行 backport-register.sh --seal $br）"
[ -n "$front" ] && echo "先修本線：$key 尚未合入 main。封存後 release.sh 下一輪合併本分支；同一修正另從 main 開 RELEASE-v$v-<slug> 分支 git cherry-pick -x 本分支的 commit，走一般批次 forward-merge 到 main"
echo "BACKPORT OK $br $bt"
