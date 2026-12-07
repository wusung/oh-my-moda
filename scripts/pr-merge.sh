#!/usr/bin/env bash
# 批次分支經 GitHub PR 合入 main（使用者 2026-12-07：「這一段進 main 改用發 gh PR 送 merge」）。只由 batch-done.sh 呼叫。
# 用法：pr-merge.sh batch-<YYYYMMDD-HHMM>
# 流程：push-remote.sh（main＋tag，讓 PR 的 base 是最新 main）→ push-remote.sh --branch（gitleaks 後推批次分支）
#       → gh pr create → gh pr merge --merge --match-head-commit <測過的 commit>（只能用 merge commit：squash／rebase 會改掉
#       「Merge branch '<TaskID>-…'」與 hash，release.sh 的任務辨識、revert、cherry-pick 都靠它）→ fetch origin main → 刪遠端批次分支。
# 冪等：同一分支已有 MERGED 的 PR，且 head 相同或其 merge commit 已在批次分支裡（batch-done.sh 重跑）→ 直接沿用。
# 最後一行：PR MERGED #<n> <merge commit 40 位> | PR FAIL <原因>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
B=${1:-}; [[ $B =~ ^batch-[0-9]{8}-[0-9]{4}$ ]] || { echo "PR FAIL 分支名須為 batch-<YYYYMMDD-HHMM>：${B:-（空）}"; exit 1; }
cd "$ROOT" || exit 1
fail() { log pr "FAIL $B $1"; echo "PR FAIL $1"; exit 1; }
SHA=$(git rev-parse -q --verify "refs/heads/$B") || fail "沒有分支 $B"
command -v gh >/dev/null || fail "沒有 gh"
REPO=$(gh repo view --json nameWithOwner -q .nameWithOwner 2>/dev/null) || fail "gh repo view 失敗（gh 未登入？）"

pr=$(gh pr list --head "$B" --state all --json number,state,headRefOid,mergeCommit -q '.[0]' 2>/dev/null)
pm=$( [ -n "$pr" ] && jq -r '.mergeCommit.oid // empty' <<<"$pr")
if [ -n "$pr" ] && [ "$(jq -r .state <<<"$pr")" = MERGED ] && { [ "$(jq -r .headRefOid <<<"$pr")" = "$SHA" ] || { [ -n "$pm" ] && git merge-base --is-ancestor "$pm" "$SHA" 2>/dev/null; }; }; then
  n=$(jq -r .number <<<"$pr"); M=$(jq -r .mergeCommit.oid <<<"$pr"); log pr "$B 已由 PR #$n 合併（沿用）"
else
  r=$(bash "$ROOT/scripts/push-remote.sh" 2>&1 | tail -1); [[ $r == "PUSH OK"* || $r == "PUSH SKIP main 與"* ]] || fail "push main：$r"
  r=$(bash "$ROOT/scripts/push-remote.sh" --branch "$B" 2>&1 | tail -1); [[ $r == "PUSH OK"* ]] || fail "push 批次分支：$r"
  tasks=$(git log --merges --format=%s "main..$B" | grep -oP "^Merge branch '\K[A-Z]+-[0-9]+[a-z]?" | sort -u | paste -sd' ')
  if [ -n "$pr" ] && [ "$(jq -r .state <<<"$pr")" = OPEN ]; then n=$(jq -r .number <<<"$pr")
  else
    body=$(mktemp); { echo "platform 批次 \`$B\` 合入 main（batch-done.sh 自動建立）。"; echo
      echo "- 任務：${tasks:-（無）}"; echo "- 測過的 commit：\`$SHA\`"
      [ -f "$ROOT/docs/batches/${B#batch-}.md" ] && echo "- 批次報告：docs/batches/${B#batch-}.md"
      echo; echo "只能用 merge commit 合併（release.sh 依 \`Merge branch '<TaskID>-…'\` 辨識任務）。"; } > "$body"
    url=$(gh pr create --base main --head "$B" --title "$B：${tasks:-批次}" --body-file "$body" 2>&1); rm -f "$body"
    n=$(grep -oP '/pull/\K\d+' <<<"$url" | tail -1); [ -n "$n" ] || fail "gh pr create：$(tail -2 <<<"$url" | tr '\n' ' ' | cut -c1-300)"
    log pr "$B → PR #$n（$tasks）"
  fi
  # GitHub 計算 mergeable 需要幾秒：最多重試 6 次（每次 10 秒）；--match-head-commit 保證合入的就是測過的 commit
  for try in 1 2 3 4 5 6; do
    out=$(gh pr merge "$n" --merge --match-head-commit "$SHA" 2>&1) && break
    grep -qiE 'not mergeable|mergeable state|try again|is not in a mergeable' <<<"$out" || fail "gh pr merge #$n：$(tail -2 <<<"$out" | tr '\n' ' ' | cut -c1-300)"
    [ $try = 6 ] && fail "gh pr merge #$n 6 次都不可合併：$(tail -1 <<<"$out" | cut -c1-200)"; sleep 10
  done
  M=$(gh pr view "$n" --json mergeCommit -q .mergeCommit.oid 2>/dev/null)
fi
[[ $M =~ ^[0-9a-f]{40}$ ]] || fail "取不到 PR #$n 的 merge commit"
timeout 120 git fetch -q origin main 2>&1 | tail -2 || true
git cat-file -e "$M^{commit}" 2>/dev/null || fail "fetch 後本機沒有 merge commit $M"
git merge-base --is-ancestor "$SHA" "$M" || fail "merge commit $M 不含測過的 $SHA"
gh api -X DELETE "repos/$REPO/git/refs/heads/$B" >/dev/null 2>&1 || log pr "刪遠端分支 $B 失敗（不影響合入）"
log pr "MERGED $B PR #$n → ${M:0:7}"
echo "PR MERGED #$n $M"
