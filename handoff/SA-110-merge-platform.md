**Task ID:** SA-110
**PR:** #365 https://github.com/wusung/oh-my-moda/pull/365
**分支：** SA-110-swe-20261789
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-110-swe-20261789
**Head：** e286afb40414c4fad965cfe3f661eda9e4fe4672
**標題：** SA-110 goal command (REQ-091)
**開立：** task_pr.py 2026-12-19 10:28:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-110
分支: SA-110-swe-20261789
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-110-swe-20261789
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-110-swe-20261789.md

## 本次修正與原因
實作 `/goal <條件>` 完成條件迴命（REQ-091），對標 Claude Code `/goal` 行為：

- agent/goal 網域模組：set_goal / evaluate / resolve_goal / drop_goal；評估器模型選擇（OMMD_DEFAULT_HAIKU_Model，session provider 切換）；錯誤分類（unrecoverable → 清除 goal、pause → 暫停保留、transient → 自動重試上限 3 次）；卡死保護（連續 3 回合無 tool use → 停止迴圈、印警告、goal 保留）；背景工作 check-in 排程（30m→1h→2h→2h，最多 3 次主動 check-in）；CLAUDE_CODE_GOAL_CHECKIN_MINUTES=0 停用 check-in 與自動重試；評估 token（輸入＋輸出）單獨計量。
- CLI 介面層：goal_command（/goal 設定／顯示／清除，別名 stop/off/reset/none/cancel；底部狀態列 `◎ /goal active`；/clear 連帶清除）；goal_loop（每回合結束評估、Not yet met 時以理由為指引自動開下一回合、Met/Impossible 結束、背景工作跳過並送 check-in、錯誤分類後清除/暫停/重試）；repl_bottom_prompt 顯示目標狀態。
- config hooks_gate：disableAllHooks: true 或 managed settings allowManagedHooksOnly 時 `/goal` 不可用且不送評估請求（FR-091-13 / AC-091-07）。
- interactive.rs：/goal 與 /clear 直接在 live agent 處理（目標隨 session 持久化）；每回合結果經 goal_loop 評估並自動續行。

改動檔（主 commit e286afb40）：
- crates/oh-my-moda-agent/src/goal.rs（新增 checkin/errors/evaluator/stall 子模組與 GoalState 擴充欄位）
- crates/oh-my-moda-agent/src/goal/checkin.rs + tests
- crates/oh-my-moda-agent/src/goal/errors.rs + tests
- crates/oh-my-moda-agent/src/goal/evaluator.rs
- crates/oh-my-moda-agent/src/goal/stall.rs + tests
- crates/oh-my-moda-cli/src/interactive/goal_command.rs
- crates/oh-my-moda-cli/src/interactive/goal_loop.rs（新）
- crates/oh-my-moda-cli/src/interactive.rs（接線 /goal、/clear、goal_loop）
- crates/oh-my-moda-config/src/hooks_gate.rs + tests
- crates/oh-my-moda-config/src/settings.rs / lib.rs（hooks_gate 引用）

## git log --oneline main..HEAD
e286afb40 SA-110: /goal 補齊自動回合迴圈、卡死保護、錯誤分類、check-in 與 hooks 閘（REQ-091）

## 驗收條件（REQ-091 AC）
- AC-091-01：/goal 設定條件後立即開始回合；達成後 transcript 記錄 achieved、狀態列 goal 消失。
- AC-091-02：不可能條件→評估器回 Impossible、goal 清除並記錄 failed＋理由。
- AC-091-03：/goal 顯示條件／時長／回合數／token／最近理由；/goal clear 後顯示 No goal set。
- AC-091-04：連續 Not-yet-met 且無 tool use 多回合→停止迴圈並印警告，goal 仍 active。
- AC-091-05：背景工作等待 ≥30 分鐘收到 check-in（列出運行中任務）；第 4 次主動 check-in 不再觸發。
- AC-091-06：--resume 恢復含 active goal 的 session→goal 仍 active、計時歸零。
- AC-091-07：disableAllHooks: true → /goal 回報不可用且不送評估請求。
- AC-091-08：CLAUDE_CODE_GOAL_CHECKIN_MINUTES=0→無 check-in、無自動重試。
- AC-091-09：auth 失敗（自管憑證）→goal 自動清除且訊息含 Goal cleared after an unrecoverable error。

本機驗證：
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：全部通過
- scripts/py/module_lint.py：MODULE-LINT OK 294（無違規）

不合併、不直接執行 gh，交由推進器開 review tab 審查、CI/merge-guard 通過後以 pr-merge.sh 合併。
