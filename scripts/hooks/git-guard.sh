#!/usr/bin/env bash
# PreToolUse(Bash) hook：擋下會丟棄他人改動或改寫 main 歷史的 git 指令。只在 moda 工作階段生效。
# 起因：2026-12-05 03:14 swe-1048 在主 working tree 執行 `git reset --hard origin/main && git clean -f -d`
#       （origin/main 是 22:52 的舊 GitHub 遠端），並 `git rebase origin/main` 改寫 main 歷史；
#       2026-12-04 22:52 有 swe 在主 tree 切到自己的分支，coordinator 的 commit 落到 swe 分支後被 reset 掉。
# 規則（AGENTS.md Git Worktree §6）：
#   1 任何位置：git reset --hard、git clean、git stash、git checkout/restore 整個目錄（. 或 :/）
#   2 任何位置：碰遠端（git fetch/pull/push、origin/ 參照）——本機 main 是唯一真實來源，GitHub 遠端已過期
#   3 主 working tree：git checkout/switch 切分支、git rebase、git reset（任何模式）
set -u
in=$(cat)
[ "${ANTHROPIC_BASE_URL:-}" = "http://127.0.0.1:4000" ] || exit 0
[ "$(jq -r '.tool_name // empty' <<<"$in")" = Bash ] || exit 0
c=$(jq -r '.tool_input.command // empty' <<<"$in")
cwd=$(jq -r '.cwd // empty' <<<"$in")
grep -qE '\bgit\b' <<<"$c" || exit 0
ROOT=/home/ubuntu/Workspace/oh-my-moda
deny() {
  echo "$(date '+%F %T') ${HERDR_PANE_ID:-?} DENY git | ${c:0:200}" >> $ROOT/docs/coordination/unexecuted-cmd.log
  jq -n --arg r "已攔截：$1（AGENTS.md Git Worktree §6）。主 working tree 同時有其他角色未提交的改動，這類指令會把它們丟掉或改寫 main 歷史。需要還原請只還原自己改的指定檔案；真的卡住就回報 lead，不要換別的寫法繞過。" \
    '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:"deny",permissionDecisionReason:$r}}'
  exit 0
}
G='\bgit(\s+-C\s+\S+)*\s+'
grep -qE "${G}reset\b[^;&|]*--hard"            <<<"$c" && deny "禁止 git reset --hard"
grep -qE "${G}(clean|stash)\b"                 <<<"$c" && deny "禁止 git clean／git stash"
grep -qE "${G}(checkout|restore)\b[^;&|]*\s(\.|:/)(\s|$|[;&|])" <<<"$c" && deny "禁止還原整個目錄（checkout/restore .）"
grep -qE "${G}(fetch|pull|push)\b|\borigin/"   <<<"$c" && deny "禁止使用遠端（fetch/pull/push、origin/…）；以本機 main／develop 為準"

# 判斷目標是否為主 working tree：-C 或 cd 指到 oh-my-moda-wt 下視為 worktree；否則看 -C 路徑或目前 cwd
if grep -qE "(-C|cd)\s+$ROOT-wt/" <<<"$c"; then exit 0; fi
main=0
grep -qE -- "-C\s+$ROOT(/oh-my-moda)?/?(\s|$)" <<<"$c" && main=1
case "$cwd" in "$ROOT"|"$ROOT"/*) [ $main = 0 ] && ! grep -qE -- '-C\s+/' <<<"$c" && main=1 ;; esac
[ $main = 1 ] || exit 0
grep -qE "${G}(switch|rebase|reset)\b" <<<"$c" && deny "主 working tree 禁止 switch／rebase／reset"
# checkout 只允許「git checkout -- <指定檔案>」
if grep -qE "${G}checkout\b" <<<"$c" && ! grep -qE "${G}checkout\s+--\s+\S" <<<"$c"; then
  deny "主 working tree 禁止 git checkout 切分支（只能 git checkout -- <指定檔案>）"
fi
exit 0
