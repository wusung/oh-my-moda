#!/usr/bin/env bash
# 非批次 PR（head 分支 pr/<slug>，coordinator 以 pr-open.sh 開）合入 main。
#   使用者 2026-12-08：「現在修改應該都是送 PR」「platform 應該是處理 PR merge 到 main」。批次 PR（batch-*）仍走 batch-done.sh／pr-merge.sh。
# 用法：bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-land.sh <PR 編號>   platform 執行（推進器規則 10d 通知）：判定 → 合併 → 本機 main 同步
#       pr-land.sh --check <PR 編號>   唯讀（不改 GitHub、不動本機 main；本機沒有 PR head 時只 fetch 該分支物件）：判定能否合併
#       pr-land.sh --scan              推進器規則 10d：每個 OPEN 的 pr/* PR 印一行 --check 結果、每個已合併但本機未同步的 PR 印 PR SYNC #<n>；
#                                      FAIL 通知 coordinator（同一 PR head 一次）
# 合併條件（全部成立才合併）：
#   head 分支符合 ^pr/[a-z0-9][a-z0-9._-]{0,60}$、base＝main、head 在本 repo（非 fork）、OPEN、mergeable＝MERGEABLE（UNKNOWN → WAIT）；
#   PR 不動 crates／Cargo.toml／Cargo.lock（程式碼只走批次，推進器規則 7b）；主 working tree 沒有和 PR 改動重疊的未提交檔（否則合併後無法 ff → WAIT）；
#   ci-result.sh --pr <n> --timeout ${PR_LAND_CI_TIMEOUT:-0} --baseline <merge-base main head> --require scripts-e2e,lint 為 PASS／NOREGRESS
#   （main 的 build-test 有既知失敗，以基準比較），且判定的 run commit＝PR head。PENDING → WAIT；FAIL／NEWFAIL／ERROR → FAIL。
# 合併：gh pr merge <n> --merge --match-head-commit <head>（只用 merge commit，理由同 pr-merge.sh；head 在判定後被推新 commit → GitHub 拒絕 → WAIT）。
# 本機 main 同步（不 reset、不改寫歷史）：fetch origin main → 本機 main 已含 merge commit：不動；本機 main 是其祖先：主 tree ff；
#   本機 main 有 GitHub 沒有的 commit（推進器規則 11 自動提交的交接單、PM／lead 在 main 的文件 commit）→ git merge-tree 產生
#   「merge commit（第一親代）＋本機 main」的同步 commit，主 tree ff 到它；期間 main 又前進就重算（最多 5 次）。
#   主 tree 不在 main、或未提交改動擋住 ff → WAIT（已合入 GitHub；留標記 docs/coordination/.pr-land-sync/<n>，推進器提示 platform 重跑）。
# 合併後刪除遠端 pr/ 分支（只在遠端 head 已含於 merge commit 時）。冪等：PR 已合併 → 只做同步與刪分支，回「（已合入）」。flock 序列化。
# FAIL（一般模式、--scan）以【回覆 coordinator】通知 coordinator（wD:p12），同一 PR head 只通知一次；WAIT 不通知。
# 最後一行：PR MERGED #<n> <merge commit 40 位>[（已合入）] | PR READY #<n> <head 40 位>（--check） | PR WAIT #<n> <原因> | PR FAIL #<n> <原因>
#   --scan：最後一行 PRLAND SCAN <PR 數> | PRLAND SCAN FAIL <原因>
# exit：MERGED／READY／SCAN 0；FAIL 1；WAIT 2
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
PR_RE='^pr/[a-z0-9][a-z0-9._-]{0,60}$'   # 與 push-remote.sh --branch 相同
COORDP=wD:p12; SYNC=$COORD/.pr-land-sync
MODE=run; case "${1:-}" in --check) MODE=check; shift ;; --scan) MODE=scan; shift ;; esac
cd "$ROOT" || exit 1
command -v gh >/dev/null && command -v jq >/dev/null || { echo "PR FAIL #${1:-?} 沒有 gh／jq"; exit 1; }
REPO=""; need_repo() { [ -n "$REPO" ] || REPO=$(gh repo view --json nameWithOwner -q .nameWithOwner 2>/dev/null) && [[ $REPO =~ ^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$ ]]; }
notify() { # <n> <head>：通知 coordinator（同一 PR head 一次）；原因在 $3
  local k=$COORD/.pr-land-notified-$1-${2:0:12}; [ -f "$k" ] && return 0
  command herdr agent prompt "$COORDP" "【回覆 coordinator】pr-land.sh：PR #$1（head ${2:0:12}）不合併：${3:0:400}。請修正後在 pr/ 分支 commit，再執行 bash $ROOT/scripts/pr-open.sh 重推；CI 有結論後推進器規則 10d 會再通知 platform。" >/dev/null 2>&1 && touch "$k"; }

