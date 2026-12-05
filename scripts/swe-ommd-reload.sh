#!/usr/bin/env bash
# 新版 ommd 部署後，讓常駐的 swe-ommd 換上新版並還原 session（使用者 2026-12-05：
# 「release 新版本時，直接幫 swe-ommd 換上使用新版本並還原 session。如果有正在跑的 job，等完工，立即停下來換上新的版本繼續工作」）。
# 做法：deployed.json 的部署 hash ≠ swe-ommd 啟動時的 hash →
#   ommd 正在工作就每 5 秒看一次，回到輸入提示（該輪完工）立即 /exit →
#   以同一個 --session-id、同一個 cwd／權限模式重新啟動（還原對話）→ 任務未交合併單時提示「從中斷前的步驟繼續」。
# 狀態檔 $COORD/.swe-ommd-session：session=<uuid> cwd=<dir> perm=<user|auto> bin=<部署 hash>（由 swe-ommd-start.sh 寫入）。
# 呼叫：deploy-ommd.sh 部署 PASS 後（背景）；pump 規則 12（備援）。同一時間只跑一個。
# 最後一行：SWE-OMMD-RELOAD DONE|SKIP <原因>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
ST=$COORD/.swe-ommd-session
exec 8>"$COORD/.swe-ommd-reload.lock"; flock -n 8 || { echo "SWE-OMMD-RELOAD SKIP 已有一個在等待／執行"; exit 0; }
[ -f "$ST" ] || { echo "SWE-OMMD-RELOAD SKIP 沒有 $ST"; exit 0; }
get() { sed -n "s/^$1=//p" "$ST" | head -1; }
new=$(jq -r '.hash // empty' "$HOME/.local/state/oh-my-moda/deployed.json" 2>/dev/null)
[ -n "$new" ] && [ "$new" != "$(get bin)" ] || { echo "SWE-OMMD-RELOAD SKIP 已是部署版 ${new:-?}"; exit 0; }
pane_now() { local t; t=$(command herdr tab list --workspace $WS | jq -r '.result.tabs[]|select(.label=="swe-ommd")|.tab_id')
  [ -n "$t" ] && command herdr pane list --workspace $WS | jq -r --arg t "$t" '[.result.panes[]|select(.tab_id==$t)][0].pane_id'; }
P=$(pane_now); [ -n "$P" ] && [ "$P" != null ] || { echo "SWE-OMMD-RELOAD SKIP 沒有 swe-ommd tab"; exit 0; }
log swe-ommd "reload 待執行：$(get bin) → $new（$P 目前 $(ommd_status "$P")）"
# 等該輪完工（回到輸入提示）；blocked（等人按 y）也一直等，不代答
while :; do
  case "$(ommd_status "$P")" in idle|none) break ;; esac
  sleep 5; P=$(pane_now); [ -n "$P" ] && [ "$P" != null ] || { echo "SWE-OMMD-RELOAD SKIP swe-ommd tab 已關"; exit 0; }
done
if [ "$(ommd_status "$P")" = idle ]; then
  command herdr pane send-text "$P" "/exit" >/dev/null; command herdr pane send-keys "$P" enter >/dev/null
  for _ in $(seq 1 15); do [ "$(ommd_status "$P")" = none ] && break; sleep 1; done
fi
[ "$(ommd_status "$P")" = none ] || { log swe-ommd "reload 失敗：$P /exit 後未回到 shell"; echo "SWE-OMMD-RELOAD SKIP /exit 後未回到 shell"; exit 1; }
S=$(get session); C=$(get cwd); M=$(get perm)
command herdr pane run "$P" "cd $C && OMD_MAX_ITERATIONS=${OMD_MAX_ITERATIONS:-100} ommd-moda --session-id $S --permission-prompts $M" >/dev/null
for _ in $(seq 1 30); do [ "$(ommd_status "$P")" = idle ] && break; sleep 2; done
[ "$(ommd_status "$P")" = idle ] || { log swe-ommd "reload：$P 重啟後未就緒（$(ommd_status "$P")）"; echo "SWE-OMMD-RELOAD SKIP 重啟後未就緒"; exit 1; }
sed -i "s/^bin=.*/bin=$new/" "$ST"
IFS=$'\t' read -r stage id _ <<<"$(swe_facts swe-ommd)"
case "$stage" in
  dev|fix|handoff|start) command herdr pane send-text "$P" "已換上新版 ommd（部署 $new），session 已還原。請從中斷前的步驟繼續原任務 $id（交接單 $HANDOFF_DIR/$id-swe-ommd.md）。" >/dev/null
                         command herdr pane send-keys "$P" enter >/dev/null; note="，已提示繼續 $id（$stage）" ;;
  *) note="（$id：$stage，不需繼續）" ;;
esac
log swe-ommd "reload 完成：$P 換上 $new，session $S 已還原$note"
echo "SWE-OMMD-RELOAD DONE $P → $new session $S$note"
