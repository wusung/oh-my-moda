#!/usr/bin/env bash
# 部署 PASS 後把 main 與 v* tag 推上 GitHub（使用者 2026-12-06：「現在 push remote 的時間點」→ 同意「部署 PASS 後由腳本 push」）。
# 由 release.sh（出版 PASS）與 regress-acceptance.sh（打正式版 tag）呼叫；也可手動補推：bash /home/ubuntu/Workspace/oh-my-moda/scripts/push-remote.sh
# 規則：
#   - --branch batch-<id> [--quiet]：批次分支（開 PR 用，pr-merge.sh 呼叫，2026-12-07；platform 批次第一次合併後以 --quiet 推一次跑 CI，skill reference/lifecycle.md §3.4，2026-12-08）。
#     遠端批次分支不是本機分支的祖先（批次重建後）→ 先以 gh api DELETE 刪遠端 refs/heads/batch-<id> 再一般推送（不 force；2026-12-08 使用者裁決）。
#     --quiet 失敗只回報不 prompt triage（gitleaks 發現仍通知）。
#   - --branch pr/<slug> [--quiet]：非批次 PR 分支（使用者 2026-12-08：「現在修改應該都是送 PR」；只由 pr-open.sh 推，OMMD_PR_PUSH=1）。
#   - --branch <TaskID>-…｜出版線修正分支 [--quiet]：task／fix PR 的分支（PR-PER-TASK 2026-12-09；判定 scripts/py/pr_lib.py push-kind＝is_change_branch，
#     *-swe-ommd、*-backport-v… 除外）。規則同 pr/<slug>：
#     只由 scripts/py/task_pr.py 推（OMMD_PR_PUSH=1，git-guard 擋 agent 自設）、check-ref-format、gitleaks、遠端非祖先先刪再推（不 force）。
#     slug 白名單 ^pr/[a-z0-9][a-z0-9._-]{0,60}$＋git check-ref-format；gitleaks、遠端非祖先先刪再推（不 force）同 batch-*。
#   - --branch release/v<X.Y.Z>｜hotfix/v<X.Y.Z> [--quiet]：出版分支（release.sh 出 rc 時推上 GitHub 跑 CI，使用者 2026-12-08：「出版 rc 的 build/test（release.sh） 改到 runner 跑」）。
#     規則同 batch-*：出版失敗重設分支（或 hotfix 每個 rc 重建）後遠端不是本機祖先 → 先刪遠端再一般推送，不 force。
#   - 一般模式只推 main 與 v*（候選版 vX.Y.Z-rc.N 與 qa 通過的正式版 vX.Y.Z，2026-12-07）tag；batch／pr／release／hotfix 分支只經 --branch 推；任務分支留在本機（tag 會帶上 release commit）。不 --force；被拒（remote 有本機沒有的 commit）就停手通知 lead，不 fetch／不 rebase。
#     與 pr-land.sh 的互動（2026-12-09 審查 C7）：.pr-land.lock 被其他程序持有（pr-land.sh 合併／同步中），或 origin/main 不是本機 main 的祖先
#     （GitHub 上已合併 PR、本機尚未同步）→ PUSH SKIP …（等 pr-land 同步）exit 0，不通知 triage；pr-land.sh 本身呼叫時（繼承持鎖的 fd 9）不受鎖限制。
#     推送當下才撞到 PR 合併（main 被拒且原因只有 fetch first／non-fast-forward／cannot lock ref，判定見 scripts/py/push_race.py；PUSH-RACE-quiet 2026-12-23）
#     → PUSH SKIP exit 0、不通知、不重推不 force；同類失敗持續 > 10 分鐘沒有 PUSH OK 才照常 fail() 通知 triage 一次。狀態檔 $COORD/.push-race.json（PUSH OK／main 已相同時刪除）。
#   - 推 main 前以 scripts/py/push_policy.py 檢查 origin/main..main 的淨改動：命中 pr_policy push 類別清單（user-merge 清單＋流程腳本／skill；2026-12-12）→ PUSH FAIL「敏感路徑須走 PR，由使用者合併」＋檔案（使用者 2026-12-09）；
#     已在 origin 上的 commit 不在範圍內（使用者在 GitHub 合併後本機同步再推不受影響）；--branch 模式不檢查（PR 分支本來就走 PR）。
#   - push 前以 gitleaks 掃 origin/main..main 的新 commit；有疑似憑證就不推，log 並請 lead 以【上報使用者】轉 coordinator（不改寫歷史）；gitleaks 執行錯誤也不推，但回報為工具錯誤（2026-12-20）。
#   - agent 仍不得 push（git-guard）；只有本腳本會 push。
# 最後一行：PUSH OK <範圍> | PUSH SKIP <原因> | PUSH FAIL <原因>；exit 0（OK／SKIP）、1（FAIL，含 gitleaks 執行錯誤）、4（gitleaks 發現疑似憑證：release.sh 據此走 fail()，不退回本機）
set -uo pipefail
export OMMD_PUSH_OK=1   # .git/hooks/pre-push 只放行本腳本（2026-12-07 安全審查）
. "$(dirname "$0")/lib-roles.sh"
# pr-land.sh 持有 .pr-land.lock：pr-land 自己呼叫時 fd 9 就是那把鎖（繼承），其他呼叫端看到鎖被持有 → 一般模式 SKIP（須在下面 exec 9> 之前判斷）
PRLAND_LOCK=$COORD/.pr-land.lock
prland_busy() { [ -e "$PRLAND_LOCK" ] || return 1
  [ "$(readlink -f /proc/$$/fd/9 2>/dev/null)" = "$(readlink -f "$PRLAND_LOCK")" ] && return 1
  ! flock -n "$PRLAND_LOCK" true 2>/dev/null; }
