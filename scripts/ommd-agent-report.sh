#!/usr/bin/env bash
# ommd 狀態事件化（使用者 2026-12-06：「可以用 event trigger 嗎？herdr pane 是否有可以 event 可以訂閱」→「好 套去」）。
# herdr 認不出 ommd 是 agent，所以 ommd pane 不會產生 pane.agent_status_changed。本腳本把 ommd 的狀態用
# `herdr pane report-agent` 回報給 herdr，讓 event-watch.sh 既有的 agent 狀態訂閱直接觸發推進器：
#   working：固定底部區（v0.10.0-rc.3 起，scripts/py/ommd_screen.py fixedbar）每 5 秒重讀畫面——herdr 的比對逐列、不支援跨列，
#     工作中也一直有輸入列「❯」（2026-12-23 SA-210-ommd-status-fixedbar；窄畫面截斷的模式列、D-195／D-198／D-216 新畫面同樣算固定底部區，
#     不退回訂閱，SA-210-ommd-screen-narrow）；舊版畫面訂閱 herdr 的 pane.output_matched
#     （ommd 回到 `>`／`❯` 提示、或出現 `Allow this action? [y/n]`）等事件，返回後至少隔 5 秒才再讀（不連續重開 socat）。
#     REQ-316 新版核准選單只出現在固定底部區，由每 5 秒重讀＋ommd_screen.py 判 blocked（SA-355）；小於 20 欄沒有底部區時退回
#     `[y/n]` 且被終端折行，herdr 逐列比對認不出，最長等到訂閱逾時（900 秒）重讀才判 blocked（swe-ommd pane 不會這麼窄）
#   idle／blocked：每 5 秒讀一次畫面等它重新開始工作（herdr 沒有「不再符合」事件）；閒置滿 OMMD_TRIAL_IDLE 秒觸發推進器一次
#   回到 shell：release-agent（交給 swe-ommd-ensure.sh 重啟）
# 對象：有 docs/coordination/.ommd-tab-<label> 標記的 tab 的第一個 pane（目前只有 swe-ommd）。由 coordinator-watch.sh 以 keep 常駐。
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
SOCK=${HERDR_SOCKET_PATH:-$HOME/.config/herdr/herdr.sock}
SRC=oh-my-moda:ommd
IDLE_RE='(?m)^(\[[^\]]*\] )?(>|❯) ?(⏵⏵ [^(\n]*\(shift\+tab to cycle\) esc to interrupt [0-9]+ agents)?$'   # 只用於舊版畫面（固定底部區不訂閱）；與 lib-roles.sh ommd_status 的 re 同步（v0.10.0-rc.1 提示改 ❯）
BLOCK_TXT='Allow this action? [y/n]'
IDLE_AFTER=${OMMD_TRIAL_IDLE:-600}

ommd_pane() {   # 第一個有標記的 ommd tab 的第一個 pane
  local tabs panes m l t
  tabs=$(command herdr tab list --workspace $WS); panes=$(command herdr pane list --workspace $WS)
  for m in "$COORD"/.ommd-tab-*; do
    [ -f "$m" ] || continue; l=${m##*/.ommd-tab-}
    t=$(jq -r --arg l "$l" '.result.tabs[]|select(.label==$l)|.tab_id' <<<"$tabs")
    [ -n "$t" ] && { jq -r --arg t "$t" '[.result.panes[]|select(.tab_id==$t)][0].pane_id // empty' <<<"$panes"; return; }
  done
}
report() {   # pane state
  if [ "$2" = none ]; then command herdr pane release-agent "$1" --source $SRC --agent ommd >/dev/null 2>&1
  else command herdr pane report-agent "$1" --source $SRC --agent ommd --state "$2" --message "ommd（oh-my-moda 回報）" >/dev/null 2>&1; fi
  log ommd-report "$1 → $2"
}
wait_event() {   # 等 ommd 變 idle／blocked 或 pane 結束；最多 $2 秒
  local req
  req=$(jq -cn --arg p "$1" --arg re "$IDLE_RE" --arg bt "$BLOCK_TXT" '{id:"ommd-report",method:"events.subscribe",params:{subscriptions:[
    {type:"pane.output_matched",pane_id:$p,source:"visible",match:{type:"regex",value:$re}},
    {type:"pane.output_matched",pane_id:$p,source:"visible",match:{type:"substring",value:$bt}},
    {type:"pane.exited"},{type:"pane.closed"},{type:"tab.closed"}]}}')
  coproc SUB { timeout "$2" socat -t "$2" - UNIX-CONNECT:"$SOCK" 2>/dev/null; }
  local pid=$SUB_PID line
  echo "$req" >&"${SUB[1]}"
  # 第一行是 subscription_started，之後第一個事件就返回
  while IFS= read -r line <&"${SUB[0]}"; do
    jq -e '.event' <<<"$line" >/dev/null 2>&1 && break
    jq -e '.error' <<<"$line" >/dev/null 2>&1 && { log ommd-report "訂閱錯誤：${line:0:200}"; sleep 30; break; }
  done
  kill "$pid" 2>/dev/null; wait "$pid" 2>/dev/null
}

last=""; idle_since=0; fired=0
while :; do
  P=$(ommd_pane)
  [ -n "$P" ] || { sleep 30; continue; }
  st=$(ommd_status "$P")
  if [ "$st" != "$last" ]; then
    report "$P" "$st"; last=$st
    [ "$st" = idle ] && { idle_since=$(date +%s); fired=0; }
  fi
  case "$st" in
    working) command herdr pane read "$P" --source recent --lines 40 2>/dev/null | python3 -I "$ROOT/scripts/py/ommd_screen.py" fixedbar || wait_event "$P" 900; sleep 5 ;;   # 固定底部區：herdr 逐列比對、工作中也有「[名稱] ❯」列 → 不訂閱，每 5 秒重讀；舊版才訂閱，返回後也至少隔 5 秒（不連續重開 socat）
    idle)
      if [ "$fired" = 0 ] && [ $(( $(date +%s) - idle_since )) -ge "$IDLE_AFTER" ]; then
        echo "ommd $P 閒置 $((IDLE_AFTER/60)) 分鐘" > "$COORD/.pump-trigger"; log event "ommd $P 閒置 $((IDLE_AFTER/60)) 分鐘 → 觸發 pump"; fired=1
      fi
      sleep 5 ;;
    blocked) sleep 5 ;;
    *) sleep 15 ;;   # none：回到 shell，等 swe-ommd-ensure.sh 重啟
  esac
done
