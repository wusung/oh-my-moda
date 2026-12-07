#!/usr/bin/env bash
# 撤下 review 不通過的批次：關 PR、刪遠端／本機批次分支與 worktree、寫批次報告 docs/batches/<id>.md（REVIEW FAIL）並 commit。
# 由推進器規則 10b 呼叫：review agent 逐任務退回（handoff/PR-<n>-review.md，verify-fail 已由 pr-merge.sh 寫好）時直接呼叫；
#   使用者退回時等 PM 在裁決單 handoff/PR-<n>-review-fail-pm.md 寫「**裁決完成：**」後呼叫。
# 任務 worktree／分支保留：有 verify-fail 的由 swe-N 修（需求待釐清先由 PM／SA 釐清），其餘下一輪重新批次。
# 用法：batch-abandon.sh <batch id>；最後一行：BATCH-ABANDON OK <id> | BATCH-ABANDON FAIL <原因>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
id=${1:-}; [[ $id =~ ^[0-9]{8}-[0-9]{4}$ ]] || { echo "BATCH-ABANDON FAIL batch id 格式不符：${id:-（空）}"; exit 1; }
B=batch-$id; R=docs/batches/$id.md; cd "$ROOT" || exit 1
git cat-file -e "main:$R" 2>/dev/null && { echo "BATCH-ABANDON OK $id（報告已存在）"; exit 0; }
REPO=$(gh repo view --json nameWithOwner -q .nameWithOwner 2>/dev/null) || { echo "BATCH-ABANDON FAIL gh repo view 失敗"; exit 1; }
sha=$(git rev-parse -q --verify "refs/heads/$B")
pr=""; [ -n "$sha" ] && pr=$(pr_pick "$(gh pr list --head "$B" --state all --json number,state,headRefOid 2>/dev/null || echo '[]')" "$sha")   # 同名分支可能有多個 PR：取有效 PR
n=$(jq -r '.number // empty' <<<"${pr:-null}")
[ "$(jq -r '.state // ""' <<<"${pr:-null}")" = MERGED ] && { echo "BATCH-ABANDON FAIL PR #$n 已合併，不能撤下"; exit 1; }
f=$HANDOFF_DIR/PR-$n-review-fail-pm.md; [ -f "$f" ] || f=$HANDOFF_DIR/PR-$n-review.md
[ -n "$n" ] && [ "$(jq -r .state <<<"$pr")" = OPEN ] && gh pr close "$n" --comment "review 不通過，撤下本批次（handoff/$(basename "$f")）；退回的任務由 swe-N 修正（需求待釐清先由 PM／SA 釐清），其餘下一輪重新送 review。" >/dev/null 2>&1
gh api -X DELETE "repos/$REPO/git/refs/heads/$B" >/dev/null 2>&1 || true
tasks=$(batch_tasks "$B")
[ -d "$ROOT-wt/$B" ] && git worktree remove --force "$ROOT-wt/$B"
git rev-parse -q --verify "refs/heads/$B" >/dev/null && git branch -q -D "$B"
{ echo "# 批次 $id：REVIEW FAIL（PR #${n:-?}，未合入 main）"; echo
  echo "- 任務：${tasks:-（無）}"; echo "- 裁決單：$f"
  echo "- 有 verify-fail 的任務由 swe-N 在原分支修正後重交合併單（需求待釐清先由 PM／SA 釐清）；其餘任務下一輪重新批次並送 review。"
  [ -f "$f" ] && { echo; echo "## 裁決（Reply 區原文，以 > 引用）"; reply_section "$f" | sed 's/^/> /'; }; } > "$R"
git add -- "$R" && git commit -q -m "BATCH-$id: REVIEW FAIL（PR #${n:-?}）" -- "$R" || { echo "BATCH-ABANDON FAIL commit 失敗"; exit 1; }
[ -n "$n" ] && pr_state_cleanup "$n" "$B"
log batch "$B review 不通過，已撤下（PR #${n:-?}）"
echo "BATCH-ABANDON OK $id"
