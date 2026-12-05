#!/usr/bin/env bash
# 開一個用 ommd（不是 moda）執行的 swe tab（label 固定 swe-ommd）。
# 使用者 2026-12-05：「第1個 swe 用 ommd 跑，後面的還是用原本的跑」——只有第一個新 swe 用 ommd，之後的 swe 照舊用 moda。
# 用法（lead 執行；worktree 須已依 AGENTS.md 從 develop 建好）：
#   bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-start.sh <worktree 絕對路徑> <user|auto>
#   tab 名稱固定為 swe-ommd（使用者 2026-12-05：「把這個tab 取名為 swe-ommd」）；交接單命名 <TaskID>-swe-ommd.md，worktree／分支 <TaskID>-swe-ommd。
#   第二個參數＝ommd 權限模式，由 lead 決定（auto＝全部自動核准，ommd 無路徑隔離；user＝每次工具呼叫要人按 y，無人值守會卡住）。
# 之後派工照常寫交接單；送訊息給這個 tab 時 herdr 認不得 ommd，lead 要用：
#   herdr pane send-text <pane> "請執行 <交接單絕對路徑>" && herdr pane send-keys <pane> enter
# 推進器／巡邏以標記檔 docs/coordination/.ommd-tab-swe-ommd 辨識此 tab（畫面判斷 idle／working），自動改用 send-text。
# 最後一行：SWE-OMMD STARTED <pane> | SWE-OMMD SKIP <原因>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
L=swe-ommd; WT=${1:-}; PERM=${2:-}
[ -d "$WT" ] && [[ "$PERM" =~ ^(user|auto)$ ]] \
  || { echo "SWE-OMMD SKIP 用法：$0 <worktree 絕對路徑> <user|auto>"; exit 2; }
FIRST=$COORD/.ommd-swe-first
[ -f "$FIRST" ] && { echo "SWE-OMMD SKIP 已有第一個 ommd swe（$(cat "$FIRST")）；後續 swe 照舊用 moda"; exit 0; }
command herdr tab list --workspace $WS | jq -e --arg l "$L" '.result.tabs[]|select(.label==$l)' >/dev/null && { echo "SWE-OMMD SKIP tab $L 已存在"; exit 1; }
cwd=$WT; [ -d "$WT/oh-my-moda" ] && cwd=$WT/oh-my-moda
pane=$(command herdr tab create --workspace $WS --label "$L" --cwd "$cwd" --no-focus | jq -r .result.root_pane.pane_id)
[ -n "$pane" ] && [ "$pane" != null ] || { echo "SWE-OMMD SKIP 建立 tab 失敗"; exit 1; }
touch "$COORD/.ommd-tab-$L"; echo "$L $pane $(date '+%F %T') $WT perm=$PERM" > "$FIRST"
command herdr pane run "$pane" "OMD_MAX_ITERATIONS=${OMD_MAX_ITERATIONS:-100} ommd-moda --name $L --permission-prompts $PERM" >/dev/null
for _ in $(seq 1 20); do [ "$(ommd_status "$pane")" = idle ] && break; sleep 2; done
log swe-ommd "start $L $pane cwd=$cwd perm=$PERM（$(ommd_status "$pane")）"
echo "SWE-OMMD STARTED $pane（$L，cwd $cwd，--permission-prompts $PERM，狀態 $(ommd_status "$pane")）"
