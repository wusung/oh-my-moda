#!/usr/bin/env bash
# swe-ommd 的第一個 pane 必須跑 ommd（使用者 2026-12-06：「swe-ommd 還是要用 ommd 跑。那個 tab 為的是驗證 ommd 的結果」）。
# 起因：2026-12-06 04:26 ommd 結束回到 shell 後，patrol 只記錄「交 lead 處理」；05:46～05:50 間該 pane 被改跑 moda，之後兩小時 swe-ommd 實際上沒有在驗證 ommd。
# 做法（pump 規則 12b 背景呼叫）：
#   - pane 跑的是 moda／其他 agent：閒置時 /exit 後換回 ommd；工作中先不打斷，通知 lead（下一輪閒置時再換）。
#   - pane 回到 shell（ommd 結束或崩潰）：以 .swe-ommd-session 的 session id 重啟 ommd；30 分鐘內最多自動重啟 3 次，超過就停手通知 lead（避免崩潰迴圈）。
# 最後一行：SWE-OMMD-ENSURE OK|FIXED|WAIT|SKIP <說明>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
ST=$COORD/.swe-ommd-session
exec 8>"$COORD/.swe-ommd-reload.lock"; flock -n 8 || { echo "SWE-OMMD-ENSURE SKIP reload／ensure 正在執行"; exit 0; }
[ -f "$ST" ] || { echo "SWE-OMMD-ENSURE SKIP 沒有 $ST"; exit 0; }
get() { sed -n "s/^$1=//p" "$ST" | head -1; }
t=$(command herdr tab list --workspace $WS | jq -r '.result.tabs[]|select(.label=="swe-ommd")|.tab_id')
[ -n "$t" ] || { echo "SWE-OMMD-ENSURE SKIP 沒有 swe-ommd tab"; exit 0; }
panes=$(command herdr pane list --workspace $WS)
P=$(jq -r --arg t "$t" '[.result.panes[]|select(.tab_id==$t)][0].pane_id' <<<"$panes")   # 第一個 pane＝ommd（監控 pane 是後開的）
a=$(jq -r --arg p "$P" '.result.panes[]|select(.pane_id==$p)|.agent // "null"' <<<"$panes")
# 2026-12-07：pane 改跑 moda 後 herdr 的 .agent 仍停在 ommd（ommd-agent-report.sh 留下的舊回報），實際的 agent 要看 .agent_session.agent（claude＝moda）
sa=$(jq -r --arg p "$P" '.result.panes[]|select(.pane_id==$p)|.agent_session.agent // "null"' <<<"$panes")
[ "$sa" != null ] && [ "$sa" != ommd ] && a=$sa
as=$(jq -r --arg p "$P" '.result.panes[]|select(.pane_id==$p)|.agent_status // "none"' <<<"$panes")
LEAD=${RESIDENT[triage]}   # ommd 缺陷屬擋部署類，交 triage（使用者 2026-12-06）
if [ "$a" != null ] && [ "$a" != ommd ]; then   # ommd＝ommd-agent-report.sh 回報的 ommd，不是 moda
  case "$as" in
    idle|done) command herdr pane send-text "$P" "/exit" >/dev/null; command herdr pane send-keys "$P" enter >/dev/null
               for _ in $(seq 1 20); do [ "$(command herdr pane list --workspace $WS | jq -r --arg p "$P" '.result.panes[]|select(.pane_id==$p)|.agent // "null"')" = null ] && break; sleep 1; done
               log swe-ommd "$P 跑的是 $a（$as），已 /exit，改回 ommd" ;;
    *) f=$COORD/.swe-ommd-ensure-warn
       if [ $(( $(date +%s) - $(stat -c %Y "$f" 2>/dev/null || echo 0) )) -ge 1800 ]; then
         command herdr agent prompt "$LEAD" "推進器（事實核對）：swe-ommd（$P）目前跑的是 $a 而不是 ommd。使用者 2026-12-06：「swe-ommd 還是要用 ommd 跑。那個 tab 為的是驗證 ommd 的結果」。不要在 swe-ommd 跑 moda；它閒置後推進器會自動換回 ommd。要改用 moda 的任務請另開 swe-N。$NS" >/dev/null 2>&1 && touch "$f"
       fi
       echo "SWE-OMMD-ENSURE WAIT $P 跑的是 $a（$as），閒置後再換"; exit 0 ;;
  esac
fi
[ "$(ommd_status "$P")" = none ] || { echo "SWE-OMMD-ENSURE OK $P ommd $(ommd_status "$P")"; exit 0; }
# 回到 shell：限制重啟次數
H=$COORD/.swe-ommd-ensure-restarts; now=$(date +%s)
n=$(awk -v n="$now" 'n-$1<1800' "$H" 2>/dev/null | wc -l)
if [ "$n" -ge 3 ]; then
  f=$COORD/.swe-ommd-ensure-giveup
  [ $(( now - $(stat -c %Y "$f" 2>/dev/null || echo 0) )) -ge 1800 ] && command herdr agent prompt "$LEAD" "推進器（事實核對）：swe-ommd（$P）的 ommd 30 分鐘內自動重啟 3 次仍結束，已停止自動重啟。請查 $P 畫面（herdr pane read $P --source recent-unwrapped --lines 80）判斷 ommd 缺陷並請 PM 登錄 defect；修好後執行 bash $ROOT/scripts/swe-ommd-start.sh <worktree> auto。不要改跑 moda。$NS" >/dev/null 2>&1 && touch "$f"
  log swe-ommd "$P ommd 30 分鐘內已重啟 $n 次，停止自動重啟，交 lead"; echo "SWE-OMMD-ENSURE SKIP 重啟次數已達上限"; exit 0
fi
echo "$now" >> "$H"
S=$(get session); C=$(get cwd); M=$(get perm); TASK=$(get task)
[ -z "$TASK" ] && TASK=$(basename "${C%/oh-my-moda}")   # cwd 可能是 <worktree>/oh-my-moda：去掉子目錄再取 Task ID，確保重啟後的 session task 與 cwd/worktree 一致（swe-ommd task-mismatch 缺陷）
case "$(timeout 10 ommd-moda --help </dev/null 2>&1 | head -200)" in *' --task '*) TA=" --task '$TASK'" ;; *) TA= ;; esac   # D-031：與 start.sh 同；部署中的 ommd 支援 --task 才傳
command herdr pane run "$P" "cd $C && OMD_MAX_ITERATIONS=${OMD_MAX_ITERATIONS:-100} OMMD_TRUST_WORKSPACE=1 ommd-moda --session-id $S $(ommd_perm_flags "$M") --name '$TASK'$TA" >/dev/null   # bash-ok: 與 start.sh/reload.sh 同樣從 cwd 派發 task；--task 依部署 ommd 支援與否附加（D-031）
for _ in $(seq 1 30); do [ "$(ommd_status "$P")" = idle ] && break; sleep 2; done
sed -i "s/^bin=.*/bin=$(jq -r '.hash // ""' "$HOME/.local/state/oh-my-moda/deployed.json")/" "$ST"
log swe-ommd "$P 已以 session $S 重啟 ommd（$(ommd_status "$P")）"
echo "SWE-OMMD-ENSURE FIXED $P ommd $(ommd_status "$P")"
