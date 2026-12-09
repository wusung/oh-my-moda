#!/usr/bin/env bash
# 第 2 層：狀態事件（herdr agent wait）。單一常駐角色：working → idle/done 後等 GRACE 秒，仍 idle 才提示。
# 退避：提示後那輪若很短（<120s，多半是「沒事可做」），下次等待時間加倍，上限 3600s；有實質工作就重置。
# 用法：watch-idle.sh <label>   (label ∈ lead pm；sa 不由本腳本推：閒置推送只由推進器規則 5 sa_rule5 節流，coordinator 2026-12-09 裁決)
set -u
. "$(dirname "$0")/lib-roles.sh"
label=${1:?用法：watch-idle.sh <label>}
if [ "$label" = sa ]; then log idle "watch-idle sa 不啟動（sa 由推進器規則 5 推送）"; echo "WATCH-IDLE SKIP sa（由推進器規則 5 推送）"; exit 0; fi
pane=${RESIDENT[$label]:?unknown label}
GRACE=300; streak=0; nudged=0

log idle "watch-idle $label($pane) 啟動"
st=$(status_of "$pane")
while :; do
  if [ "$st" != idle ] && [ "$st" != "done" ]; then
    herdr agent wait "$pane" --until working >/dev/null 2>&1 || { sleep 30; st=$(status_of "$pane"); continue; }
    start=$(date +%s)
    herdr agent wait "$pane" --until idle --until "done" >/dev/null 2>&1 || { sleep 30; st=$(status_of "$pane"); continue; }
    dur=$(( $(date +%s) - start ))
    if [ "$nudged" = 1 ] && [ "$dur" -lt 120 ]; then streak=$(( streak + 1 )); else streak=0; fi
    nudged=0
  fi
  wait_s=$(( GRACE << streak )); [ "$wait_s" -gt 3600 ] && wait_s=3600
  sleep "$wait_s"
  st=$(status_of "$pane")
  if [ "$st" = idle ] || [ "$st" = "done" ]; then
    herdr agent prompt "$pane" "$(msg_for "$label")" >/dev/null 2>&1 && { nudged=1; log idle "$label idle ${wait_s}s → 提示 (streak=$streak)"; }
    st=working-pending
  fi
done
