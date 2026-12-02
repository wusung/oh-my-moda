#!/usr/bin/env bash
# PreToolUse(Bash) hook：在 herdr agent prompt 送出「之前」擋下兩類錯誤（只在 moda 工作階段生效）：
#   1. prompt 自己（目標 = $HERDR_PANE_ID）：等於沒派工。
#   2. 交接單路徑不可解析：用相對路徑 handoff/...，或絕對路徑指向不存在的檔案。
#      交接單可能在 worktree 內，接收方 cwd 不同，相對路徑必定找錯地方。
set -u
in=$(cat)
[ "${ANTHROPIC_BASE_URL:-}" = "http://127.0.0.1:4000" ] || exit 0
cmd=$(jq -r '.tool_input.command // empty' <<<"$in")
[[ "$cmd" == *"herdr agent prompt"* ]] || exit 0

deny() {
  echo "$(date '+%F %T') ${HERDR_PANE_ID:-?} DENY $1 | ${cmd:0:200}" >> /home/ubuntu/Workspace/oh-my-moda/docs/coordination/unexecuted-cmd.log
  jq -n --arg r "$2" '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:"deny",permissionDecisionReason:$r}}'
  exit 0
}

me=${HERDR_PANE_ID:-}
if [ -n "$me" ]; then
  while read -r tgt; do
    tgt=${tgt//\"/}; tgt=${tgt//\'/}
    [ "$tgt" = "$me" ] && deny self "已攔截：這個 herdr agent prompt 的目標 $tgt 就是你自己的 pane，送了等於沒派工。請改送給真正的接收方（swe-N/test-N/qa-N/platform 等，用 herdr pane list --workspace wD 查 pane_id），或者自己直接處理，不要轉給自己。"
  done < <(grep -oP 'herdr agent prompt\s+\K\S+' <<<"$cmd")
fi

rel=$(grep -oP '(?<![\w./-])handoff/[^\s"'"'"'`，。）]+\.md' <<<"$cmd" | sort -u)
[ -n "$rel" ] && deny relpath "已攔截：交接單用了相對路徑（$(tr '\n' ' ' <<<"$rel")）。接收方的 cwd 和你不同，交接單也可能在你的 worktree 裡，相對路徑會找不到。請改用絕對路徑，例如 /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-<label>/handoff/<file>.md 或 /home/ubuntu/Workspace/oh-my-moda/handoff/<file>.md，先 ls 確認檔案存在再送。"

while read -r p; do
  [ -n "$p" ] && [ ! -f "$p" ] && deny missing "已攔截：交接單 $p 不存在。請先用 Write 寫好該檔（ls 確認），再送 prompt。"
done < <(grep -oP '/[^\s"'"'"'`，。）]*handoff/[^\s"'"'"'`，。）]+\.md' <<<"$cmd" | sort -u)
exit 0
