#!/usr/bin/env bash
# 第 3 層：安全網輪詢（由 coordinator-watch.sh 每 30 分鐘呼叫）。
# 負責：空殼 pane 啟動 moda、權限模式非 bypass 時重啟恢復、blocked 記錄（不自動回答）、swe-N 閒置以事實核對（swe_facts）決定提示本人／關 tab／通知 lead、主 tree detached HEAD 自動接回、
#       常駐角色的 watch-idle 程序掛掉時代為提示。
# 規則：同一 pane 連續 2 次巡檢都是 idle/done 才提示一次，恢復 working 後重新計數。
set -u
. "$(dirname "$0")/lib-roles.sh"
STATE=$COORD/.patrol-state
touch "$STATE"

# 權限模式守衛（使用者 2026-12-05：「發現任何 tab 不在 bypass 模式就自動重啟恢復」）。
# moda 角色若被切到 auto mode，分類器需要 Claude 模型，moda 沒有 → 每次呼叫都失敗（「There's an issue with the selected model」）；
# 該 session 的 Shift+Tab 選單已無 bypass，只能以 restart-tabs.sh（--resume 保留對話）重啟，moda 啟動時預設 bypass。
# 只處理 idle/done 的 pane（不打斷工作）；同一 label 30 分鐘內只重啟一次，重覆發生只記 log。
bypass_guard() {
  local label=$1 pane=$2 mode f now last
  mode=$(herdr agent read "$pane" --source visible --lines 4 2>/dev/null | grep -oE '(bypass permissions|auto mode|manual mode|accept edits|plan mode) on' | tail -1)
  [ -z "$mode" ] && return 1                       # 讀不到狀態列（對話框等）：不判斷
  [ "$mode" = "bypass permissions on" ] && return 1
  f=$COORD/.bypass-restart-$label; now=$(date +%s); last=$(stat -c %Y "$f" 2>/dev/null || echo 0)
  if [ $(( now - last )) -lt 1800 ]; then log patrol "$label $pane 仍為「$mode」（30 分鐘內已重啟過，冷卻中，需人工查原因）"; return 0; fi
  touch "$f"
  local err=0
  herdr agent read "$pane" --source recent-unwrapped --lines 40 2>/dev/null | grep -q "issue with the selected model" && err=1
  local out; out=$(WAIT=30 bash "$(dirname "$0")/restart-tabs.sh" "$label" 2>&1 | tail -1)
  log patrol "$label $pane 權限模式「$mode」→ 重啟恢復 bypass：$out"
  if [[ "$out" == OK* ]] && [ "$err" = 1 ]; then
    herdr agent prompt "$pane" "剛才權限模式被切到「$mode」（需要 Claude 分類器，moda 沒有），模型呼叫失敗；巡邏已重啟並恢復 bypass permissions，對話保留。請從中斷前的步驟繼續原任務。" >/dev/null 2>&1 \
      && log patrol "$label $pane 中斷前有模型錯誤 → 提示繼續原任務"
  fi
  return 0
}

