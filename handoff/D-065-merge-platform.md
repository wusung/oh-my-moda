**Task ID:** D-065
**PR:** #546 https://github.com/wusung/oh-my-moda/pull/546
**分支：** D-065-swe-20262092
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-065-swe-20262092
**Head：** 666f092761a284e4cdf03ff3dc7eaf25d666efb6
**標題：** D-065: -p 不註冊 EnterPlanMode/ExitPlanMode，對齊 Claude Code
**開立：** task_pr.py 2026-12-21 04:38:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
- `-p`（`--print`，`OMMD_NONINTERACTIVE=1`）下不再註冊 EnterPlanMode／ExitPlanMode，對齊 Claude Code 2.1.353 行為
- 模型硬呼叫這兩工具時回 `is_error: true`；`-p` 的 `--permission-mode plan` 維持 plan 不自動退出；互動模式不變
- `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 全部綠（0 失敗）
- Task ID: D-065；僅改 agent.rs 與 SA-203.sh
