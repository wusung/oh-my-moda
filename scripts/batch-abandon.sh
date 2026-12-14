#!/usr/bin/env bash
# 撤下批次：關 PR（有的話）、刪遠端（沒有開著的 PR 時）／本機批次分支與 worktree、寫批次報告 docs/batches/<id>.md 並 commit。
# 由推進器規則 10b 呼叫（review agent 逐任務退回、或 PM 在 handoff/PR-<n>-review-fail-pm.md 寫「**裁決完成：**」後），
#   或由 triage 撤下卡住／不合規的批次（--reason；2026-12-08 批次 1854：未開 PR 時舊版只寫了「PR #?」報告、分支與 worktree 沒刪）。
# 冪等：報告已在 main 時不重寫，只清殘留的本機批次分支與 worktree（PR 仍開著就不清，交 triage）。
# --cleanup-only（巡邏用）：只做「報告已在 main 時清殘留」（本機分支／worktree，及沒有開著 PR 的遠端批次分支）；拿不到鎖或沒有報告就 SKIP，不等待、不撤下。
# 「已合入 main」以 main 歷史上有沒有「Merge branch '…' into batch-<id>」判斷（分支等於 main 的空批次、分支已刪除都能正確判斷）。
# 任務 worktree／分支保留：有 verify-fail 的由 swe-N 修（需求待釐清先由 PM／SA 釐清），其餘下一輪重新批次。
# 用法：batch-abandon.sh <batch id> [--reason "<原因>"] | batch-abandon.sh <batch id> --cleanup-only
# 最後一行：BATCH-ABANDON OK <id> … | BATCH-ABANDON SKIP <id> … | BATCH-ABANDON FAIL <原因>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
. "$(dirname "$0")/lib-batch.sh"
id=${1:-}; [[ $id =~ ^[0-9]{8}-[0-9]{4}$ ]] || { echo "BATCH-ABANDON FAIL batch id 格式不符：${id:-（空）}"; exit 1; }
shift; reason=""; cleanup=""
while [ $# -gt 0 ]; do case "$1" in --reason) reason=${2:-}; shift 2 ;; --cleanup-only) cleanup=1; shift ;; *) echo "BATCH-ABANDON FAIL 未知參數 $1"; exit 1 ;; esac; done
B=batch-$id; R=docs/batches/$id.md; cd "$ROOT" || exit 1
exec 7>"$(batch_lock_file "$COORD" "$id")"
if [ -n "$cleanup" ]; then flock -n 7 || { echo "BATCH-ABANDON SKIP $id 有其他批次腳本執行中"; exit 0; }
else flock -w 60 7 || { echo "BATCH-ABANDON FAIL 批次 $id 有其他腳本執行中（batch-merge／batch-done／batch-abandon）"; exit 1; }; fi

sha=$(git rev-parse -q --verify "refs/heads/$B")
landed() { git log main --format=%s | grep -qE "^Merge branch '[^']+' into $B\$"; }
cleanup_remote() {   # 遠端批次分支（批次跑 CI 或開 PR 時由 push-remote.sh --branch 推上）：沒有開著的 PR 才刪；查不到 repo／刪除失敗只 log，不擋本機
  git ls-remote --exit-code --heads origin "$B" >/dev/null 2>&1 || return 0
  local open; open=$(gh pr list --head "$B" --state open --json number -q length 2>/dev/null) || { log batch "$B 無法查 PR，遠端分支保留"; return 0; }
  [ "$open" = 0 ] || { log batch "$B 仍有開著的 PR，遠端分支保留"; return 0; }
  { REPO=$(gh repo view --json nameWithOwner -q .nameWithOwner 2>/dev/null) && gh api -X DELETE "repos/$REPO/git/refs/heads/$B" >/dev/null 2>&1; } \
    && log batch "$B 遠端分支已刪除" || log batch "$B 遠端分支刪除失敗（不擋撤下；之後 pr-merge.sh 開新 PR 前會處理）"
}
cleanup_local() {   # 本機 worktree 與分支
  [ -d "$ROOT-wt/$B" ] && { git worktree remove --force "$ROOT-wt/$B" 2>/dev/null || { rm -rf -- "${ROOT:?}-wt/$B"; git worktree prune; }; }
  git rev-parse -q --verify "refs/heads/$B" >/dev/null && git branch -q -D "$B"
  ! git rev-parse -q --verify "refs/heads/$B" >/dev/null && [ ! -d "$ROOT-wt/$B" ]
}

if git cat-file -e "main:$R" 2>/dev/null; then   # 報告已在 main：只清殘留
  if [ -z "$sha" ] && [ ! -d "$ROOT-wt/$B" ]; then cleanup_remote; echo "BATCH-ABANDON OK $id（報告已存在，沒有本機殘留）"; exit 0; fi
  if [ -n "$sha" ] && ! landed; then   # 未合入的批次：PR 還開著（review 中）就不清，避免 GitHub 上留下本機已無追蹤的 PR
    pc=$(bash "$ROOT/scripts/pr-merge.sh" --status "$B" 2>/dev/null | tail -1)
    case "$pc" in "PR NONE"|"PR MERGED"*) ;;
      *) echo "BATCH-ABANDON FAIL $id 報告已在 main，但 $B 的 PR 狀態為「${pc:-未知}」：review 中或無法確認，不清本機分支（交 triage）"; exit 1 ;; esac
  fi
  cleanup_local || { echo "BATCH-ABANDON FAIL 報告已存在，但無法清除 $B 或 $ROOT-wt/$B"; exit 1; }
  cleanup_remote   # 2026-12-08：全部任務失敗、不開 PR 的批次也推過批次分支跑 CI
  log batch "$B 報告已在 main，清除殘留的本機批次分支／worktree"
  echo "BATCH-ABANDON OK $id（報告已存在，已清除殘留的分支與 worktree）"; exit 0
