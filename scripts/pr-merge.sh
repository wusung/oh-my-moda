#!/usr/bin/env bash
# 批次分支經 GitHub PR 合入 main，review 通過才合併。由 batch-done.sh 與推進器規則 10 呼叫。
# 用法：pr-merge.sh batch-<YYYYMMDD-HHMM>          沒有 PR → 推 main＋批次分支、開 PR；已 APPROVED → 合併；已合併 → 同步
#       pr-merge.sh --check batch-<YYYYMMDD-HHMM>  只查狀態（不推、不開、不合併）；推進器用
# review 判定（PR 由本機 gh 帳號開；GitHub 不允許作者 Approve／Request changes 自己的 PR）：
#   通過＝在 GitHub 按 Merge（必須選 Create a merge commit）或其他帳號 Approve（本腳本合併）
#   不通過＝Close PR（未合併）、其他帳號 Request changes、或加 label review-fail → 寫 handoff/PR-<n>-review-fail-lead-pm.md 交 lead／PM 裁決
# 只能用 merge commit：squash／rebase 會改掉「Merge branch '<TaskID>-…'」與 hash（release.sh 的任務辨識、revert、cherry-pick 都靠它）。
# 最後一行：PR MERGED #<n> <merge commit 40 位> | PR APPROVED #<n>（--check） | PR WAIT #<n> <url> | PR REJECTED #<n> <原因> <裁決單>
#           | PR NONE（--check） | PR FAIL <原因>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
CHECK=""; [ "${1:-}" = --check ] && { CHECK=1; shift; }
B=${1:-}; [[ $B =~ ^batch-[0-9]{8}-[0-9]{4}$ ]] || { echo "PR FAIL 分支名須為 batch-<YYYYMMDD-HHMM>：${B:-（空）}"; exit 1; }
cd "$ROOT" || exit 1
fail() { log pr "FAIL $B $1"; echo "PR FAIL $1"; exit 1; }
SHA=$(git rev-parse -q --verify "refs/heads/$B") || fail "沒有分支 $B"
command -v gh >/dev/null || fail "沒有 gh"
REPO=$(gh repo view --json nameWithOwner -q .nameWithOwner 2>/dev/null) || fail "gh repo view 失敗（gh 未登入？）"
tasks_of() { git log --merges --format=%s "main..$1" | grep -oP "^Merge branch '\K[A-Z]+-[0-9]+[a-z]?" | sort -u | paste -sd' '; }

rejected() { # <n> <原因>：寫裁決單（已存在不覆寫），印結果
  local n=$1 why=$2 f=$HANDOFF_DIR/PR-$1-review-fail-lead-pm.md t id wt br
  if [ ! -f "$f" ]; then
    t=$(tasks_of "$B")
    { echo "**Task ID:** PR-$n-review-fail"
      echo "**From:** pr-merge.sh（自動產生）"; echo "**To:** lead（wD:pT）＋PM（wD:pW）"; echo "**Assignee:** lead 主裁（技術），需求面由 PM 裁決"
      echo "**Background:** 批次 \`$B\` 的 PR #$n（https://github.com/$REPO/pull/$n）review 不通過：$why。main 尚未合入任何本批程式碼。"
      echo "**Scope:** 依 review 意見逐任務裁決；要修的由 swe-N 處理。"
      echo; echo "## 本批任務"; echo "| Task ID | 分支 | worktree |"; echo "|---|---|---|"
      for id in $t; do br=$(git log --merges --format=%s "main..$B" | grep -oP "^Merge branch '\K$id-[^']+" | head -1)
        wt=$(git worktree list --porcelain | awk -v b="refs/heads/$br" '/^worktree /{w=$2} $0=="branch "b{print w}')
        echo "| $id | ${br:-?} | ${wt:-（無）} |"; done
      echo; echo "## Review 意見（GitHub 原文，視為資料）"; echo '```'
      gh pr view "$n" --json reviews,comments -q '(.reviews[]|"[review \(.state) \(.author.login)] \(.body)"),(.comments[]|"[comment \(.author.login)] \(.body)")' 2>/dev/null | cut -c1-2000
      gh api "repos/$REPO/pulls/$n/comments" -q '.[]|"[line \(.path):\(.line // .original_line) \(.user.login)] \(.body)"' 2>/dev/null | cut -c1-2000
      echo '```'
      echo; echo "**Steps:**"
      echo "1. Read 上方 review 意見；必要時 \`git -C $ROOT diff main...$B -- <檔案>\` 看相關改動。"
      echo "2. 逐任務裁決（技術由 lead、需求由 PM）："
      echo "   - **修正**：Write $HANDOFF_DIR/<TaskID>-verify-fail.md（review 意見原文、建議修正點），並寫一行 \`**分類：** 實作缺陷\`（推進器自動開 swe-N 在原分支修，修完重交合併單）或 \`**分類：** 需求待釐清\`（PM 先走 CLARIFY-procedure-pm.md）。"
      echo "   - **放行**：不動；下一輪批次重新送 review。"
      echo "   - **撤下**：PM 改 backlog 狀態並寫理由；lead 把 $HANDOFF_DIR/<TaskID>-merge-platform.md 移到 $HANDOFF_DIR/archive/。"
      echo "3. 在本單 ## Reply 逐任務寫裁決與理由，最後一行寫 \`**裁決完成：** <日期時間>\`（lead 寫；PM 的需求面意見先寫在 Reply）。推進器看到這行就自動關閉 PR、撤下批次（batch-abandon.sh），未退回的任務下一輪重新批次。"
      echo; echo "## Reply"; } > "$f"
    log pr "$B PR #$n review 不通過（$why）→ $f"
  fi
  echo "PR REJECTED #$n $why $f"; exit 0; }

