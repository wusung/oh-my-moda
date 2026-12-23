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
D=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
. "$D/lib-roles.sh"
PATROL_INTERVAL=${PATROL_INTERVAL:-600}

# pump_once：單一執行 pump.sh（$COORD/.pump.lock）。拿不到鎖（上一輪仍在跑）→ 記「pump 略過（上一輪執行中）」，不是失敗；
#   只有 pump.sh 本身 exit≠0 才記「pump 執行失敗（exit <碼>）」（碼在 pump.sh 結束當下取）。
#   鎖由本程序以 fd 8 持有，pump.sh 以 8>&- 執行：pump 背景啟動的子孫（release.sh、push 等）不會繼承鎖而佔住下一輪。
#   （2026-12-09 起因：舊寫法 `flock -n … pump.sh || log "pump 執行失敗（exit $?）"` 把「上一輪執行中」也記成 exit 1 的失敗。）
#   單輪上限 PUMP_MAX（預設 1200 秒）：timeout 到期 TERM（再 30 秒 KILL）pump.sh 與其前景子程序，記「pump 逾時（…）：停在 規則 <n>（pump.sh:<行>…）」；
#   本輪 ≥ PUMP_SLOW（300）秒記「pump 本輪 <n>s（慢…）」。步驟取自 pump.sh DEBUG trap 寫的 $COORD/.pump/round-step（2026-12-19：一輪跑 88 分無從判定停在哪）。
pump_once() {
  local rc m t0=$SECONDS
  exec 8>>"$COORD/.pump.lock" || { log watch "pump 鎖檔無法開啟（$COORD/.pump.lock）"; return 0; }
  if ! flock -n 8; then exec 8>&-; log watch "pump 略過（上一輪執行中）"; return 0; fi
  timeout -k 30 "${PUMP_MAX:-1200}" "$D/pump.sh" 8>&-; rc=$?
  exec 8>&-
  m=$(python3 -I "$ROOT/scripts/py/pump_step.py" --rc "$rc" --secs $((SECONDS - t0)) --max "${PUMP_MAX:-1200}" --slow "${PUMP_SLOW:-300}" --step-file "$COORD/.pump/round-step" --pump "$D/pump.sh" --trace "$COORD/.pump/round-trace" --timing-log "$COORD/pump-timing.log"); [ -z "$m" ] || log watch "$m"
  return 0
}
# 測試用：COORD_WATCH_LIB=1 source 本檔只載入函式（scripts/tests/coordinator-watch-test.sh）
[ "${COORD_WATCH_LIB:-}" = 1 ] && return 0
TRIG=$COORD/.pump-trigger; touch "$TRIG"

keep() { while :; do "$@"; log watch "$* 結束（exit $?），10s 後重啟"; sleep 10; done; }
trap 'kill 0' EXIT INT TERM

if command -v inotifywait >/dev/null; then
  keep "$D/watch-files.sh" &
  keep "$D/event-watch.sh" files &
else log watch "inotifywait 未安裝，檔案事件停用（只剩 herdr 事件與定時備援）"; fi
keep "$D/event-watch.sh" herdr &
# 審查收尾快速路徑（2026-12-23 REVIEW-QUEUE-throughput）：同一觸發檔、不經 pump 去抖動與 .pump.lock，判定寫入／review agent 閒置即「記錄判定→關 review tab→開下一張」；備援 REVIEW_NEXT_FALLBACK 秒（review_next.py 檔頭）
command -v inotifywait >/dev/null && { while :; do inotifywait -qq -e attrib,close_write "$TRIG" -t "${REVIEW_NEXT_FALLBACK:-300}"; python3 -I "$ROOT/scripts/py/review_next.py" --root "$ROOT" run >/dev/null 2>&1; done & }   # bash-ok: 單行 runner，邏輯在 review_next.py
keep "$D/quota-watch.sh" &
keep "$D/ommd-agent-report.sh" &

# pump runner：觸發檔一有變動，等 PUMP_DEBOUNCE 秒（合併連續事件）再跑；最多 PUMP_FALLBACK 秒跑一次
(
  while :; do
    if command -v inotifywait >/dev/null; then
      inotifywait -qq -e attrib,close_write "$TRIG" -t "${PUMP_FALLBACK:-600}"; why=$?
    else sleep 120; why=2; fi
    [ "$why" -eq 0 ] && { sleep "${PUMP_DEBOUNCE:-8}"; log watch "pump ← 事件（最後一個：$(head -c 80 "$TRIG")）"; }
    pump_once
    [ "$why" -eq 2 ] && log watch "pump 定時備援（${PUMP_FALLBACK:-600}s 無事件）"
  done
) &

while :; do
  "$D/patrol.sh"; echo "$(date +%T) patrol ok"
  sleep "$PATROL_INTERVAL"
done
