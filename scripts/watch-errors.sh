#!/usr/bin/env bash
# 第 1.5 層：API Error 自動恢復。每 CHECK 秒掃所有 idle 的 agent pane，畫面出現 "API Error" 就處置：
#   ctx < 85%  → 直接 prompt「繼續」（等同 Resend）
#   ctx >= 85% → /compact 壓縮後再「繼續」；compact 失敗 → /clear 後以交接單／角色重新起頭（進度看 git diff）
# 上限：同一 pane 每小時最多 MAX 次；超過則通知所屬 lead 關閉改派（常駐角色則記錄待 coordinator 處理）。
set -u
. "$(dirname "$0")/lib-roles.sh"
CHECK=60; MAX=3
CNT=$COORD/.watch-errors; mkdir -p "$CNT"

ctx_of()   { herdr agent read "$1" --source visible 2>/dev/null | rg -o 'ctx\[[^]]*\](\d+)%' -r '$1' | tail -1; }
has_err()  { herdr agent read "$1" --source visible 2>/dev/null | tail -15 | rg -q 'API Error|Resend your message'; }
wait_idle(){ herdr agent wait "$1" --until idle --until "done" --timeout "${2:-600000}" >/dev/null 2>&1; }

task_for() { # label -> handoff 檔（Assignee 欄含該 label，取最新）
  rg -l "\*\*Assignee:\*\*.*\b$1\b" "$HANDOFF_DIR"/T-*.md 2>/dev/null | xargs -r ls -t | head -1
}
resume_text() { # label
  local t
  if [ -n "${RESIDENT[$1]:-}" ]; then
    echo "你剛才因 API Error 中斷。你是 $1。請先 Read $ROOT/AGENTS.md，再 Read $BACKLOG，繼續你手上未完成的工作（不清楚進度就看 git -C $ROOT status 與 handoff/）。$NS"
  elif t=$(task_for "$1") && [ -n "$t" ]; then
    echo "你剛才因 API Error 中斷。你是 $1，任務是 $t。請先 Read 該交接單，用 git -C $ROOT diff --stat 與 git diff 確認已完成的進度，從中斷處繼續，不要重做已完成部分、不要改範圍外檔案。$NS"
  else
    echo "你剛才因 API Error 中斷，請從中斷處繼續原本的工作。$NS"
  fi
}

recover() { # label pane
  local label=$1 pane=$2 f n ctx o
  f=$CNT/${pane//:/_}; find "$f" -mmin +60 -delete 2>/dev/null
  n=$(( $(cat "$f" 2>/dev/null || echo 0) + 1 ))
  if [ "$n" -gt "$MAX" ]; then
    [ "$n" -eq $(( MAX + 1 )) ] || return; echo "$n" > "$f"
    if o=$(owner_for "$label"); then
      herdr agent prompt "$o" "coordinator 通報：$label（pane $pane）1 小時內 API Error 自動恢復已失敗 $MAX 次。請依 §7/§8 保存 diff、herdr tab close 該 tab，改派新實例或拆小任務。$NS" >/dev/null 2>&1
    fi
    log errors "$label $pane 恢復超過 $MAX 次 → 停止自動恢復，通知 ${o:-coordinator}"; return
  fi
  echo "$n" > "$f"
  ctx=$(ctx_of "$pane"); ctx=${ctx:-0}
  if [ "$ctx" -ge 85 ]; then
    log errors "$label $pane API Error, ctx ${ctx}% → /compact（第 $n 次）"
    herdr agent prompt "$pane" "/compact" >/dev/null 2>&1; sleep 5; wait_idle "$pane" 600000
    if has_err "$pane" || [ "$(ctx_of "$pane")" -ge 85 ] 2>/dev/null; then
      # /clear 會失憶：只有確定交接單（或常駐角色）時才 clear 後重新起頭，否則交給所屬 lead 重新派工
      if [ -z "${RESIDENT[$label]:-}" ] && [ -z "$(task_for "$label")" ]; then
        o=$(owner_for "$label")
        log errors "$label $pane compact 失敗且找不到 Assignee=$label 的交接單 → 不 clear，通知 ${o:-coordinator}"
        [ -n "$o" ] && herdr agent prompt "$o" "coordinator 通報：$label（pane $pane）API Error 且 context 已滿、compact 失敗，handoff/ 中沒有 Assignee 為 $label 的交接單，無法自動接續。請依 §7/§8 保存 diff、herdr tab close 該 tab，改派新實例（交接單 Assignee 寫明 swe-N）。$NS" >/dev/null 2>&1
        return
      fi
      log errors "$label $pane compact 失敗 → /clear"
      herdr agent prompt "$pane" "/clear" >/dev/null 2>&1; sleep 5; wait_idle "$pane" 60000
    fi
  else
    log errors "$label $pane API Error, ctx ${ctx}% → 繼續（第 $n 次）"
  fi
  herdr agent prompt "$pane" "$(resume_text "$label")" >/dev/null 2>&1
}

log errors "watch-errors 啟動"
while :; do
  tabs=$(herdr tab list --workspace $WS 2>/dev/null | jq -r '.result.tabs[] | "\(.tab_id)\t\(.label)"')
  panes=$(herdr pane list --workspace $WS 2>/dev/null)
  while IFS=$'\t' read -r tab label; do
    case "$label" in lead|lead-2|architect|pm|sa|platform|qa|test|swe-*|test-*|qa-*) ;; *) continue ;; esac
    pane=$(jq -r --arg t "$tab" '[.result.panes[]|select(.tab_id==$t)][0].pane_id' <<<"$panes")
    st=$(jq -r --arg p "$pane" '.result.panes[]|select(.pane_id==$p)|.agent_status // "none"' <<<"$panes")
    [ "$st" = idle ] || [ "$st" = "done" ] || continue
    has_err "$pane" && recover "$label" "$pane"
  done <<<"$tabs"
  sleep $CHECK
done
