**Task ID:** SA-139
**PR:** #1152 https://github.com/wusung/oh-my-moda/pull/1152
**分支：** SA-139-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-139-swe-20262792
**Head：** 1306571787b1b501e194a3b894dd3612c688b775
**標題：** 不支援的 MCP 結果類型改回工具錯誤
**開立：** task_pr.py 2027-01-01 02:47:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-139
**分支:** SA-139-swe-20262792

MCP 伺服器回傳 ommd 不支援的結果類型時，改為工具錯誤。

ommd 沒有宣告支援 MCP tasks，但伺服器回 `resultType: "task"` 或其他不認得的值時，以前會當成成功結果交給模型。現在回 `Unsupported result type '<值>' for <方法>`，對新版協定的所有方法生效。沒有 `resultType` 或值為 `complete` 時不受影響。

SA-139 的其餘部分（支援 MCP tasks）另開 PR。

Commit `130657178`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-mcp `全部`：201 項通過（run 53015234559）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1152 cd16d7f41ef96e7a8cf7dcceeef9ee988beeb7df（pr_merge.py）
