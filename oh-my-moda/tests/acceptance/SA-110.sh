#!/usr/bin/env bash
# 驗收腳本 SA-110（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-091-goal.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# /goal 是僅在互動 TTY 會話中處理的斜線命令（見 interactive.rs handle_input_line / goal_loop.rs），
# 需要即時模型回應與互動迴圈；沙盒以非互動、stdin 非終端執行，且守護禁止 script/ttys，
# 故全部條件無法以黑箱實測，僅在驗收檔以原始碼證據說明。

# AC-091-01：/goal <條件> 立即開始回合；達成後 transcript 出現 achieved、狀態列 goal 消失。
skip 1 "/goal 僅在互動 TTY 會話處理，沙盒非互動無法實測；原始碼：crates/oh-my-moda-cli/src/interactive/goal_command.rs、goal_loop.rs"

# AC-091-02：不可能條件 → 評估器回 Impossible，goal 清除並記錄 failed＋理由。
skip 2 "同上，需互動模型評估迴圈"

# AC-091-03：/goal 無參數顯示條件／時長／回合數／token／最近理由；/goal clear 後顯示 No goal set。
skip 3 "同上，需互動 TTY 與 live agent"

# AC-091-04：連續 Not-yet-met 且無 tool use 多回合 → 停止迴圈印警告，goal 仍 active。
skip 4 "同上"

# AC-091-05：背景 subagent >30 分鐘 → check-in 列出運行中任務；第 4 次不再觸發。
skip 5 "同上，需長時間背景工作與模型"

# AC-091-06：--resume 恢復含 active goal session → goal 仍 active、計時歸零。
skip 6 "同上，需 session 持久化與 resume"

# AC-091-07：disableAllHooks: true → /goal 回報不可用且不送評估請求。
skip 7 "同上，需 hooks gate 與互動會話"

# AC-091-08：CLAUDE_CODE_GOAL_CHECKIN_MINUTES=0 → 無 check-in、無自動重試。
skip 8 "同上，需互動會話與錯誤分類"

# AC-091-09：auth 失敗（自管憑證）→ goal 自動清除且訊息含 Goal cleared after an unrecoverable error。
skip 9 "同上，需 auth 情境與模型"

exit $fail
