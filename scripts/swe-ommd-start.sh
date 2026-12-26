#!/usr/bin/env bash
# 常駐的 ommd swe（tab 固定 swe-ommd）：開 tab，或在既有 tab 換到新任務的 worktree 重啟 ommd。
# 使用者 2026-12-05：「第1個 swe 用 ommd 跑」→「改為固定一個 swe-ommd，其他2個還是保持」——swe-ommd 常駐、不佔 swe 名額（moda 的 swe-N 上限見 lib-roles.sh CAP，2026-12-12 改 1、同日改 2、改回 1，2026-12-13 再改 2（使用者：「把 swe 改為2個。以免遇到類似問題」：單一 swe 卡住占滿名額））。
# 用法（lead 執行；worktree 須已依 skill reference/roles.md swe-ommd 節從 main 建好）：
#   bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-start.sh <worktree 絕對路徑> <user|auto>
#   tab 名稱固定為 swe-ommd（使用者 2026-12-05：「把這個tab 取名為 swe-ommd」）；正式任務（使用者 2026-12-27）交接單 <TaskID>-swe-<n>.md、worktree／分支 <TaskID>-swe-<n>（可開 task PR）；試跑一律 <TaskID>-swe-ommd。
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
# 必須是從 main 開的任務 worktree（2026-12-07 前為 develop）（使用者 2026-12-05：「swe-ommd 要開新的 WT 工作，而不是在 main 直接開工」）
WT=$(realpath "$WT")
[[ "$WT" =~ ^"$ROOT-wt/"[^/]+-swe-(ommd|[0-9]+)$ ]] || { echo "SWE-OMMD SKIP worktree 必須是 $ROOT-wt/<TaskID>-swe-<n>（正式任務）或 <TaskID>-swe-ommd（試跑）（先 git -C $ROOT worktree add -b <TaskID>-swe-ommd $ROOT-wt/<TaskID>-swe-ommd main）"; exit 2; }
br=$(git -C "$WT" branch --show-current 2>/dev/null)
[ "$br" = "$(basename "$WT")" ] || { echo "SWE-OMMD SKIP $WT 的分支是「${br:-非 git worktree}」，應為 $(basename "$WT")"; exit 2; }
cwd=$WT; [ -d "$WT/oh-my-moda" ] && cwd=$WT/oh-my-moda
# session 的 task 取 cwd 所在 worktree 根目錄名（去掉可能的 /oh-my-moda 子目錄），確保 task 與 cwd/worktree 的 Task ID 一致（swe-ommd task-mismatch 缺陷）
task=$(basename "${cwd%/oh-my-moda}")
tab=$(command herdr tab list --workspace $WS | jq -r --arg l "$L" '.result.tabs[]|select(.label==$l)|.tab_id')
if [ -n "$tab" ]; then
  pane=$(command herdr pane list --workspace $WS | jq -r --arg t "$tab" '[.result.panes[]|select(.tab_id==$t)][0].pane_id')   # 第一個 pane＝ommd（監控 pane 是後開的）
  case "$(ommd_status "$pane")" in
    idle) command herdr pane send-text "$pane" "/exit" >/dev/null; command herdr pane send-keys "$pane" enter >/dev/null; sleep 3 ;;
    none) ;;
    *) echo "SWE-OMMD SKIP swe-ommd 的 ommd 正在工作（$(ommd_status "$pane")），等它閒置再換任務"; exit 1 ;;
  esac
else
  pane=$(command herdr tab create --workspace $WS --label "$L" --cwd "$cwd" --no-focus | jq -r .result.root_pane.pane_id)
  [ -n "$pane" ] && [ "$pane" != null ] || { echo "SWE-OMMD SKIP 建立 tab 失敗"; exit 1; }
fi
touch "$COORD/.ommd-tab-$L"
# 每個任務一個固定 session id，換版時 swe-ommd-reload.sh 以同一個 id 還原對話（不用 --name：具名 session 共用固定 UUID，見 handoff/ISSUE-4-session-resume-defect.md）
SID=$(cat /proc/sys/kernel/random/uuid)
printf 'session=%s\ncwd=%s\nperm=%s\nbin=%s\ntask=%s\n' "$SID" "$cwd" "$PERM" "$(jq -r '.hash // ""' "$HOME/.local/state/oh-my-moda/deployed.json")" "$task" > "$COORD/.swe-ommd-session"   # bash-ok: 讀取 deployed.json 部署 hash 寫入 session bin 欄（swe-ommd 常駐腳本既有慣例；與 scripts/release-status.sh 第 12 行同樣模式）
case "$(timeout 10 ommd-moda --help </dev/null 2>&1 | head -200)" in *' --task '*) TA=" --task \"$task\"" ;; *) TA= ;; esac   # D-031：部署中的 ommd 支援 --task（D-030，v0.9.0 起）才傳，否則 ommd 啟動即報 unexpected argument
command herdr pane run "$pane" "cd $cwd && $OMMD_LIVE_ENV ommd-moda --session-id $SID $(ommd_perm_flags "$PERM") --name \"$task\"$TA" >/dev/null
for _ in $(seq 1 20); do [ "$(ommd_status "$pane")" = idle ] && break; sleep 2; done
log swe-ommd "start $L $pane cwd=$cwd perm=$PERM（$(ommd_status "$pane")）"
echo "SWE-OMMD STARTED $pane（$L，cwd $cwd，session $SID，$(ommd_perm_flags "$PERM")，狀態 $(ommd_status "$pane")）"
