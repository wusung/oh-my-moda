#!/usr/bin/env bash
# coordinator 審查 pr/<slug> PR 後登記核准；pr-land.sh 只合併登記過、head 相符的 PR（2026-12-08 安全審查：信任模型）。
# 用法：bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-approve.sh <PR 編號> "<審查摘要（單行）>" [--user-approved]
#   讀 GitHub 上 PR 目前的 head（OPEN、head 分支 pr/<slug>、base main、非 fork），寫 PR_APPROVED_DIR/<n>（lib-roles.sh，寫死 /home/ubuntu/.local/state/oh-my-moda/pr-approved）：
#     第一行 head 40 位；第二行 [user-approved ]<審查摘要>。PR 之後再被推新 commit → 登記失效（pr-land.sh 回 PR WAIT #n 未核准），須重新核准。
#   --user-approved：PR 動到需使用者核准的路徑（REQUIRES-USER；分類見 lib-roles.sh pr_path_class）時，使用者已明確核准才加。
#     沒加時本腳本照登記，但印 REQUIRES-USER 提示，pr-land.sh 不合併。
#   只給 coordinator，三道：moda／ommd-moda 工作階段拒絕（is_agent_session）；在 herdr pane 內執行且 pane 不是 coordinator（$HERDR_PANE_ID ≠ COORD_PANE）拒絕；
#     hooks 另擋 moda agent 執行本腳本與 pr-open.sh（git-guard）、寫登記目錄（git-guard／edit-guard）。
# 最後一行：PR APPROVED #<n> <head 40 位>[ user-approved] | PR FAIL <原因>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
fail() { echo "PR FAIL $1"; exit 1; }
n=${1:-}; sum=${2:-}; ua=""
[ $# -eq 2 ] || { [ $# -eq 3 ] && [ "$3" = --user-approved ] && ua=1; } || fail "用法：pr-approve.sh <PR 編號> \"<審查摘要>\" [--user-approved]"
is_agent_session && fail "pr-approve.sh 只由 coordinator 執行"
[ -z "${HERDR_PANE_ID:-}" ] || [ "$HERDR_PANE_ID" = "$COORD_PANE" ] || fail "pr-approve.sh 只由 coordinator 執行（herdr pane $(safe_text "$HERDR_PANE_ID" 40) 不是 coordinator $COORD_PANE）"
[[ $n =~ ^[0-9]+$ ]] || fail "PR 編號須為數字：${n:-（空）}"
[ -n "${sum// }" ] && [[ $sum != *$'\n'* ]] && [ "${#sum}" -le 300 ] || fail "審查摘要須為非空單行、最長 300 字"
cd "$ROOT" || exit 1
command -v gh >/dev/null && command -v jq >/dev/null || fail "沒有 gh／jq"
v=$(timeout 60 gh pr view "$n" --json state,baseRefName,headRefName,headRefOid,isCrossRepository 2>/dev/null) || fail "gh pr view $n 失敗"
# 一次解析（\x1f 分隔：tab 是 IFS 空白，空欄位會被合併而錯位）
IFS=$'\x1f' read -r st base br h xr < <(jq -r '[.state, .baseRefName, .headRefName, .headRefOid, .isCrossRepository]|map(if . == null then "" else tostring end | gsub("[\u0000-\u001f]"; ""))|join("\u001f")' <<<"$v") || fail "解析 gh pr view $n 失敗"
[ "$st" = OPEN ] || fail "PR #$n 不是 OPEN"
[[ $br =~ $PR_RE ]] || fail "PR #$n 的 head 分支 $(safe_text "$br" 80) 不是 pr/<slug>"
[ "$xr" = false ] || fail "PR #$n 來自 fork"
[ "$base" = main ] || fail "PR #$n 的 base 不是 main"
[[ $h =~ ^[0-9a-f]{40}$ ]] || fail "取不到 PR #$n 的 head"
timeout 120 git fetch -q origin main "refs/heads/$br" >/dev/null 2>&1 || true
if git cat-file -e "$h^{commit}" 2>/dev/null && mb=$(git merge-base refs/remotes/origin/main "$h" 2>/dev/null); then
  cls=$(git diff -z --no-renames --name-only "$mb" "$h" | pr_path_class)   # --no-renames：改名的舊路徑也檢查
  grep -qP '^CODE\t' <<<"$cls" && fail "PR #$n 動到程式碼（$(grep -P '^CODE\t' <<<"$cls" | cut -f2 | head -3 | paste -sd' ')），pr-land.sh 不會合併；程式碼只走批次"
  u=$(grep -P '^USER\t' <<<"$cls" | cut -f2 | head -5 | paste -sd' ')
  [ -n "$u" ] && echo "REQUIRES-USER $u$([ -z "$ua" ] && echo "（未加 --user-approved：pr-land.sh 不會合併，取得使用者核准後重跑並加 --user-approved）")"
else echo "（注意：本機沒有 PR head，無法預檢路徑；pr-land.sh 合併前仍會檢查）"; fi
mkdir -p "$PR_APPROVED_DIR" && chmod 700 "$PR_APPROVED_DIR" || fail "無法建立 $PR_APPROVED_DIR"
printf '%s\n%s%s\n' "$h" "${ua:+user-approved }" "$sum" > "$PR_APPROVED_DIR/.$n.tmp" && mv -f "$PR_APPROVED_DIR/.$n.tmp" "$PR_APPROVED_DIR/$n" || fail "寫登記檔失敗"
log pr "pr-approve #$n $br head ${h:0:7}${ua:+ user-approved}"
echo "PR APPROVED #$n $h${ua:+ user-approved}"
