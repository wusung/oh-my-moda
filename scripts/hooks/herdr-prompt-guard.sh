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

# 3. 關閉未完工的 swe tab：agent 狀態 done ≠ 任務完工。以推進器同一套事實核對（lib-roles.sh swe_facts）判斷，
#    2026-12-05 起 swe 完工＝已 commit 並交合併單給 platform（worktree 留給 platform，不算 swe 持有），或已合入 develop。
#    舊版以「交接單內容提到 worktree 名稱」判斷，交接單幾乎都寫到 develop，把共用 develop worktree 誤判為 swe 持有（swe-1067、swe-1075 誤擋）。
. /home/ubuntu/Workspace/oh-my-moda/scripts/lib-roles.sh
while read -r tab; do
  [ -n "$tab" ] || continue
  lbl=$(herdr tab list --workspace "${tab%%:*}" 2>/dev/null | jq -r --arg t "$tab" '.result.tabs[]|select(.tab_id==$t)|.label')
  [[ "$lbl" =~ ^swe-([0-9]+|ommd)$ ]] || continue
  IFS=$'\t' read -r st id fact <<<"$(swe_facts "$lbl")"
  case "$st" in
    done) ;;
    unknown|start) ;;   # 找不到交接單，或尚未開工（沒有 worktree、沒有改動可遺失）：不擋，派工與否由 lead 負責
    *) deny tabclose "已攔截：$tab（$lbl，$id）事實核對尚未完工（階段 $st）：$fact agent 狀態 done 只代表閒置。swe 完工＝已 commit 並交合併單 handoff/<TaskID>-merge-platform.md，或已合入 develop。請用 herdr agent prompt 催它完成這一步再關。" ;;
  esac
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
if grep -qP 'herdr agent prompt\s+["'"'"']?wD:p12\b' <<<"$cmd" && ! grep -qE '【(上報使用者|回覆 coordinator|版本更新)】' <<<"$cmd"; then
  deny coord "已攔截：不要把進度／完工通知送給 coordinator（wD:p12）。完工通知只送 lead（wD:pT）一次即可；coordinator 會以事實核對自行掌握進度。coordinator 只收兩種訊息：回答 coordinator 本人提出的問題（訊息以「【回覆 coordinator】」開頭），或需要使用者決策／資源（權限、破壞性操作、實例上限，以「【上報使用者】」開頭）。這則不用重送，直接結束本輪。"
fi

rel=$(grep -oP '(?<![\w./-])handoff/[^\s"'"'"'`，。）]+\.md' <<<"$cmd" | sort -u)
[ -n "$rel" ] && deny relpath "已攔截：交接單用了相對路徑（$(tr '\n' ' ' <<<"$rel")）。接收方的 cwd 和你不同，交接單也可能在你的 worktree 裡，相對路徑會找不到。請改用絕對路徑，例如 /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-<label>/handoff/<file>.md 或 /home/ubuntu/Workspace/oh-my-moda/handoff/<file>.md，先 ls 確認檔案存在再送。"

while read -r p; do
  [ -n "$p" ] && [ ! -f "$p" ] && deny missing "已攔截：交接單 $p 不存在。請先用 Write 寫好該檔（ls 確認），再送 prompt。"
done < <(grep -oP '/[^\s"'"'"'`，。）]*handoff/[^\s"'"'"'`，。）]+\.md' <<<"$cmd" | sort -u)
exit 0
