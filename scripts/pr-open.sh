#!/usr/bin/env bash
# coordinator 的非批次修改（腳本、hooks、CI、流程文件）送 GitHub PR，由 platform 以 pr-land.sh 合併進 main。
#   使用者 2026-12-08：「現在修改應該都是送 PR」「platform 應該是處理 PR merge 到 main」。
# 用法：bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-open.sh pr/<slug> "<標題>" <說明檔>
#   1. 檢查：只給 coordinator（moda／ommd-moda 工作階段拒絕）；分支名 ^pr/[a-z0-9][a-z0-9._-]{0,60}$、本機有此分支且有 main 以外的 commit；
#      標題單行；說明檔以 realpath 解析後須在 /tmp/claude-<uid>/ 或 oh-my-moda-wt/ 底下、≤64KB；標題＋說明先過 gitleaks stdin（沒有 gitleaks → FAIL）。
#   2. 推本機 main（lib-roles.sh push_main：exit 0＝PUSH OK／SKIP 才繼續）→ 路徑以 merge-base origin/main、git diff --no-renames 檢查
#      （分類見 lib-roles.sh pr_path_class：程式碼 → 拒絕；資源類／策略面（pr_policy 路徑型 user-merge 清單，2026-12-12）→ 印 REQUIRES-USER）
#      → 推分支：OMMD_PR_PUSH=1 push-remote.sh --branch pr/<slug> --quiet（gitleaks；遠端不是本機祖先 → 先刪遠端再推，不 force）。
#   3. 沒有 OPEN 的 PR（本 repo、head＝此分支）→ gh pr create --base main --head pr/<slug>；已有 → gh pr edit 更新標題與說明（重推即更新 PR）。
#      說明結尾自動附「🤖 Generated with [Claude Code](https://claude.com/claude-code)」（已有就不重複）。
# 之後：推進器規則 10b-pr 開 review tab 審查；PASS＋auto 由 pr-merge.sh 經 pr-land.sh 合併，敏感路徑等使用者在 GitHub 按 Merge（skill reference/lifecycle.md §3.10；pr-approve.sh 已停用）。
# 最後一行：PR OPEN #<n> <url> <head 40 位> | PR FAIL <原因>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
fail() { echo "PR FAIL $1"; exit 1; }
br=${1:-}; title=${2:-}; bodyf=${3:-}
[ $# -eq 3 ] || fail "用法：pr-open.sh pr/<slug> \"<標題>\" <說明檔>"
is_agent_session && fail "pr-open.sh 只由 coordinator 執行（agent 的程式碼走 swe → 合併單 → platform 批次）"
[[ $br =~ $PR_RE ]] && git check-ref-format "refs/heads/$br" || fail "分支名須為 pr/<slug>（slug：小寫英數開頭，小寫英數 . _ -，最長 61）：${br:-（空）}"
[ -n "${title// }" ] && [[ $title != *$'\n'* ]] && [ "${#title}" -le 200 ] || fail "標題須為非空單行、最長 200 字"
rb=$(realpath -e -- "$bodyf" 2>/dev/null) && [ -f "$rb" ] && [ -r "$rb" ] || fail "讀不到說明檔：${bodyf:-（空）}"
TMPC=/tmp/claude-$(id -u)
case "$rb" in "$TMPC"/*|"$ROOT"-wt/*) ;; *) fail "說明檔須在 $TMPC/ 或 $ROOT-wt/ 底下（實際：$rb）" ;; esac
[ "$(stat -c %s "$rb")" -le 65536 ] || fail "說明檔超過 64KB"
command -v gitleaks >/dev/null || fail "沒有 gitleaks，不送 PR"
{ printf '%s\n' "$title"; cat "$rb"; } | gitleaks stdin --redact --no-banner --exit-code 1 >/dev/null 2>&1 || fail "gitleaks 在標題或說明發現疑似憑證（或 gitleaks 執行失敗），不送 PR"
cd "$ROOT" || exit 1
command -v gh >/dev/null && command -v jq >/dev/null || fail "沒有 gh／jq"
head=$(git rev-parse -q --verify "refs/heads/$br") || fail "沒有本機分支 $br（請在拋棄式 worktree 以 git worktree add -b $br <路徑> main 建立並 commit）"
[ "$(git rev-list --count "main..$head")" -gt 0 ] || fail "$br 沒有 main 以外的 commit"
# 同 pr-merge.sh：先推本機 main，PR 的 diff（以 origin/main 為準）才不含本機未推的交接單等 commit；PUSH SKIP（例：pr-land.sh 同步中）照常繼續
push_main || fail "推本機 main 失敗（$PUSH_LAST）：PR 以 origin/main 為基準，須先推本機 main"
mb=$(git merge-base refs/remotes/origin/main "$head") || fail "$br 與 origin/main 沒有共同祖先（本機沒有 origin/main？）"
cls=$(git diff -z --no-renames --name-only "$mb" "$head" | pr_path_class)   # 以 origin/main 為準（PR 實際的 diff）；--no-renames：改名的舊路徑也檢查
code=$(grep -P '^CODE\t' <<<"$cls" | cut -f2 | head -3 | paste -sd' ')
[ -z "$code" ] || fail "$br 動到程式碼（$code）：程式碼只走 task PR（swe → task_pr.py），不經 pr/ PR"
r=$(OMMD_PR_PUSH=1 bash "$ROOT/scripts/push-remote.sh" --branch "$br" --quiet 2>&1 | tail -1)
[[ $r == "PUSH OK"* ]] || fail "推分支失敗：$r"
body=$(mktemp); trap 'rm -f "$body"' EXIT
cat "$rb" > "$body"
grep -qF 'Generated with [Claude Code](https://claude.com/claude-code)' "$body" || printf '\n\n🤖 Generated with [Claude Code](https://claude.com/claude-code)\n' >> "$body"
l=$(timeout 60 gh pr list --head "$br" --state open --json number,url,baseRefName,isCrossRepository 2>/dev/null) || fail "gh pr list 失敗（gh 未登入？）"
p=$(jq -c '[.[]|select(.isCrossRepository==false)]|sort_by(.number)|.[0] // empty' <<<"$l")
if [ -n "$p" ]; then
  n=$(jq -r .number <<<"$p"); url=$(jq -r .url <<<"$p")
  [ "$(jq -r .baseRefName <<<"$p")" = main ] || fail "既有 PR #$n 的 base 不是 main：請在 GitHub 關閉後重跑"
  o=$(timeout 60 gh pr edit "$n" --title "$title" --body-file "$body" 2>&1) || fail "gh pr edit #$n：$(tail -2 <<<"$o" | tr '\n' ' ' | cut -c1-300)"
  log pr "pr-open $br 更新 PR #$n（head ${head:0:7}）"
else
  o=$(timeout 60 gh pr create --base main --head "$br" --title "$title" --body-file "$body" 2>&1)
  n=$(grep -oP '/pull/\K[0-9]+' <<<"$o" | tail -1); [ -n "$n" ] || fail "gh pr create：$(tail -2 <<<"$o" | tr '\n' ' ' | cut -c1-300)"
  url=$(grep -oP 'https://\S+/pull/[0-9]+' <<<"$o" | tail -1)
  log pr "pr-open $br → PR #$n（head ${head:0:7}）"
fi
u=$(grep -P '^USER\t' <<<"$cls" | cut -f2 | head -5 | paste -sd' ')
[ -n "$u" ] && echo "REQUIRES-USER $u（需使用者核准的路徑，見 scripts/py/pr_policy.py：review PASS 也不自動合併，等使用者在 GitHub 按 Merge）"
echo "下一步：推進器規則 10b-pr 自動開 review tab 審查 PR #$n（pr-approve.sh 已停用；PR 更新後重新審查）"
echo "PR OPEN #$n $url $head"
