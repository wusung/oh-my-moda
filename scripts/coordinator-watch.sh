#!/usr/bin/env bash
# Coordinator 監聽總管（watchdog）。在 herdr tab `watchdog` 前景執行；Ctrl+C 或關 tab 即全部停止。
# 2026-12-05 起改為事件觸發（使用者：「watchdog 改成 event trigger，先用 herdr 的作法」）：
#   1. watch-files.sh        檔案事件推送（inotify；backlog→lead、REQ→pm 等固定路由）
#   2. event-watch.sh herdr  herdr events.subscribe：agent 變 idle/done/blocked、tab 增減、pane 結束 → 觸發 pump
#   3. event-watch.sh files  inotify：release/*、任務分支、batch-* 移動（不看 main）、handoff/*.md 新增改寫 → 觸發 pump
#   4. pump runner           有觸發就去抖動 PUMP_DEBOUNCE 秒後執行 pump.sh（單一執行）；PUMP_FALLBACK 秒沒有事件也跑一次（時間型規則）
#   5b. ommd-agent-report.sh  ommd 狀態以 herdr pane.output_matched 事件偵測、report-agent 回報給 herdr，讓 2. 的 agent 狀態事件涵蓋 ommd（2026-12-06）
#   5. quota-watch.sh        後端額度監看：402 中斷後恢復時通知所有 moda tab
#   6. patrol.sh             安全網，每 PATROL_INTERVAL 秒（空殼 pane、blocked、上限、主 tree）
set -u
D=$(cd "$(dirname "$0")" && pwd)
. "$D/lib-roles.sh"
PATROL_INTERVAL=${PATROL_INTERVAL:-600}
TRIG=$COORD/.pump-trigger; touch "$TRIG"

keep() { while :; do "$@"; log watch "$* 結束（exit $?），10s 後重啟"; sleep 10; done; }
trap 'kill 0' EXIT INT TERM

if command -v inotifywait >/dev/null; then
  keep "$D/watch-files.sh" &
  keep "$D/event-watch.sh" files &
else log watch "inotifywait 未安裝，檔案事件停用（只剩 herdr 事件與定時備援）"; fi
keep "$D/event-watch.sh" herdr &
keep "$D/quota-watch.sh" &
keep "$D/ommd-agent-report.sh" &

# pump runner：觸發檔一有變動，等 PUMP_DEBOUNCE 秒（合併連續事件）再跑；最多 PUMP_FALLBACK 秒跑一次
(
  while :; do
    if command -v inotifywait >/dev/null; then
      inotifywait -qq -e attrib,close_write "$TRIG" -t "${PUMP_FALLBACK:-600}"; why=$?
    else sleep 120; why=2; fi
    [ "$why" -eq 0 ] && { sleep "${PUMP_DEBOUNCE:-8}"; log watch "pump ← 事件（最後一個：$(head -c 80 "$TRIG")）"; }
    flock -n "$COORD/.pump.lock" "$D/pump.sh" || log watch "pump 執行失敗（exit $?）"
    [ "$why" -eq 2 ] && log watch "pump 定時備援（${PUMP_FALLBACK:-600}s 無事件）"
  done
) &

while :; do
  "$D/patrol.sh"; echo "$(date +%T) patrol ok"
  sleep "$PATROL_INTERVAL"
done
