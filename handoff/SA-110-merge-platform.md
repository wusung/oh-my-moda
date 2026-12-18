**Task ID:** SA-110
**PR:** #337 https://github.com/wusung/oh-my-moda/pull/337
**分支：** SA-110-swe-20261735
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-110-swe-20261735
**Head：** 1e2123f4838405cbdc24167b1bbae1a0bd941e62
**標題：** SA-110: 實作 /goal 完成條件迴圈 (REQ-091)
**開立：** task_pr.py 2026-12-18 22:00:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-110: 實作 /goal 完成條件迴圈 (REQ-091)

新增 agent/src/goal.rs 純模組，實作 GoalState 與
set_goal/resolve_goal/drop_goal/evaluate，於每回合 assistant
回應後以 session model 評估完成條件，支援 Met / Impossible /
NotYetMet 三態。Agent 持有 Option<GoalState> 欄位；interactive.rs
直接操作 live Agent 的 /goal 顯示/設定/清除，並將底部狀態列
顯示 ◎ /goal active；slash_commands.rs help 加入 /goal 說明。

cargo check --workspace --tests EXIT=0；cargo test --workspace --no-fail-fast
goal::tests 9/9 通過（d018_input_echo 與 sa201_paste_collapse 為平行
TTY 測試間歇失敗，非本次變更，單獨 pass）。

Co-Authored-By: Claude Code <noreply@anthropic.com>