if [ "$MODE" = scan ]; then
  l=$(gh pr list --state open --base main --limit 100 --json number,headRefName,headRefOid,isCrossRepository 2>/dev/null) || { echo "PRLAND SCAN FAIL gh pr list 失敗"; exit 1; }
  c=0
  while IFS=$'\t' read -r num h; do
    [ -n "$num" ] || continue; c=$((c+1))
    r=$(bash "$0" --check "$num" 2>&1 | tail -1); echo "$r"
    [[ $r == "PR FAIL #$num "* ]] && notify "$num" "$h" "${r#PR FAIL #"$num" }"
  done < <(jq -r --arg re "$PR_RE" '.[]|select(.isCrossRepository==false and (.headRefName|test($re)))|[.number,.headRefOid]|@tsv' <<<"$l")
  for f in "$SYNC"/*; do [ -f "$f" ] && [[ ${f##*/} =~ ^[0-9]+$ ]] && echo "PR SYNC #${f##*/}"; done
  echo "PRLAND SCAN $c"; exit 0
fi

n=${1:-}; [[ $n =~ ^[0-9]+$ ]] || { echo "PR FAIL #? 用法：pr-land.sh [--check] <PR 編號> | --scan"; exit 1; }
BR=""; HEAD_OID=""
wait_() { echo "PR WAIT #$n $1"; exit 2; }
fail() { [ "$MODE" = run ] && [[ $BR =~ $PR_RE && $HEAD_OID =~ ^[0-9a-f]{40}$ ]] && notify "$n" "$HEAD_OID" "$1"
  [ "$MODE" = run ] && log pr "pr-land FAIL #$n ${1:0:200}"; echo "PR FAIL #$n $1"; exit 1; }
if [ "$MODE" = run ]; then exec 9>"$COORD/.pr-land.lock"; flock -w 600 9 || wait_ "另一個 pr-land.sh 執行中"; fi