tabs=$(herdr tab list --workspace $WS | jq -r '.result.tabs[] | "\(.tab_id)\t\(.label)"')
panes=$(herdr pane list --workspace $WS)
: > "$STATE.new"
while IFS=$'\t' read -r tab label; do
  case "$label" in lead|pm|sa|swe-*|test-*|qa-*|qa|test|platform|boot-test) ;; *) continue ;; esac
  pane=$(jq -r --arg t "$tab" '[.result.panes[]|select(.tab_id==$t)][0].pane_id' <<<"$panes")
  agent=$(jq -r --arg p "$pane" '.result.panes[]|select(.pane_id==$p)|.agent // "null"' <<<"$panes")
  st=$(jq -r --arg p "$pane" '.result.panes[]|select(.pane_id==$p)|.agent_status // "none"' <<<"$panes")
  if [ "$agent" = null ]; then
    log patrol "$label $pane 空殼 → pane run moda"; herdr pane run "$pane" moda >/dev/null 2>&1; continue
  fi
  if [ "$st" = blocked ]; then log patrol "$label $pane blocked（不自動回答，需人工查看）"; continue; fi
  if [ "$st" != idle ] && [ "$st" != "done" ]; then continue; fi
  bypass_guard "$label" "$pane" && continue
  continue   # 閒置推進改由 pump.sh 依事實處理（swe-N、lead、pm、sa），巡邏只負責空殼／blocked／上限／主 tree／稽核
  if [ -n "${RESIDENT[$label]:-}" ] && pgrep -f "watch-idle\.sh $label\$" >/dev/null; then continue; fi
  prev=$(awk -v p="$pane" '$1==p{print $2}' "$STATE")
  n=$(( ${prev:-0} + 1 )); echo "$pane $n" >> "$STATE.new"
  [ "$n" -eq 2 ] || continue
  if [[ "$label" == swe-* ]]; then
    IFS=$'\t' read -r stage id fact <<<"$(swe_facts "$label")"
    if [ "$stage" = done ]; then
      herdr tab close "$tab" >/dev/null 2>&1 && log patrol "$label $id 事實核對完工 → tab close" \
        && herdr agent prompt "${RESIDENT[lead]}" "巡檢（事實核對）：$label（$id）已 commit 並交合併單給 platform，已關閉該 tab；swe 名額 +1。" >/dev/null 2>&1
    elif [ "$stage" = unknown ]; then
      herdr agent prompt "${RESIDENT[lead]}" "巡檢（事實核對）：$label（$id）idle，狀態無法判定：$fact 請查明並處理。$NS" >/dev/null 2>&1 && log patrol "$label $id unknown → 通知 lead"
    else
      herdr agent prompt "$pane" "巡檢（事實核對，不依你的回報）：$id 目前卡在「$stage」。$fact 只做這一步，做完貼真實輸出。$NS" >/dev/null 2>&1 && log patrol "$label $id $stage → 提示本人"
    fi
  elif m=$(msg_for "$label"); then
    herdr agent prompt "$pane" "$m" >/dev/null 2>&1 && log patrol "$label $pane idle（watch-idle 未執行）→ 提示"
  elif o=$(owner_for "$label"); then
    herdr agent prompt "$o" "巡檢：$label（tab $tab, pane $pane）已 idle 兩次巡檢。請驗收其交付物；完成就 herdr tab close $tab，未完成就退回或改派。$NS" >/dev/null 2>&1 \
      && log patrol "$label $pane idle → 通知 $o"
  fi
done <<<"$tabs"
mv "$STATE.new" "$STATE"

# 主 working tree 必須在 main：detached HEAD 且 main 為其祖先 → 快轉並接回（不動工作檔）；否則只通知 lead。
if ! git -C $ROOT symbolic-ref -q HEAD >/dev/null; then
  h=$(git -C $ROOT rev-parse HEAD)
  if git -C $ROOT merge-base --is-ancestor main "$h"; then
    git -C $ROOT update-ref -m "patrol: ff main to detached HEAD" refs/heads/main "$h" && git -C $ROOT symbolic-ref HEAD refs/heads/main \
      && log patrol "主 tree detached HEAD $h → main 快轉並接回"
  else
    herdr agent prompt "${RESIDENT[lead]}" "巡檢：主 working tree 為 detached HEAD（$h），且與 main 分岔，無法自動接回。請決定合併方式；禁止 reset --hard。$NS" >/dev/null 2>&1 && log patrol "主 tree detached 且分岔 → 通知 lead"
  fi
fi

# 實例上限稽核：任一角色超過 CAP 即通知 lead（冷卻 1800s）
over=""
{ c=$(role_count swe); [ "$c" -gt "$CAP" ] && over+="swe=$c "; }
for r in test qa; do c=$(role_count $r); [ "$c" -gt 0 ] && over+="$r=$c(已停用) "; done
if [ -n "$over" ]; then
  f=$COORD/.patrol-over; now=$(date +%s); last=$(stat -c %Y "$f" 2>/dev/null || echo 0)
  if [ $(( now - last )) -ge 1800 ]; then
    herdr agent prompt "${RESIDENT[lead]}" "巡檢（實測）：實例超過上限 $CAP：$over。請依 AGENTS.md 關閉多餘或已完工的實例（先保存 WIP），回覆 herdr tab list 實際輸出。不要 prompt 自己。$NS" >/dev/null 2>&1 \
      && { touch "$f"; log patrol "超量 $over → 通知 lead"; }
  else log patrol "超量 $over（冷卻中）"; fi
fi

# 每日 Done 稽核（24h 一次）：backlog Done 項目逐項以事實核對，不一致通知 lead。
f=$COORD/.done-audit; now=$(date +%s); last=$(stat -c %Y "$f" 2>/dev/null || echo 0)
if [ $(( now - last )) -ge 86400 ]; then touch "$f"; "$(dirname "$0")/done-audit.sh" >/dev/null 2>&1; log patrol "done-audit 執行"; fi