fi
[ -n "$cleanup" ] && { echo "BATCH-ABANDON SKIP $id 報告不在 main（不是殘留，--cleanup-only 不撤下）"; exit 0; }

landed && { echo "BATCH-ABANDON FAIL $B 已合入 main，不能撤下（只能寫正常的批次報告）"; exit 1; }
pr=""; n=""; REPO=""
if [ -n "$sha" ]; then
  pr=$(pr_pick "$(gh pr list --head "$B" --state all --json number,state,headRefOid,isCrossRepository,author 2>/dev/null || echo '[]')" "$sha")   # 同名分支可能有多個 PR：取有效 PR
  n=$(jq -r '.number // empty' <<<"${pr:-null}")
fi
[ "$(jq -r '.state // ""' <<<"${pr:-null}")" = MERGED ] && { echo "BATCH-ABANDON FAIL PR #$n 已合併，不能撤下"; exit 1; }
f=""; [ -n "$n" ] && { f=$HANDOFF_DIR/PR-$n-review-fail-pm.md; [ -f "$f" ] || f=$HANDOFF_DIR/PR-$n-review.md; }
if [ -z "$reason" ]; then if [ -n "$n" ]; then reason="REVIEW FAIL"; else reason="撤下（未開 PR）"; fi; fi
if [ -n "$n" ] && [ "$(jq -r .state <<<"$pr")" = OPEN ]; then
  gh pr close "$n" --comment "撤下本批次（$reason；$(basename "${f:-—}")）；退回的任務由 swe-N 修正（需求待釐清先由 PM／SA 釐清），其餘下一輪重新送 review。" >/dev/null 2>&1 \
    || { echo "BATCH-ABANDON FAIL 無法關閉 PR #$n（gh pr close 失敗，可重跑）"; exit 1; }
fi
cleanup_remote
tasks=""; [ -n "$sha" ] && tasks=$(batch_tasks "$B")
cleanup_local || { echo "BATCH-ABANDON FAIL 無法清除 $B 或 $ROOT-wt/$B"; exit 1; }
{ echo "# 批次 $id：$reason（${n:+PR #$n，}未合入 main）"; echo
  echo "- 任務：${tasks:-（無）}"; [ -n "$f" ] && echo "- 裁決單：$f"
  echo "- 撤下時間：$(date '+%F %T')"
  echo "- 有 verify-fail 的任務由 swe-N 在原分支修正後重交合併單（需求待釐清先由 PM／SA 釐清）；其餘任務下一輪重新批次。"
  [ -n "$f" ] && [ -f "$f" ] && { echo; echo "## 裁決（Reply 區原文，以 > 引用）"; reply_section "$f" | sed 's/^/> /'; }; } > "$R"
git add -- "$R" && git commit -q -m "BATCH-$id: $reason（${n:+PR #$n，}撤下）" -- "$R" || { echo "BATCH-ABANDON FAIL commit 失敗"; exit 1; }
[ -n "$n" ] && pr_state_cleanup "$n" "$B"
log batch "$B 撤下（$reason${n:+，PR #$n}）"
echo "BATCH-ABANDON OK $id（$reason${n:+，PR #$n}）"
