#!/usr/bin/env bash
# 權限模式守衛（使用者 2026-12-05：「發現任何 tab 不在 bypass 模式就自動重啟恢復」）。
# moda 角色若被切到 auto mode，分類器需要 Claude 模型，moda 沒有 → 每次呼叫都失敗（「There's an issue with the selected model」）；
# 該 session 的 Shift+Tab 選單已無 bypass，只能以 restart-tabs.sh（--resume 保留對話）重啟，moda 啟動時預設 bypass。
# 有背景工作（背景 shell／task）時不重啟、不起算冷卻：/exit 會停掉它們。
# 只處理 idle/done 的 pane（不打斷工作）；同一 label 30 分鐘內只重啟一次，重覆發生只記 log。
# 用法：bypass-guard.sh <label> <pane>。由 event-watch.sh（herdr idle／done 事件，即時）與 patrol.sh（每 600 秒備援）呼叫。
# exit 0＝已處理（重啟或冷卻中），1＝不需處理。
set -u
. "$(dirname "$0")/lib-roles.sh"
label=$1 pane=$2
case "$label" in swe-ommd) exit 1 ;; lead|architect|pm|sa|triage|platform|swe-*|rel-*|qa) ;; *) exit 1 ;; esac   # swe-ommd 跑 ommd，不適用 moda 權限模式
case "$(status_of "$pane")" in idle|done) ;; *) exit 1 ;; esac
exec 9>"$COORD/.bypass-guard-$label.lock"; flock -n 9 || exit 0   # 同一 tab 同時只跑一個
mode=$(herdr agent read "$pane" --source visible --lines 4 2>/dev/null | grep -oE '(bypass permissions|auto mode|manual mode|accept edits|plan mode) on' | tail -1)
[ -z "$mode" ] && exit 1                       # 讀不到狀態列（對話框等）：不判斷
[ "$mode" = "bypass permissions on" ] && exit 1
f=$COORD/.bypass-restart-$label; now=$(date +%s); last=$(stat -c %Y "$f" 2>/dev/null || echo 0)
if [ $(( now - last )) -lt 1800 ]; then log bypass "$label $pane 仍為「$mode」（30 分鐘內已重啟過，冷卻中，需人工查原因）"; exit 0; fi
why=$(python3 -I "$(dirname "$0")/py/swe_close.py" idle-check "$pane") || { log bypass "$label $pane 權限模式「$mode」，有背景工作（$why）→ 暫不重啟"; exit 0; }   # 不起算冷卻，下次閒置再試
touch "$f"
log bypass "$label $pane 權限模式「$mode」→ 開始重啟（送 /exit）"
err=0
herdr agent read "$pane" --source recent-unwrapped --lines 40 2>/dev/null | grep -q "issue with the selected model" && err=1
out=$(WAIT=30 bash "$(dirname "$0")/restart-tabs.sh" "$label" 2>&1 | tail -1)
log bypass "$label $pane 權限模式「$mode」→ 重啟恢復 bypass：$out"
if [[ "$out" == OK* ]] && [ "$err" = 1 ]; then
  herdr agent prompt "$pane" "剛才權限模式被切到「$mode」（需要 Claude 分類器，moda 沒有），模型呼叫失敗；watchdog 已重啟並恢復 bypass permissions，對話保留。請從中斷前的步驟繼續原任務。" >/dev/null 2>&1 \
    && log bypass "$label $pane 中斷前有模型錯誤 → 提示繼續原任務"
fi
exit 0
