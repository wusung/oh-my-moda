**Task ID:** D-413
**PR:** #1166 https://github.com/wusung/oh-my-moda/pull/1166
**分支：** D-413-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796
**Head：** 6b807f599a69e537a39c207cb6de48d66261a04d
**標題：** 叫用技能不再直接執行腳本
**開立：** task_pr.py 2027-01-01 03:22:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-413
**分支:** D-413-swe-20262796
**大量刪除：** 移除直接執行技能腳本的程式與只測這個執行點的既有測試

使用者以 `/<名稱>` 或 `/skill <名稱>` 叫用附 `run.sh` 的技能時，ommd 會直接執行腳本，不經權限判斷、沙箱與 managed 設定。Claude Code 只載入內文。

- 任何來源的技能都不再直接執行腳本。要執行時，由模型以 Bash 執行，或在內文寫內嵌命令；兩者都受權限、沙箱與 managed 設定限制。
- `skills.paths`、外掛與 `/skill load` 的技能改走與 `.claude/skills` 相同的展開流程，所以也能使用內嵌命令。
- 以前會自動執行的技能，叫用時提示一次並給出改寫方式。使用說明的改寫範例有端對端測試。

這是行為變更：靠 `run.sh` 運作的技能需要改寫。

Commit `6b807f599`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-agent `--lib`：1717 項通過（run 53020721705）
- oh-my-moda-cli `d413_`：11 項通過（run 53019133649）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
