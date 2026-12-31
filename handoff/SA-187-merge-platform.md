**Task ID:** SA-187
**PR:** #1171 https://github.com/wusung/oh-my-moda/pull/1171
**分支：** SA-187-seg2-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-187-seg2-swe-20262775
**Head：** e077363c6a46917db7eaaa9a9a9193100ef11c2f
**標題：** 提問作答後在畫面留下摘要
**開立：** task_pr.py 2027-01-01 03:30:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-187
**分支:** SA-187-seg2-swe-20262775

模型提問作答後，畫面留下作答摘要，取代工具標頭與送給模型的原始文字（SA-187 第 2 段，與 Claude Code 相同）。

- 有作答時印 `● Answered Claude's questions:`，每題一列 `· <題目> → <答案>`；沒作答的題目不列，全部沒作答就送出時不印。
- 按 Esc、Ctrl+C 或在審閱頁取消時印 `● Declined to answer Claude's questions:`，列出各題與選項。
- 題目與答案的換行併成空格，控制字元不會原樣送到終端機。
- 送回模型的文字沒有改變。參數錯誤或被 hook 擋下的提問，仍照一般工具顯示標頭與原因。

Commit `e077363c6`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-agent `--lib`：1734 項通過（run 53019459091）
- oh-my-moda-cli `sa187_`：13 項通過（run 53020313619）
- oh-my-moda-cli `d023_`：10 項通過（run 53024017913）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