PRLAND_BUSY=0; [ "${1:-}" != --branch ] && prland_busy && PRLAND_BUSY=1
exec 9>"$COORD/.push-remote.lock"; flock -w 300 9 || { echo "PUSH SKIP 另一個 push 進行中"; exit 0; }
cd "$ROOT" || exit 1
LEAD=${RESIDENT[triage]}   # push 失敗屬營運異常，交 triage（使用者 2026-12-06）
WHAT="push main 到 GitHub"; QUIET=""   # --branch 模式改為批次分支的文字；--quiet：失敗只 log＋回報，不 prompt triage（gitleaks 發現除外）
fail() { log push "FAIL $1"
  [ -n "$QUIET" ] && [ "${2:-}" != alert ] || command herdr agent prompt "$LEAD" "推進器（事實核對）：$WHAT 失敗：$1。不要 fetch／pull／force，請查明後回報；涉及憑證或改寫歷史請以【上報使用者】送 coordinator。$NS" >/dev/null 2>&1
  echo "PUSH FAIL $1"; [ "${2:-}" = alert ] && exit 4; exit 1; }
# leaks <git log 範圍…> <說明>：gitleaks 掃範圍內的 commit（判定見 scripts/py/gitleaks_scan.py）；沒有 gitleaks → FAIL；發現疑似憑證（報告非空）→ FAIL alert（exit 4）；
#   gitleaks 執行錯誤（exit 非 0 但報告空／非 JSON，例：磁碟滿 2026-12-20）→ 仍拒推、exit 1，訊息不稱憑證；stderr 存 $COORD/.push-gitleaks.err
leaks() { local what=${*: -1} rep=$COORD/.push-gitleaks.json hits
  local rc   # 函式定義行不變（bash_lint 視改動的定義行為新函式）
  command -v gitleaks >/dev/null || fail "沒有安裝 gitleaks（~/.local/bin/gitleaks），不推"
  hits=$(python3 -I "$ROOT/scripts/py/gitleaks_scan.py" --report "$rep" --stderr "$COORD/.push-gitleaks.err" --log-opts "${*:1:$#-1}" 2>&1 | tail -1); rc=$?   # pipefail：python 的 exit
  [ "$rc" = 0 ] && return 0; [ "$rc" = 4 ] && fail "gitleaks 在 $what 發現疑似憑證：${hits#LEAKS FOUND }" alert
  fail "gitleaks 執行錯誤（非憑證）：${hits#LEAKS ERROR }"; }
# --branch batch-<id>：批次分支推上 GitHub 開 PR（使用者 2026-12-07：「這一段進 main 改用發 gh PR 送 merge」；pr-merge.sh 呼叫）或跑 CI（platform 批次步驟 3，2026-12-08）
if [ "${1:-}" = --branch ]; then
  # PR_RE（非批次 PR 分支）、REL_RE（出版分支）：lib-batch.sh
  br=${2:-}; BK=$(python3 -I "$(dirname "$0")/py/pr_lib.py" push-kind "$br")   # 批次｜PR（pr/*、task、fix）｜出版（只由 release.sh 出 rc 時推，OMMD_RELEASE_PUSH=1）
  WHAT="push ${BK}分支 ${br:-?} 到 GitHub"; [ "${3:-}" = --quiet ] && QUIET=1
  [[ $br =~ ^batch-[0-9]{8}-[0-9]{4}$ || $BK == PR || $br =~ $REL_RE ]] \
    || fail "--branch 只接受 batch-<YYYYMMDD-HHMM>、pr/<slug>、<TaskID>-…、出版線修正分支、release/v<X.Y.Z>、hotfix/v<X.Y.Z>：${br:-（空）}"
  [ "$BK" != PR ] || { git check-ref-format "refs/heads/$br" && [ "${OMMD_PR_PUSH:-}" = 1 ]; } \
    || fail "PR 分支 $br 只能由 pr-open.sh／task_pr.py 推（OMMD_PR_PUSH=1），且須為合法分支名"
  [ "$BK" != 出版 ] || [ "${OMMD_RELEASE_PUSH:-}" = 1 ] || fail "出版分支 $br 只能由 release.sh 推（OMMD_RELEASE_PUSH=1；agent 不得推）"
  git rev-parse -q --verify "refs/heads/$br" >/dev/null || fail "沒有分支 $br"
  leaks "$br --not --remotes=origin" "$br"
  # 遠端分支存在且不是本機分支的祖先（批次重建、出版失敗重設或 hotfix 重建後）→ 先刪遠端再一般推送；仍不 force（使用者 2026-12-08 裁決 P2 方案 b）。
  #   只刪 refs/heads/<上面已驗格式的分支名>；刪除沿用 pr-merge.sh／batch-abandon.sh 的 gh api DELETE 寫法
  rh=$(timeout 60 git ls-remote origin "refs/heads/$br" 2>/dev/null | cut -f1)
  if [ -n "$rh" ] && ! git merge-base --is-ancestor "$rh" "refs/heads/$br" 2>/dev/null; then
    repo=$(gh repo view --json nameWithOwner -q .nameWithOwner 2>/dev/null) && [[ $repo =~ ^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$ ]] \
      || fail "遠端 $br（${rh:0:7}）不是本機分支的祖先，需先刪除，但取不到 repo 名稱（gh 未登入？）"
    gh api -X DELETE "repos/$repo/git/refs/heads/$br" >/dev/null 2>&1 || fail "刪除遠端舊${BK}分支 $br（${rh:0:7}）失敗"
    log push "分支 $br 遠端 ${rh:0:7} 不是本機 $(git rev-parse --short "$br") 的祖先（${BK}分支重建／重設），已刪除遠端後重推"
  fi
  out=$(timeout 180 git push origin "refs/heads/$br:refs/heads/$br" 2>&1) || fail "git push $br：$(tail -3 <<<"$out" | tr '\n' ' ' | cut -c1-300)"
  log push "OK 分支 $br $(git rev-parse --short "$br")"; echo "PUSH OK 分支 $br"; exit 0
