#!/usr/bin/env bash
# 事件觸發來源（2026-12-05 使用者：「watchdog 改成 event trigger，先用 herdr 的作法」）。
# 不自己推任何人：只把「可能有下一步」的事件寫成 $COORD/.pump-trigger 的時間戳，由 coordinator-watch.sh 的
# pump runner 去抖動後執行 pump.sh（事實核對才決定推誰）。
#   herdr  ：events.subscribe（socket）——各角色 pane 的 agent 狀態變成 idle／done／blocked、tab 新增／關閉、pane 結束
#   git/檔案：inotify——release/*、任務分支（<TaskID>-…）、批次分支（batch-…）移動，handoff/*.md 新增或改寫（不看 main）
# 用法：event-watch.sh herdr | event-watch.sh files（由 coordinator-watch.sh 以 keep 常駐，斷線即重啟）
set -u
. "$(dirname "$0")/lib-roles.sh"
TRIG=$COORD/.pump-trigger
SELF=${HERDR_PANE_ID:-wD:p12}
trigger() { echo "$*" > "$TRIG"; log event "$*"; }   # 內容＝最後一個事件，runner 記錄用
# 權限模式守衛（即時）：agent 轉 idle/done 時檢查是否仍在 bypass 模式，背景執行不擋事件迴圈（patrol.sh 每 600 秒備援）
guard_bypass() {
  local tab lbl
  tab=$(herdr pane list --workspace $WS | jq -r --arg p "$1" '.result.panes[]|select(.pane_id==$p)|.tab_id')
  lbl=$(herdr tab list --workspace $WS | jq -r --arg t "$tab" '.result.tabs[]|select(.tab_id==$t)|.label')
  [ -n "$lbl" ] && { setsid bash "$(dirname "$0")/bypass-guard.sh" "$lbl" "$1" >/dev/null 2>&1 & }
}

herdr_events() {
  local sock=${HERDR_SOCKET_PATH:-$HOME/.config/herdr/herdr.sock} subs panes req line ev st p soc_pid soc_in soc_out
  # 訂閱 wD 內所有 pane 的 agent 狀態（不含 coordinator 與 watchdog 本身）；pane 增減時重新連線以更新訂閱
  panes=$(herdr pane list --workspace $WS | jq -r --arg self "$SELF" '.result.panes[]|select(.pane_id!=$self and .pane_id!="wD:p12")|.pane_id')
  subs=$(jq -Rn --arg p "$panes" '[ {type:"tab.created"},{type:"tab.closed"},{type:"pane.exited"},{type:"pane.agent_detected"} ]
          + ([$p|split("\n")[]|select(length>0)|{type:"pane.agent_status_changed",pane_id:.}])')
  req=$(jq -cn --argjson s "$subs" '{id:"event-watch",method:"events.subscribe",params:{subscriptions:$s}}')
  log event "herdr 訂閱 $(jq length <<<"$subs") 項（$(wc -w <<<"$panes") 個 pane）"
  coproc SOC { socat - UNIX-CONNECT:"$sock"; }
  # socat 一結束 bash 就清掉 SOC／SOC_PID（set -u 下再引用即 unbound variable、exit 1；2026-12-12）：立即存本地變數，之後一律用它，且容忍已結束
  soc_pid=${SOC_PID:-} soc_in=${SOC[0]:-} soc_out=${SOC[1]:-}
  [ -n "$soc_in" ] && [ -n "$soc_out" ] || { log event "herdr socat 已結束（訂閱前），重連"; kill "${soc_pid:-}" 2>/dev/null; wait 2>/dev/null; return 0; }
  # 不可用子 shell 寫：bash 不把 coproc 的 fd 交給子 shell，寫入必失敗（#69 回歸，2026-12-12）。改在本 shell 寫、寫入期間忽略 SIGPIPE（socat 已結束時 echo 只回錯誤、不中止本腳本）
  trap '' PIPE
  if ! { echo "$req" >&"$soc_out"; } 2>/dev/null; then   # 大括號群組（非子 shell，拿得到 coproc fd）；分開寫 2>/dev/null 避免 SC2261
    trap - PIPE; log event "herdr 訂閱寫入失敗（socat 已結束），重連"; kill "${soc_pid:-}" 2>/dev/null; wait 2>/dev/null; return 0
  fi
  trap - PIPE
  while IFS= read -r line <&"$soc_in"; do
    ev=$(jq -r '.event // empty' <<<"$line" 2>/dev/null); ev=${ev//./_}   # herdr 事件名有 pane.agent_status_changed 與 tab_created 兩種寫法，統一成底線
    case "$ev" in
      pane_agent_status_changed)
        st=$(jq -r '.data.agent_status // empty' <<<"$line")
        p=$(jq -r '.data.pane_id' <<<"$line")
        case "$st" in idle|done|blocked) trigger "herdr $p → $st" ;; esac
        case "$st" in idle|done) guard_bypass "$p" ;; esac ;;
      tab_created|tab_closed|pane_exited|pane_agent_detected)
        trigger "herdr $ev $(jq -r '.data.tab.label // .data.tab_id // .data.pane_id // ""' <<<"$line")"
        kill "${soc_pid:-}" 2>/dev/null; break ;;   # pane 組成改變：重連以更新訂閱
      "") jq -e '.error' <<<"$line" >/dev/null 2>&1 && { log event "herdr 錯誤：$line"; break; } ;;
    esac
  done
  kill "${soc_pid:-}" 2>/dev/null; wait 2>/dev/null
}

file_events() {
  command -v inotifywait >/dev/null || { log event "inotifywait 未安裝，git／檔案事件停用"; sleep 3600; return; }
  {
  # 監看 .git 根目錄（非遞迴）以涵蓋 packed-refs 的建立／改寫；refs/heads 遞迴（分支名含 / 時是子目錄）
  inotifywait -m -q -e close_write,moved_to,create,delete --format '%w%f' "$ROOT/.git" "$HANDOFF_DIR" 2>/dev/null &
  inotifywait -m -q -r -e close_write,moved_to,create,delete --format '%w%f' "$ROOT/.git/refs/heads" 2>/dev/null &
  wait
  } |
  while IFS= read -r f; do
    case "$f" in
      *.lock) ;;
      # 只看 release／任務／批次分支（使用者 2026-12-05；2026-12-07 develop 退役改看 release/*）。main 每次 commit 都會動，不觸發；
      # main 上的報告（docs/batches、acceptance、bootstrap）由寫入者轉為 idle 的 herdr 事件帶動推進器。
      "$ROOT"/.git/refs/heads/release/*|"$ROOT"/.git/refs/heads/batch-*) trigger "git $(sed "s#$ROOT/.git/##" <<<"$f")" ;;
      "$ROOT"/.git/refs/heads/*) [[ "${f#$ROOT/.git/refs/heads/}" =~ ^[A-Z]+-[0-9]+[a-z]?- ]] && trigger "git $(sed "s#$ROOT/.git/##" <<<"$f")" ;;
      "$HANDOFF_DIR"/*.md) trigger "handoff $(basename "$f")" ;;
      *) ;;   # .git 下其他檔案（index、HEAD 等）不觸發
    esac
  done
}

case "${1:-}" in
  herdr) while :; do herdr_events; sleep 1; done ;;   # 重連只隔 1 秒，避免 pane 組成改變時漏事件
  files) file_events ;;
  *) echo "用法：$0 herdr|files" >&2; exit 2 ;;
esac