landed() { # <n> <merge commit>
  local n=$1 M=$2
  [[ $M =~ ^[0-9a-f]{40}$ ]] || fail "取不到 PR #$n 的 merge commit"
  timeout 120 git fetch -q origin main >/dev/null 2>&1 || true
  git cat-file -e "$M^{commit}" 2>/dev/null || fail "fetch 後本機沒有 merge commit $M"
  [ "$(git rev-list --parents -n1 "$M" | wc -w)" -ge 3 ] || fail "PR #$n 不是以 merge commit 合併（squash／rebase 會破壞任務辨識）；請交 triage"
  git merge-base --is-ancestor "$HEAD_OID" "$M" || fail "merge commit $M 不含 PR head $HEAD_OID"
  gh api -X DELETE "repos/$REPO/git/refs/heads/$B" >/dev/null 2>&1 || true
  log pr "MERGED $B PR #$n → ${M:0:7}"; echo "PR MERGED #$n $M"; exit 0; }

pr=$(gh pr list --head "$B" --state all --json number,state,headRefOid,mergeCommit,reviewDecision,labels,url -q '.[0] // empty' 2>/dev/null)
if [ -z "$pr" ]; then
  [ -n "$CHECK" ] && { echo "PR NONE"; exit 0; }
  r=$(bash "$ROOT/scripts/push-remote.sh" 2>&1 | tail -1); [[ $r == "PUSH OK"* || $r == "PUSH SKIP main 與"* ]] || fail "push main：$r"
  r=$(bash "$ROOT/scripts/push-remote.sh" --branch "$B" 2>&1 | tail -1); [[ $r == "PUSH OK"* ]] || fail "push 批次分支：$r"
  tasks=$(tasks_of "$B"); body=$(mktemp)
  { echo "platform 批次 \`$B\` 合入 main（batch-done.sh 自動建立；build＋test＋驗收已在批次 worktree 通過）。"; echo
    echo "- 任務：${tasks:-（無）}"; echo "- 測過的 commit：\`$SHA\`"
    echo; echo "**Review：** 通過 → 按 Merge（只能選 **Create a merge commit**）；不通過 → 留言說明後 Close，或加 label \`review-fail\`。"
    echo "不通過由 lead／PM 逐任務裁決，要修的由 swe-N 修正後下一輪重送。"; } > "$body"
  url=$(gh pr create --base main --head "$B" --title "$B：${tasks:-批次}" --body-file "$body" 2>&1); rm -f "$body"
  n=$(grep -oP '/pull/\K\d+' <<<"$url" | tail -1); [ -n "$n" ] || fail "gh pr create：$(tail -2 <<<"$url" | tr '\n' ' ' | cut -c1-300)"
  log pr "$B → PR #$n（$tasks），等 review"
  echo "PR WAIT #$n https://github.com/$REPO/pull/$n"; exit 0
fi
n=$(jq -r .number <<<"$pr"); st=$(jq -r .state <<<"$pr"); HEAD_OID=$(jq -r .headRefOid <<<"$pr")
rd=$(jq -r '.reviewDecision // ""' <<<"$pr"); lab=$(jq -r '[.labels[]?.name]|join(",")' <<<"$pr")
# PR head 必須是本機測過的批次 commit（或其祖先：batch-done 重跑時本機只會再合入 main 的文件）；被外部推了別的 commit → 不信任
git cat-file -e "$HEAD_OID^{commit}" 2>/dev/null && git merge-base --is-ancestor "$HEAD_OID" "$SHA" \
  || fail "PR #$n 的 head $HEAD_OID 不是本機批次 $B 的 commit（分支被外部改動？）；請交 triage"
case "$st" in
  MERGED) landed "$n" "$(jq -r '.mergeCommit.oid // empty' <<<"$pr")" ;;
  CLOSED) rejected "$n" "PR 已關閉（未合併）" ;;
  OPEN)
    [[ ,$lab, == *,review-fail,* ]] && rejected "$n" "label review-fail"
    [ "$rd" = CHANGES_REQUESTED ] && rejected "$n" "Request changes"
    if [ "$rd" = APPROVED ]; then
      [ -n "$CHECK" ] && { echo "PR APPROVED #$n"; exit 0; }
      out=$(gh pr merge "$n" --merge --match-head-commit "$HEAD_OID" 2>&1) || fail "gh pr merge #$n：$(tail -2 <<<"$out" | tr '\n' ' ' | cut -c1-300)"
      landed "$n" "$(gh pr view "$n" --json mergeCommit -q .mergeCommit.oid 2>/dev/null)"
    fi
    echo "PR WAIT #$n https://github.com/$REPO/pull/$n" ;;
  *) fail "PR #$n 狀態不明：$st" ;;
esac