fi
[ "$PRLAND_BUSY" = 1 ] && { log push "SKIP pr-land.sh 執行中"; echo "PUSH SKIP pr-land.sh 執行中（.pr-land.lock 被持有；等 pr-land 同步）"; exit 0; }
remote=$(git rev-parse -q --verify refs/remotes/origin/main) || fail "本機沒有 origin/main 參照"
local_main=$(git rev-parse main)
if [ "$remote" = "$local_main" ]; then   # main 沒變：只補推 tag（如 SEMVER 基準 v0.1.0）；tag 指向但遠端分支沒有的 commit 一樣先 gitleaks
  leaks "--tags --not --remotes=origin" "tag 指向、遠端分支沒有的 commit"
  out=$(timeout 120 git push origin 'refs/tags/v*:refs/tags/v*' 2>&1) || fail "git push tag：$(python3 -I "$ROOT/scripts/py/push_race.py" summary <<<"$out")"
  rm -f "$COORD/.push-race.json"   # main 已與 GitHub 相同：撞 PR 合併的狀態已解除
  echo "PUSH SKIP main 與 origin/main 相同（${local_main:0:7}），已補推 tag"; exit 0
fi
# origin/main 不是本機 main 的祖先：GitHub 上已合併 PR、本機尚未同步（pr-land.sh 負責同步）→ SKIP，不通知 triage（2026-12-09 審查 C7）
git merge-base --is-ancestor "$remote" "$local_main" || { log push "SKIP origin/main ${remote:0:7} 不是本機 main ${local_main:0:7} 的祖先"
  echo "PUSH SKIP origin/main ${remote:0:7} 不是本機 main 的祖先（GitHub 有本機沒有的 commit；等 pr-land 同步）"; exit 0; }
pp=$(python3 -I "$ROOT/scripts/py/push_policy.py" --repo "$ROOT" "$remote" "$local_main" 2>&1) || fail "$(tail -1 <<<"$pp")"   # 敏感路徑須走 PR（使用者 2026-12-09；規格見 push_policy.py）
n=$(git rev-list --count "$remote..$local_main")
leaks "$local_main --tags --not $remote --remotes=origin" "${remote:0:7}..${local_main:0:7}（$n 個 commit）"
out=$(timeout 180 git push origin "$local_main:refs/heads/main" 'refs/tags/v*:refs/tags/v*' 2>&1) || {   # 失敗紀錄保留 `! [rejected]` 行
  why=$(python3 -I "$ROOT/scripts/py/push_race.py" summary <<<"$out"); race=$(python3 -I "$ROOT/scripts/py/push_race.py" check --state "$COORD/.push-race.json" <<<"$out")
  [[ $race == SKIP* ]] && { log push "SKIP 與 PR 合併撞時間（${race#SKIP }）：$why"
    echo "PUSH SKIP 推 main 與 PR 合併撞時間（${race#SKIP }；GitHub main 剛更新，等同步後下一輪推送）"; exit 0; }
  [[ $race == NOTIFY* ]] && why="${race#NOTIFY }：$why"; fail "git push：$why"; }
rm -f "$COORD/.push-race.json"
log push "OK ${remote:0:7}..${local_main:0:7}（$n 個 commit）＋v* tag"
echo "PUSH OK ${remote:0:7}..${local_main:0:7}（$n 個 commit）"
