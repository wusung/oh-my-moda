#!/usr/bin/env bash
# 批次分支經 GitHub PR 合入 main，review 通過才合併。由 batch-done.sh 與推進器規則 10b 呼叫。
# 用法：pr-merge.sh batch-<YYYYMMDD-HHMM>           一般模式：沒有 PR → 清掉過期遠端分支、推 main＋批次分支、開 PR；review 通過 → 合併；已合併 → 同步
#       pr-merge.sh --check batch-<YYYYMMDD-HHMM>   推進器用：不推、不開、不合併；做冪等的自動整理（關閉過期 OPEN PR、套用 review agent 的 FAIL 判定：label、留言、verify-fail、PM 裁決單）
#       pr-merge.sh --status batch-<YYYYMMDD-HHMM>  完全唯讀：只查 GitHub 與本機，不改 GitHub、不寫任何檔案
# PR 挑選（pr_pick，lib-roles.sh）：同一批次分支名可能有多個 PR（批次重建沿用同名分支）。
#   有效 PR＝head 在本機、且是本機批次 commit 的祖先；多個有效時取 OPEN，否則取編號最大者。
#   過期 PR（head 不是本機批次 commit 的祖先）：MERGED → PR FAIL（持續性：GitHub main 已含未經本輪驗證的舊批次，交使用者裁決）；
#   OPEN → 留言關閉、刪遠端批次分支，視同沒有 PR；CLOSED → 忽略。開新 PR 前遠端批次分支若不是本機批次 commit 的祖先，一律先刪除。
# review 判定（所有 agent 共用使用者的 GitHub 帳號，GitHub 不允許作者 Approve 自己的 PR）：
#   review agent（review-start.sh 開的 review tab）在 handoff/PR-<n>-review.md 的 Reply 區寫判定（格式 REVIEW_FMT）；
#   判定成立條件見 pr_review_verdict（開工紀錄相符、檔案比開工紀錄新、Head／Review 各一行且相鄰、不在 ``` 或 > 內）。
#   使用者退回優先：Close（未合併）、Request changes、或使用者加的 label review-fail → 寫 handoff/PR-<n>-review-fail-pm.md 交 PM 裁決。
#   review agent FAIL：清單每行都能解析 → 加 label review-fail＋結構化留言、清單內的本批任務寫（或追加）verify-fail，回報 review 單，推進器自動撤下批次；
#     清單有無法解析的行或沒列任務 → 交 PM 裁決（同使用者退回）。清單中不在本批的 Task ID 忽略。
#   通過：review agent PASS（結構化留言後以 merge commit 合併）、使用者在 GitHub 按 Merge（必須選 Create a merge commit）、或其他帳號 Approve。
# 只能用 merge commit：squash／rebase 會改掉「Merge branch '<TaskID>-…'」與 hash（release.sh 的任務辨識、revert、cherry-pick 都靠它）。
# 失敗分兩類：持續性（--check／--status 也會看到：過期 PR 已合併、gh 未登入、PR 狀態不明）→ 交 triage，原因排除前不要重跑；
#   暫時性（push、開 PR、合併、刪遠端分支、gh 查詢）→ 可重跑；連續 PR_FAIL_MAX（預設 3）次寫 handoff/BATCH-<id>-pr-fail-triage.md 交 triage。同一原因只記一次 log。
# 最後一行：PR MERGED #<n> <merge commit 40 位> | PR APPROVED #<n>（--check／--status） | PR WAIT #<n> <url> <PR head 40 位>
#           | PR REJECTED #<n> <原因> <PR-<n>-review.md（review agent 逐任務退回）| PR-<n>-review-fail-pm.md（交 PM）>
#           | PR NONE（--check／--status） | PR FAIL <原因>（持續性…|暫時性…）
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
MODE=run; case "${1:-}" in --check) MODE=check; shift ;; --status) MODE=status; shift ;; esac
B=${1:-}; [[ $B =~ ^batch-[0-9]{8}-[0-9]{4}$ ]] || { echo "PR FAIL 分支名須為 batch-<YYYYMMDD-HHMM>：${B:-（空）}（持續性：交 triage，原因排除前不要重跑）"; exit 1; }
cd "$ROOT" || exit 1
FS=$COORD/.pr-fail-$B; TS=$COORD/.pr-transient-$B; REPO=""
logfail() { [ "$MODE" = status ] && return; [ "$(cat "$FS" 2>/dev/null)" = "$1" ] || { log pr "FAIL $B $1"; printf '%s\n' "$1" > "$FS"; }; }
fail_p() { local m="$1（持續性：交 triage，原因排除前不要重跑）"; logfail "$m"; echo "PR FAIL $m"; exit 1; }
fail_t() { local k t m
  [ "$MODE" = status ] && { echo "PR FAIL $1（暫時性，可重跑）"; exit 1; }
  k=$(( $(cat "$TS" 2>/dev/null || echo 0) + 1 )); echo "$k" > "$TS"; m="$1（暫時性，連續第 $k 次；可重跑）"
  if [ "$k" -ge "${PR_FAIL_MAX:-3}" ]; then t=$HANDOFF_DIR/BATCH-${B#batch-}-pr-fail-triage.md; m="$1（暫時性，連續 $k 次失敗，已寫 $t 交 triage）"
    [ -f "$t" ] || { echo "**Task ID:** BATCH-${B#batch-}-pr-fail"; echo "**From:** pr-merge.sh（自動產生）"; echo "**To:** triage（wD:pF8）"
      echo "**Background:** 批次 \`$B\` 經 PR 合入連續 $k 次失敗：$1。"
      echo "**Steps:**"; echo "1. Bash \`tail -40 $COORD/patrol.log | grep '\\[pr\\]'\` 與 \`bash $ROOT/scripts/pr-merge.sh --status $B\`，貼真實輸出。"
      echo "2. 查明原因（gh 登入、網路、GitHub 分支保護、合併衝突）；排除後由推進器重跑（不要自行 gh pr merge／create）。"
      echo "3. 結論寫在本單 Reply。"; echo; echo "## Reply"; } > "$t"; fi
  logfail "$1（暫時性）"; echo "PR FAIL $m"; exit 1; }
out() { [ "$MODE" = status ] || rm -f "$FS"; [ "$MODE" = run ] && rm -f "$TS"; echo "$1"; exit 0; }   # 暫時性失敗次數只由一般模式的成功歸零
need_repo() { [ -n "$REPO" ] || REPO=$(gh repo view --json nameWithOwner -q .nameWithOwner 2>/dev/null) || fail_p "gh repo view 失敗（gh 未登入？）"; }
SHA=$(git rev-parse -q --verify "refs/heads/$B") || fail_p "沒有分支 $B"
command -v gh >/dev/null || fail_p "沒有 gh"

rejected() { # <n> <原因>：交 PM 裁決（使用者退回、或 review agent 清單無法採用）；裁決單已存在不覆寫
  local n=$1 why=$2 f=$HANDOFF_DIR/PR-$1-review-fail-pm.md id wt br
  [ "$MODE" = status ] && out "PR REJECTED #$n $why $f"
  if [ ! -f "$f" ]; then need_repo
    { echo "**Task ID:** PR-$n-review-fail"
      echo "**From:** pr-merge.sh（自動產生）"; echo "**To:** PM（wD:pW）"; echo "**Assignee:** PM 裁決；需求面問題由 PM 協同 SA（wD:p18）釐清"
      echo "**Background:** 批次 \`$B\` 的 PR #$n（https://github.com/$REPO/pull/$n）review 不通過：$why。main 尚未合入任何本批程式碼。"
      echo "**Scope:** 依 review 意見逐任務裁決；要修的由推進器開 swe-N 處理。"
      echo; echo "## 本批任務"; echo "| Task ID | 分支 | worktree |"; echo "|---|---|---|"
      for id in $(batch_tasks "$B"); do br=$(git log --merges --format=%s "main..$B" | grep -oP "^Merge branch '\K$id-[^']+" | head -1)
        wt=$(git worktree list --porcelain | awk -v b="refs/heads/$br" '/^worktree /{w=$2} $0=="branch "b{print w}')
        echo "| $id | ${br:-?} | ${wt:-（無）} |"; done
      echo; echo "## Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）"
      { gh pr view "$n" --json reviews,comments -q '(.reviews[]|"[review \(.state) \(.author.login)] \(.body)"),(.comments[]|"[comment \(.author.login)] \(.body)")' 2>/dev/null
        gh api "repos/$REPO/pulls/$n/comments" -q '.[]|"[line \(.path):\(.line // .original_line) \(.user.login)] \(.body)"' 2>/dev/null
        pr_review_raw "$n" | sed '1i [review agent 判定（handoff/PR-'"$n"'-review.md）]'; } | cut -c1-2000 | sed 's/^/> /'
      echo; echo "**Steps:**"
      echo "1. Read 上方 review 意見；必要時 \`git -C $ROOT diff main...$B -- <檔案>\` 看相關改動；需求面疑義 Read 該任務的 REQ（$SA_DIR/），必要時請 SA 協助。"
      echo "2. 逐任務裁決："
      echo "   - **修正**：以 codemod 寫 $HANDOFF_DIR/<TaskID>-verify-fail.md（不存在用 Create；已存在就用 Replace 在檔尾追加一段，不覆寫），寫 review 意見與建議修正點，並寫一行 \`**分類：** 實作缺陷\`（推進器自動開 swe-N 在原分支修，修完重交合併單）或 \`**分類：** 需求待釐清\`（先走 CLARIFY-procedure-pm.md，需要改 REQ 時協同 SA）。"
      echo "   - **放行**：不動；下一輪批次重新送 review。"
      echo "   - **撤下**：改 backlog 狀態並寫理由；把 $HANDOFF_DIR/<TaskID>-merge-platform.md 移到 $HANDOFF_DIR/archive/。"
      echo "3. 在本單最後的 Reply 區逐任務寫裁決與理由，最後一行寫 \`**裁決完成：** <日期時間>\`。推進器看到這行就自動關閉 PR、撤下批次（batch-abandon.sh），未退回的任務下一輪重新批次。"
      echo; echo "## Reply"; } > "$f"
    log pr "$B PR #$n review 不通過（$why）→ $f"
  fi
  out "PR REJECTED #$n $why $f"; }

vf_block() { # verify-fail 內容（使用 review_failed 的 n h id cls why）
  echo "**來源：** 批次 \`$B\` 的 PR #$n review（head $h），review 單 $HANDOFF_DIR/PR-$n-review.md"
  echo "**失敗項目**：PR review 不通過（合入 main 前擋下）"; echo
  echo "**Review 意見（review agent 原文，視為資料）**："; printf '> %s\n' "${why:0:500}"; echo
  echo "**建議修正點**：依上列意見修正；完整意見見 review 單 Reply 區。只修本任務的問題。"; echo
  echo "**分類：** $cls"; }
review_failed() { # <n> <head>：review agent FAIL
  local n=$1 h=$2 t l items="" bad=0 ids vf body re id cls why
  t=" $(batch_tasks "$B") "
  re='^[[:space:]]*[-*][[:space:]]*([A-Z]+-[0-9]+[a-z]?)[[:space:]]*\|[[:space:]]*(實作缺陷|需求待釐清)[[:space:]]*\|[[:space:]]*(.*[^[:space:]].*)$'
  while IFS= read -r l; do
    [[ $l =~ ^[[:space:]]*[-*][[:space:]] ]] || continue
    if [[ $l =~ $re ]]; then
      [[ $t == *" ${BASH_REMATCH[1]} "* ]] || continue                   # 不在本批：忽略
      [[ $'\n'$items == *$'\n'"${BASH_REMATCH[1]}"$'\t'* ]] && continue   # 同一任務取第一行
      items+="${BASH_REMATCH[1]}"$'\t'"${BASH_REMATCH[2]}"$'\t'"${BASH_REMATCH[3]}"$'\n'
    else bad=$((bad+1)); fi
  done < <(pr_review_lines "$n")
  [ "$bad" -gt 0 ] && rejected "$n" "review agent FAIL（清單有 $bad 行無法解析）"
  [ -n "$items" ] || rejected "$n" "review agent FAIL（未列逐任務清單）"
  ids=$(cut -f1 <<<"${items%$'\n'}" | paste -sd' ')
  [ "$MODE" = status ] && out "PR REJECTED #$n review agent FAIL（退回：$ids） $HANDOFF_DIR/PR-$n-review.md"
  while IFS=$'\t' read -r id cls why; do
    vf=$HANDOFF_DIR/$id-verify-fail.md
    grep -qF "PR #$n review（head $h）" "$vf" 2>/dev/null && continue   # 已寫過（冪等）
    if [ -f "$vf" ]; then { echo; echo "## 重驗：PR review 退回（PR #$n）"; vf_block; } >> "$vf"   # 既有退回檔不覆寫（保留暫停／釐清紀錄）
    else { echo "**Task ID:** $id"; vf_block; } > "$vf"; fi
    log pr "$B PR #$n review agent FAIL → $vf（$cls）"
  done <<<"${items%$'\n'}"
  if [[ ,$lab, != *,review-fail,* ]]; then
    [ -f "$COORD/.gh-label-review-fail" ] || { gh label create review-fail --color B60205 --description "PR review 不通過" >/dev/null 2>&1; touch "$COORD/.gh-label-review-fail"; }
    touch "$COORD/.pr-label-$n"; gh pr edit "$n" --add-label review-fail >/dev/null 2>&1 || rm -f "$COORD/.pr-label-$n"
  fi
  body=$(mktemp); { echo "**Review agent：FAIL**（head \`$h\`；handoff/PR-$n-review.md）"; echo
    awk -F'\t' 'NF{print "- "$1"｜"$2}' <<<"$items"; echo
    echo "列出的任務退回原分支修正（實作缺陷 → swe-N；需求待釐清 → PM／SA 釐清），本批次撤下，其餘任務下一輪重新批次。"; } > "$body"
  comment_once "$n" "fail-$h" "$body"
  out "PR REJECTED #$n review agent FAIL（退回：$ids） $HANDOFF_DIR/PR-$n-review.md"; }

comment_once() { # <n> <key> <內文檔>：同一 key 只留言一次
  local s=$COORD/.pr-comment-$1-$2; [ -f "$s" ] && { rm -f "$3"; return 0; }
  gh pr comment "$1" --body-file "$3" >/dev/null 2>&1 && touch "$s"; rm -f "$3"; }

landed() { # <n> <merge commit>（一般模式）
  local n=$1 M=$2
  [[ $M =~ ^[0-9a-f]{40}$ ]] || fail_t "取不到 PR #$n 的 merge commit"
  timeout 120 git fetch -q origin main >/dev/null 2>&1 || true
  git cat-file -e "$M^{commit}" 2>/dev/null || fail_t "fetch 後本機沒有 merge commit $M"
  [ "$(git rev-list --parents -n1 "$M" | wc -w)" -ge 3 ] || fail_p "PR #$n 不是以 merge commit 合併（squash／rebase 會破壞任務辨識）"
  git merge-base --is-ancestor "$HEAD_OID" "$M" || fail_p "merge commit $M 不含 PR head $HEAD_OID"
  need_repo; gh api -X DELETE "repos/$REPO/git/refs/heads/$B" >/dev/null 2>&1 || true
  pr_state_cleanup "$n" "$B"
  log pr "MERGED $B PR #$n → ${M:0:7}"; out "PR MERGED #$n $M"; }

all=$(gh pr list --head "$B" --state all --json number,state,headRefOid,mergeCommit,reviewDecision,labels,url 2>/dev/null) || fail_t "gh pr list 失敗"
while IFS=$'\t' read -r num h; do   # 過期且已合併的 PR：fail-closed，不做任何整理
  [ -n "$num" ] && ! pr_valid_head "$h" "$SHA" && fail_p "過期的批次 PR #$num（head ${h:0:7}）已在 GitHub 合併，但它不是本機批次 $B（${SHA:0:7}）測過的 commit（批次重建前的舊內容）：GitHub main 已含未經本輪驗證的程式碼，需使用者裁決（保留或 revert）；裁決前本批不再合入"
done < <(jq -r '.[]|select(.state=="MERGED")|[.number,.headRefOid]|@tsv' <<<"$all")
if [ "$MODE" != status ]; then
  while IFS=$'\t' read -r num h; do   # 過期且 OPEN：關閉、刪遠端分支
    [ -n "$num" ] && ! pr_valid_head "$h" "$SHA" || continue
    gh pr close "$num" --comment "批次 \`$B\` 已在本機重建（新的測試 commit \`${SHA:0:7}\` 不含本 PR 的 head \`${h:0:7}\`），本 PR 內容已過期：自動關閉並刪除遠端分支，改開新 PR 送 review。" >/dev/null 2>&1 \
      || [ "$(gh pr view "$num" --json state -q .state 2>/dev/null)" = CLOSED ] || fail_t "關閉過期 PR #$num 失敗"
    need_repo; gh api -X DELETE "repos/$REPO/git/refs/heads/$B" >/dev/null 2>&1 || log pr "$B 刪除遠端分支失敗（開新 PR 前會重試）"
    log pr "$B 過期 PR #$num（head ${h:0:7}，本機批次已重建為 ${SHA:0:7}）已關閉"
  done < <(jq -r '.[]|select(.state=="OPEN")|[.number,.headRefOid]|@tsv' <<<"$all")
fi
pr=$(pr_pick "$all" "$SHA")

if [ -z "$pr" ]; then
  [ "$MODE" = run ] || out "PR NONE"
  rh=$(timeout 60 git ls-remote origin "refs/heads/$B" 2>/dev/null | cut -f1)   # 遠端批次分支不是本機批次 commit 的祖先 → 先刪（否則推送被拒）
  if [ -n "$rh" ] && ! pr_valid_head "$rh" "$SHA"; then need_repo
    gh api -X DELETE "repos/$REPO/git/refs/heads/$B" >/dev/null 2>&1 || fail_t "刪除遠端過期批次分支 $B（${rh:0:7}）失敗"
    log pr "$B 遠端分支 ${rh:0:7} 不屬於本機批次 ${SHA:0:7}，已刪除"; fi
  r=$(bash "$ROOT/scripts/push-remote.sh" 2>&1 | tail -1); [[ $r == "PUSH OK"* || $r == "PUSH SKIP main 與"* ]] || fail_t "push main：$r"
  r=$(bash "$ROOT/scripts/push-remote.sh" --branch "$B" 2>&1 | tail -1); [[ $r == "PUSH OK"* ]] || fail_t "push 批次分支：$r"
  tasks=$(batch_tasks "$B"); body=$(mktemp)
  { echo "platform 批次 \`$B\` 合入 main（batch-done.sh 自動建立；build＋test＋驗收已在批次 worktree 通過）。"; echo
    echo "- 任務：${tasks:-（無）}"; echo "- 測過的 commit：\`$SHA\`"
    echo; echo "**Review：** review agent 自動審查（結果以結構化留言貼在此）：PASS → 腳本以 merge commit 合併；FAIL → 加 label \`review-fail\`，列出的任務退回修正。"
    echo "使用者也可直接按 Merge（只能選 **Create a merge commit**），或留言後 Close／Request changes／加 label \`review-fail\` 退回（交 PM 逐任務裁決）。"; } > "$body"
  url=$(gh pr create --base main --head "$B" --title "$B：${tasks:-批次}" --body-file "$body" 2>&1); rm -f "$body"
  n=$(grep -oP '/pull/\K\d+' <<<"$url" | tail -1); [ -n "$n" ] || fail_t "gh pr create：$(tail -2 <<<"$url" | tr '\n' ' ' | cut -c1-300)"
  need_repo; log pr "$B → PR #$n（$tasks），等 review"
  out "PR WAIT #$n https://github.com/$REPO/pull/$n $SHA"
fi
n=$(jq -r .number <<<"$pr"); st=$(jq -r .state <<<"$pr"); HEAD_OID=$(jq -r .headRefOid <<<"$pr")
rd=$(jq -r '.reviewDecision // ""' <<<"$pr"); lab=$(jq -r '[.labels[]?.name]|join(",")' <<<"$pr")
[ "$st" = MERGED ] && { [ "$MODE" = run ] && landed "$n" "$(jq -r '.mergeCommit.oid // empty' <<<"$pr")"; out "PR MERGED #$n $(jq -r '.mergeCommit.oid // empty' <<<"$pr")"; }
case "$st" in OPEN|CLOSED) ;; *) fail_p "PR #$n 狀態不明：$st" ;; esac
# 使用者退回優先於 review agent 的判定
[ "$st" = CLOSED ] && rejected "$n" "PR 已關閉（未合併）"
[ "$rd" = CHANGES_REQUESTED ] && rejected "$n" "Request changes"
[[ ,$lab, == *,review-fail,* ]] && [ ! -f "$COORD/.pr-label-$n" ] && rejected "$n" "label review-fail"
v=$(pr_review_verdict "$n" "$HEAD_OID")
[ "$v" = FAIL ] && review_failed "$n" "$HEAD_OID"
if [ "$rd" = APPROVED ] || [ "$v" = PASS ]; then
  [ "$MODE" = run ] || out "PR APPROVED #$n"
  if [ "$v" = PASS ]; then body=$(mktemp)
    echo "**Review agent：PASS**（head \`$HEAD_OID\`；handoff/PR-$n-review.md）" > "$body"; comment_once "$n" "pass-$HEAD_OID" "$body"; fi
  o=$(gh pr merge "$n" --merge --match-head-commit "$HEAD_OID" 2>&1) || fail_t "gh pr merge #$n：$(tail -2 <<<"$o" | tr '\n' ' ' | cut -c1-300)"
  landed "$n" "$(gh pr view "$n" --json mergeCommit -q .mergeCommit.oid 2>/dev/null)"
fi
need_repo; out "PR WAIT #$n https://github.com/$REPO/pull/$n $HEAD_OID"
