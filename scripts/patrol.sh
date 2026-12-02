#!/usr/bin/env bash
# 第 3 層：安全網輪詢（由 coordinator-watch.sh 每 30 分鐘呼叫）。
# 負責：空殼 pane 啟動 moda、blocked 記錄（不自動回答）、swe-N/test-N/qa-N 閒置通知所屬 lead、
#       常駐角色的 watch-idle 程序掛掉時代為提示。
# 規則：同一 pane 連續 2 次巡檢都是 idle/done 才提示一次，恢復 working 後重新計數。
set -u
. "$(dirname "$0")/lib-roles.sh"
STATE=$COORD/.patrol-state
touch "$STATE"

tabs=$(herdr tab list --workspace $WS | jq -r '.result.tabs[] | "\(.tab_id)\t\(.label)"')
panes=$(herdr pane list --workspace $WS)
: > "$STATE.new"
while IFS=$'\t' read -r tab label; do
  case "$label" in lead|pm|sa|swe-*|test-*|qa-*|qa|test|platform) ;; *) continue ;; esac
  pane=$(jq -r --arg t "$tab" '[.result.panes[]|select(.tab_id==$t)][0].pane_id' <<<"$panes")
  agent=$(jq -r --arg p "$pane" '.result.panes[]|select(.pane_id==$p)|.agent // "null"' <<<"$panes")
  st=$(jq -r --arg p "$pane" '.result.panes[]|select(.pane_id==$p)|.agent_status // "none"' <<<"$panes")
  if [ "$agent" = null ]; then
    log patrol "$label $pane 空殼 → pane run moda"; herdr pane run "$pane" moda >/dev/null 2>&1; continue
  fi
  if [ "$st" = blocked ]; then log patrol "$label $pane blocked（不自動回答，需人工查看）"; continue; fi
  if [ "$st" != idle ] && [ "$st" != "done" ]; then continue; fi
  if [ -n "${RESIDENT[$label]:-}" ] && pgrep -f "watch-idle\.sh $label\$" >/dev/null; then continue; fi
  prev=$(awk -v p="$pane" '$1==p{print $2}' "$STATE")
  n=$(( ${prev:-0} + 1 )); echo "$pane $n" >> "$STATE.new"
  [ "$n" -eq 2 ] || continue
  if m=$(msg_for "$label"); then
    herdr agent prompt "$pane" "$m" >/dev/null 2>&1 && log patrol "$label $pane idle（watch-idle 未執行）→ 提示"
  elif o=$(owner_for "$label"); then
    herdr agent prompt "$o" "巡檢：$label（tab $tab, pane $pane）已 idle 兩次巡檢。請驗收其交付物；完成就 herdr tab close $tab，未完成就退回或改派。$NS" >/dev/null 2>&1 \
      && log patrol "$label $pane idle → 通知 $o"
  fi
done <<<"$tabs"
mv "$STATE.new" "$STATE"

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
