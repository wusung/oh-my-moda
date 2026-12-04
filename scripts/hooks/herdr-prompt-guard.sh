#!/usr/bin/env bash
# PreToolUse(Bash) hook：在 herdr agent prompt 送出「之前」擋下兩類錯誤（只在 moda 工作階段生效）：
#   1. prompt 自己（目標 = $HERDR_PANE_ID）：等於沒派工。
#   2. 交接單路徑不可解析：用相對路徑 handoff/...，或絕對路徑指向不存在的檔案。
#      交接單可能在 worktree 內，接收方 cwd 不同，相對路徑必定找錯地方。
set -u
in=$(cat)
[ "${ANTHROPIC_BASE_URL:-}" = "http://127.0.0.1:4000" ] || exit 0
cmd=$(jq -r '.tool_input.command // empty' <<<"$in")
[[ "$cmd" == *"herdr agent prompt"* || "$cmd" == *"herdr tab close"* ]] || exit 0

deny() {
  echo "$(date '+%F %T') ${HERDR_PANE_ID:-?} DENY $1 | ${cmd:0:200}" >> /home/ubuntu/Workspace/oh-my-moda/docs/coordination/unexecuted-cmd.log
  jq -n --arg r "$2" '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:"deny",permissionDecisionReason:$r}}'
  exit 0
}

# 3. 關閉仍持有未清理 worktree 的 swe/test/qa tab：agent 狀態 done ≠ 任務完工（完工 = 已 merge 且 worktree 已移除）。
wts=$(git -C /home/ubuntu/Workspace/oh-my-moda worktree list --porcelain | sed -n 's#^worktree ##p')
while read -r tab; do
  [ -n "$tab" ] || continue
  lbl=$(herdr tab list --workspace "${tab%%:*}" 2>/dev/null | jq -r --arg t "$tab" '.result.tabs[]|select(.tab_id==$t)|.label')
  [[ "$lbl" =~ ^(swe|test|qa)-[0-9]+$ ]] || continue
  # 該實例持有的 worktree：路徑以 -<label> 結尾，或其任一交接單（檔名/內容含 label）提到的 worktree 分支。
  wt=$(grep -E -- "-$lbl\$" <<<"$wts" | head -1)
  if [ -z "$wt" ]; then
    refs=$( { fdfind -t f -g "*$lbl*.md" /home/ubuntu/Workspace/oh-my-moda/handoff /home/ubuntu/Workspace/oh-my-moda-wt 2>/dev/null; rg -l -e "Assignee:\\W*$lbl\\b" /home/ubuntu/Workspace/oh-my-moda/handoff /home/ubuntu/Workspace/oh-my-moda-wt/*/handoff -g "*.md" 2>/dev/null; } | sort -u)
    for w in $wts; do
      b=${w##*/}; [ "$w" = /home/ubuntu/Workspace/oh-my-moda ] && continue
      [ -n "$refs" ] && rg -q --fixed-strings -- "$b" $refs && { wt=$w; break; }
    done
  fi
  [ -n "$wt" ] && deny tabclose "已攔截：$tab（$lbl）仍持有 worktree $wt，任務尚未完工（完工 = 已 merge main 且 worktree 已移除）。agent 狀態 done 只代表它閒置，不代表完工。請改用 herdr agent prompt 催它繼續 開發→自測→QA 自審→merge→release platform，或由它自行 merge＋清理後再關。"
done < <(grep -oP 'herdr tab close\s+\K[^\s;&|]+' <<<"$cmd" | tr -d "\"'")

me=${HERDR_PANE_ID:-}
if [ -n "$me" ]; then
  while read -r tgt; do
    tgt=${tgt//\"/}; tgt=${tgt//\'/}
    [ "$tgt" = "$me" ] && deny self "已攔截：這個 herdr agent prompt 的目標 $tgt 就是你自己的 pane，送了等於沒派工。請改送給真正的接收方（swe-N/test-N/qa-N/platform 等，用 herdr pane list --workspace wD 查 pane_id），或者自己直接處理，不要轉給自己。"
  done < <(grep -oP 'herdr agent prompt\s+\K\S+' <<<"$cmd")
fi

# 4. 一般進度通知不送 coordinator（使用者 2026-12-04：「通知 lead 的，就不要再通知 coordinator」）。
#    使用者：「coordinator 應該只收到他自己問題，與需要做決策/資源方面的事」。只放行兩種開頭：
#    「【回覆 coordinator】」＝回答 coordinator 本人提出的問題；「【上報使用者】」＝需使用者決策／資源（權限、破壞性操作、實例上限）。起因：lead 迴圈重送「SA-040 完成」到 wD:p12 共 37 次。
if grep -qP 'herdr agent prompt\s+["'"'"']?wD:p12\b' <<<"$cmd" && ! grep -qE '【(上報使用者|回覆 coordinator)】' <<<"$cmd"; then
  deny coord "已攔截：不要把進度／完工通知送給 coordinator（wD:p12）。完工通知只送 lead（wD:pT）一次即可；coordinator 會以事實核對自行掌握進度。coordinator 只收兩種訊息：回答 coordinator 本人提出的問題（訊息以「【回覆 coordinator】」開頭），或需要使用者決策／資源（權限、破壞性操作、實例上限，以「【上報使用者】」開頭）。這則不用重送，直接結束本輪。"
fi

rel=$(grep -oP '(?<![\w./-])handoff/[^\s"'"'"'`，。）]+\.md' <<<"$cmd" | sort -u)
[ -n "$rel" ] && deny relpath "已攔截：交接單用了相對路徑（$(tr '\n' ' ' <<<"$rel")）。接收方的 cwd 和你不同，交接單也可能在你的 worktree 裡，相對路徑會找不到。請改用絕對路徑，例如 /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-<label>/handoff/<file>.md 或 /home/ubuntu/Workspace/oh-my-moda/handoff/<file>.md，先 ls 確認檔案存在再送。"

while read -r p; do
  [ -n "$p" ] && [ ! -f "$p" ] && deny missing "已攔截：交接單 $p 不存在。請先用 Write 寫好該檔（ls 確認），再送 prompt。"
done < <(grep -oP '/[^\s"'"'"'`，。）]*handoff/[^\s"'"'"'`，。）]+\.md' <<<"$cmd" | sort -u)
exit 0
