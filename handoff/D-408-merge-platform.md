**Task ID:** D-408
**PR:** #1155 https://github.com/wusung/oh-my-moda/pull/1155
**分支：** D-408-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-408-swe-20262792
**Head：** 62783cf9e631201dfb1392dfae7d57d0453c7c6d
**標題：** sendmessage 如實回報訊息未送達
**開立：** task_pr.py 2027-01-01 02:52:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-408
**分支:** D-408-swe-20262792

`sendmessage` 工具與 `/agent send` 以前回報「已送出」，但子代理只在啟動時讀一次訊息，之後送的都不會被讀到。

- 兩個入口現在回報 `message delivery to a running or finished subagent is not supported yet`，不再假裝成功；不存在的 id 仍回 `Subagent not found`。
- 工具說明改為要求把內容寫在啟動子代理的提示中，並補上參數定義。

真正的送達功能不在這張 PR。改了一項既有測試：它原本斷言送訊成功。

Commit `62783cf9e`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-agent `--lib`：1724 項通過（run 53014374725）
- oh-my-moda-agent `d408_`：3 項通過（run 53015875784）
- oh-my-moda-cli `d408_`：1 項通過（run 53019409980）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
