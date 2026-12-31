**Task ID:** D-423
**PR:** #1180 https://github.com/wusung/oh-my-moda/pull/1180
**分支：** D-423-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-423-swe-20262796
**Head：** b014cbe4c4d71f25921d9ccbf7ca4ee2c70c91f2
**標題：** 貼上超過 64 KiB 的內容不再截斷
**開立：** task_pr.py 2027-01-01 03:53:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-423
**分支:** D-423-swe-20262796

一次貼上超過 64 KiB 的內容時，完整送給模型；以前會從 64 KiB 處截斷，而且畫面上看不到警告。

- 單行上限只套在逐字輸入的內容；超過時仍會截斷，警告現在會顯示在畫面上。
- `/` 命令的參數與 `!` 命令含大量貼上時，同樣不再截斷。
- 回合進行中送出的訊息合計超過 64 KiB 時，內容留在輸入列並提示 `Message queue is full`，這是既有行為，補了測試與說明。
- 一併修正 D-424：貼上快取遺失時，通知只印一行，以前印兩行。

Commit `b014cbe4c`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-cli `--lib`：318 項通過（run 53023850973）
- oh-my-moda-cli `d423_`：9 項通過（run 53025420520）
- oh-my-moda-cli `d424_`：1 項通過（run 53027846060）
- oh-my-moda-cli `sa201_`：11 項通過（run 53028397020）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
