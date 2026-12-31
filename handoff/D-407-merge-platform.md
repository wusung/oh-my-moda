**Task ID:** D-407
**PR:** #1154 https://github.com/wusung/oh-my-moda/pull/1154
**分支：** D-407-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-407-swe-20262792
**Head：** 11df748b2d97bb3680429c7c9b5f8511cb9531f3
**標題：** 技能布林欄位接受 yes、on、1
**開立：** task_pr.py 2027-01-01 02:47:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-407
**分支:** D-407-swe-20262792

技能 frontmatter 的 `disable-model-invocation` 與 `user-invocable` 以前只認 `true`。寫成 `yes` 時被當成否，模型仍能呼叫作者禁止它呼叫的技能。

- 真值改為 `true`、`yes`、`on`、`1`，不分大小寫，可加引號，與 Claude Code 相同。
- 欄位有寫但不是這些值（含留空）一律視為否；沒寫才用預設值。

行為變更：`user-invocable:` 留空的技能，現在不能由使用者呼叫。

Commit `11df748b2`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-agent `--lib`：1725 項通過（run 53014415793）
- oh-my-moda-cli `d407_`：2 項通過（run 53016246078）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
