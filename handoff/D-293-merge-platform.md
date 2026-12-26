**Task ID:** D-293
**PR:** #849 https://github.com/wusung/oh-my-moda/pull/849
**分支：** D-293-swe-20262469
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-293-swe-20262469
**Head：** cb2bbb163fbc48847fe9b14bd25183d989ca78ba
**標題：** D-293: 子代理遞迴深度上限
**開立：** task_pr.py 2026-12-26 13:32:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-293：子代理遞迴深度上限

- 修正前：stub 連續遞迴 `Agent` 以 SIGABRT（exit 134）中止（測試 `d293_agent_depth_limit`）。
- 修正：`tool/agent/depth.rs` task-local 深度，`invoke()` 達 `MAX_NESTED_DEPTH=2` 回工具錯誤，不 spawn。
- 上限實測（debug、預設 2 MB 堆疊）：上限 3 在 1.5 MB overflow；上限 2 在 1.5 MB 通過、1 MB overflow。採 2。
- 驗證：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` EXIT=0，無 FAILED。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #849 357ebd82991acaa82c4d10e43458ae619f11c9ff（pr_merge.py）
