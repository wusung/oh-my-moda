**Task ID:** D-065
**PR:** #546 https://github.com/wusung/oh-my-moda/pull/546
**分支：** D-065-swe-20262092
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-065-swe-20262092
**Head：** 2925fc8c714e2fa2ac7290984e4db867a71b7c84
**標題：** D-065: -p 不註冊 EnterPlanMode/ExitPlanMode，對齊 Claude Code
**開立：** task_pr.py 2026-12-21 06:03:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
- `-p`（`--print`，`OMMD_NONINTERACTIVE=1`）下不再註冊 EnterPlanMode／ExitPlanMode，對齊 Claude Code 2.1.353 行為
- 模型硬呼叫這兩工具時回 `is_error: true`；`-p` 的 `--permission-mode plan` 維持 plan 不自動退出；互動模式不變
- sa202_interactive_tools.rs：ac202_01 對齊 D-065，互動路徑含 EnterPlanMode/ExitPlanMode，print 路徑不含（SA-203 ac203-02f/2g 對齊；SA-202 AC-202-01 一致性斷言改為分別驗證兩路徑）
- `cargo check --workspace --tests` 通過；`sa202_interactive_tools::ac202_01_interactive_and_print_print_same_tools_line` 測試通過
- Task ID: D-065；改 agent.rs、SA-203.sh、sa202_interactive_tools.rs

**已合入：** PR #546 2bcacddf08222abe69eb72ed67ae7afff452a7cf（pr_merge.py）
