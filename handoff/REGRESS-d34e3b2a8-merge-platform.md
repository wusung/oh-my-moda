**Task ID:** REGRESS-d34e3b2a8
**PR:** #819 https://github.com/wusung/oh-my-moda/pull/819
**分支：** REGRESS-d34e3b2a8-rel-swe-20262443
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-d34e3b2a8-rel-swe-20262443
**Head：** 83faaa5c7d9ef16b9da3e07c9292635660030be0
**標題：** accept-program 受理時間改毫秒精度，同秒排序確定（SA-117 2b）
**開立：** task_pr.py 2026-12-25 19:32:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
REGRESS-d34e3b2a8 驗收回歸 SA-117 2b 根因修正。

- 根因：`commands/accept_program.rs` 的 `now_utc()` 為秒精度，同一秒內受理的兩個程式排序依檔案順序（非確定性）。
- 修正：改為毫秒精度（`%.3fZ`）；`tests.rs` 新增 `list_orders_same_second_acceptances_by_time`。
- 驗證：`cargo test -p oh-my-moda-cli --bins` 367 passed。

大量刪除：否

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #819 a72de298b1b9d443056c277410530cadb94aca79（pr_merge.py）