sync_main() { # <merge commit>：本機 main 帶到含 merge commit（見檔頭）；WAIT／FAIL 直接結束
  local M=$1 C t out _try
  [ "$(git symbolic-ref -q HEAD)" = refs/heads/main ] || wait_ "已合入 GitHub（${M:0:7}），但主 working tree 不在 main，無法同步本機 main；請 triage 處理後重跑 pr-land.sh $n"
  for _try in 1 2 3 4 5; do
    git merge-base --is-ancestor "$M" main && return 0
    if git merge-base --is-ancestor main "$M"; then C=$M
    else
      t=$(git merge-tree --write-tree "$M" main 2>/dev/null) || fail "已合入 GitHub（${M:0:7}），但本機 main 的 commit 與它衝突，無法同步（$(git log --oneline -3 "$M..main" | tr '\n' ' ' | cut -c1-200)）：交 coordinator 裁決"
      C=$(git commit-tree "$(head -1 <<<"$t")" -p "$M" -p "$(git rev-parse main)" -m "Merge main into PR #$n merge ${M:0:7}（本機 main 同步，pr-land.sh）") || fail "建立本機 main 同步 commit 失敗"
    fi
    out=$(git merge -q --ff-only "$C" 2>&1) && return 0
    if grep -qE 'would be overwritten|untracked working tree files' <<<"$out"; then
      log pr "pr-land #$n 已合入 GitHub ${M:0:7}，主 tree 未提交改動擋住本機 main 同步"
      wait_ "已合入 GitHub（${M:0:7}），主 working tree 未提交改動擋住本機 main 同步（$(grep -A3 -E 'would be overwritten|untracked working tree' <<<"$out" | sed -n 2,4p | tr -s ' \t\n' ' ' | cut -c1-200)）：請 triage 清理後重跑 pr-land.sh $n"
    fi
    sleep 1   # main 剛被推進（例：推進器規則 11 自動提交）：重算
  done
  fail "已合入 GitHub（${M:0:7}），本機 main 一直變動，5 次都無法 fast-forward：$(tail -2 <<<"$out" | tr '\n' ' ' | cut -c1-200)"; }

landed() { # <merge commit> [註記]：驗證 merge commit、刪遠端分支、同步本機 main
  local M=$1 rh
  [[ $M =~ ^[0-9a-f]{40}$ ]] || fail "取不到 merge commit"
  timeout 120 git fetch -q origin main >/dev/null 2>&1 || true
  git cat-file -e "$M^{commit}" 2>/dev/null || fail "fetch 後本機沒有 merge commit $M（暫時性，可重跑）"
  [ "$(git rev-list --parents -n1 "$M" | wc -w)" -ge 3 ] || fail "PR 不是以 merge commit 合併（$M）"
  git merge-base --is-ancestor "$HEAD_OID" "$M" || fail "merge commit $M 不含 PR head $HEAD_OID"
  mkdir -p "$SYNC" && echo "$M" > "$SYNC/$n"
  rh=$(timeout 60 git ls-remote origin "refs/heads/$BR" 2>/dev/null | cut -f1)
  if [ -n "$rh" ] && git merge-base --is-ancestor "$rh" "$M" 2>/dev/null; then   # 分支名已驗白名單；遠端有合併後的新 commit 就不刪
    need_repo && gh api -X DELETE "repos/$REPO/git/refs/heads/$BR" >/dev/null 2>&1 || log pr "pr-land #$n 刪除遠端分支 $BR 失敗（不影響合入）"
  fi
  sync_main "$M"
  rm -f "$SYNC/$n"; log pr "pr-land MERGED $BR PR #$n → ${M:0:7}（本機 main $(git rev-parse --short main)）"
  echo "PR MERGED #$n $M${2:-}"; exit 0; }

v=$(gh pr view "$n" --json state,baseRefName,headRefName,headRefOid,isCrossRepository,mergeable,mergeCommit 2>/dev/null) || fail "gh pr view 失敗（PR 不存在或 gh 未登入？）"
BR=$(jq -r '.headRefName // ""' <<<"$v"); HEAD_OID=$(jq -r '.headRefOid // ""' <<<"$v")
st=$(jq -r '.state // ""' <<<"$v"); mg=$(jq -r '.mergeable // ""' <<<"$v"); M=$(jq -r '.mergeCommit.oid // ""' <<<"$v")
[[ $BR == batch-* ]] && fail "批次 PR（$BR）走 batch-done.sh／pr-merge.sh，不由 pr-land.sh 合併"
[[ $BR =~ $PR_RE ]] || fail "head 分支 ${BR:-（空）} 不是 pr/<slug>，pr-land.sh 不處理"
[ "$(jq -r .isCrossRepository <<<"$v")" = false ] || fail "PR 來自 fork，不合併"
[ "$(jq -r .baseRefName <<<"$v")" = main ] || fail "base 不是 main"
[[ $HEAD_OID =~ ^[0-9a-f]{40}$ ]] || fail "取不到 PR head"
case "$st" in
  MERGED) [ "$MODE" = check ] && { echo "PR MERGED #$n $M"; exit 0; }; landed "$M" "（已合入）" ;;
  CLOSED) fail "PR 已關閉（未合併）" ;;
  OPEN) ;;
  *) fail "PR 狀態不明：$st" ;;
