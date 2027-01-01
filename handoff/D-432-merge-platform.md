**Task ID:** D-432
**PR:** #1170 https://github.com/wusung/oh-my-moda/pull/1170
**分支：** D-432-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-432-swe-20262775
**Head：** 1796fa4d07343b5b5c3b645d02fc155c30abe785
**標題：** 沒有遠端時從目前 HEAD 建立 worktree
**開立：** task_pr.py 2027-01-01 11:52:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-432
**分支:** D-432-swe-20262775

`worktree.baseRef` 為 `fresh`（預設）而專案沒有遠端時，`EnterWorktree` 改從目前的 HEAD 建立 worktree，與 Claude Code 相同。

- 以前會改用本機的 `main` 或 `master`，新的 worktree 裡看不到目前功能分支上的 commit。
- 有遠端時不變：依序取 `origin/HEAD` 所指、`origin/main`、`origin/master`。
- `/code-review` 的預設比較基準不變。

既有的 `d152_` 測試補上遠端主分支後斷言不變，另加沒有遠端的案例。

Commit `1796fa4d0`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-agent `--lib`：1745 項通過（run 53083741775）
- oh-my-moda-cli `d432_`：1 項通過（run 53084077479）
- oh-my-moda-cli `d152_`：13 項通過（run 53084418897）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
