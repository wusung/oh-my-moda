#!/usr/bin/env bash
# Coordinator 三層監聽總管（watchdog）。在 herdr tab `watchdog` 前景執行；Ctrl+C 或關 tab 即全部停止。
#   1. watch-files.sh  檔案事件推送（inotify）
#   2. pump.sh         事實驅動推進器，每 PUMP_INTERVAL 秒（取代定時退避的 watch-idle.sh）
#   3. patrol.sh       安全網輪詢，每 PATROL_INTERVAL 秒
#   4. quota-watch.sh  後端額度監看：402 中斷後恢復時通知所有 moda tab
set -u
D=$(cd "$(dirname "$0")" && pwd)
. "$D/lib-roles.sh"
PATROL_INTERVAL=${PATROL_INTERVAL:-600}

keep() { while :; do "$@"; log watch "$* 結束（exit $?），10s 後重啟"; sleep 10; done; }
trap 'kill 0' EXIT INT TERM

if command -v inotifywait >/dev/null; then keep "$D/watch-files.sh" &
else log watch "inotifywait 未安裝，第 1 層停用"; fi
( while :; do "$D/pump.sh"; sleep "${PUMP_INTERVAL:-120}"; done ) &
keep "$D/quota-watch.sh" &

while :; do
  "$D/patrol.sh"; echo "$(date +%T) patrol ok"
  sleep "$PATROL_INTERVAL"
done
