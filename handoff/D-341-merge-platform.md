**Task ID:** D-341
**PR:** #1182 https://github.com/wusung/oh-my-moda/pull/1182
**分支：** D-341-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-341-swe-20262788
**Head：** 36a9799750c60b9af2f21d020a96c735f7c04298
**標題：** --continue 依會話結束時所在的目錄挑選
**開立：** task_pr.py 2027-01-01 05:59:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-341
**分支:** D-341-swe-20262788

`--continue` 改為依會話**結束時**所在的目錄挑選，與 Claude Code 一致。

- 停在 worktree 內結束的會話，只有在該 worktree 內執行 `--continue` 才找得到；以前在主工作樹也會找到並切進 worktree。
- 用 `ExitWorktree` 離開後才結束的會話歸回原目錄，包括以 `--worktree` 啟動的會話。會話紀錄無法更新時會顯示警告，不影響離開的結果。
- `--resume <id>` 不受影響。

Commit `36a979975`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-agent `--lib`：1732 項通過（run 53023809564）
- oh-my-moda-cli `d235_`：31 項通過（run 53025556689）
- oh-my-moda-cli `resume`：86 項通過（run 53027903583）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1182 6d6924b0efd4f713f9bf71bddd4bda20c4fa2368（pr_merge.py）