esac
case "$mg" in
  MERGEABLE) ;;
  CONFLICTING) fail "與 main 衝突：請在 pr/ 分支合入最新 main 後以 pr-open.sh 重推" ;;
  *) wait_ "GitHub 尚未算出能否合併（mergeable=${mg:-?}）" ;;
esac
git cat-file -e "$HEAD_OID^{commit}" 2>/dev/null || timeout 120 git fetch -q origin "refs/heads/$BR" >/dev/null 2>&1
git cat-file -e "$HEAD_OID^{commit}" 2>/dev/null || wait_ "本機沒有 PR head ${HEAD_OID:0:12}（fetch 失敗？）"
mb=$(git merge-base main "$HEAD_OID") || fail "PR head 與本機 main 沒有共同祖先"
code=$(git diff --name-only "$mb" "$HEAD_OID" -- "$RS/crates" "$RS/Cargo.toml" "$RS/Cargo.lock" | head -3 | paste -sd' ')
[ -z "$code" ] || fail "PR 動到程式碼（$code）：程式碼只走 platform 批次（swe → 合併單），不經 pr/ PR"
ci=$(bash "$ROOT/scripts/ci-result.sh" --pr "$n" --timeout "${PR_LAND_CI_TIMEOUT:-0}" --baseline "$mb" --require scripts-e2e,lint 2>&1); rc=$?
cl=$(tail -1 <<<"$ci" | tr -d '\000-\037' | cut -c1-300)
case "$rc" in
  0) rs=$(grep -oP '^RUN \S+ commit=\K[0-9a-f]{40}' <<<"$ci" | head -1)
     [ "$rs" = "$HEAD_OID" ] || wait_ "CI 判定的 commit ${rs:-?} 不是 PR head ${HEAD_OID:0:12}（PR 剛更新），等新 head 的 CI" ;;
  2) wait_ "$cl" ;;
  *) fail "$cl" ;;
esac
ov=$(comm -12 <(git status --porcelain -uall | cut -c4- | sed 's/.* -> //' | sort -u) <(git diff --name-only "$mb" "$HEAD_OID" | sort -u) | head -3 | paste -sd' ')
[ -z "$ov" ] || wait_ "主 working tree 有和 PR 重疊的未提交改動（$ov），合併後無法同步本機 main：請 triage 清理後重跑"
[ "$MODE" = check ] && { echo "PR READY #$n $HEAD_OID"; exit 0; }

if ! o=$(gh pr merge "$n" --merge --match-head-commit "$HEAD_OID" 2>&1); then
  v=$(gh pr view "$n" --json state,headRefOid,mergeCommit 2>/dev/null)
  [ "$(jq -r '.headRefOid // ""' <<<"$v")" = "$HEAD_OID" ] || wait_ "PR head 在判定後變動（${HEAD_OID:0:12} → $(jq -r '.headRefOid // "?"' <<<"$v" | cut -c1-12)），未合併；等新 head 的 CI"
  [ "$(jq -r '.state // ""' <<<"$v")" = MERGED ] || fail "gh pr merge 失敗（暫時性，可重跑）：$(tail -2 <<<"$o" | tr '\n' ' ' | cut -c1-300)"
fi
log pr "pr-land #$n $BR 已以 merge commit 合併（head ${HEAD_OID:0:7}；$cl）"
landed "$(gh pr view "$n" --json mergeCommit -q '.mergeCommit.oid // empty' 2>/dev/null)"
