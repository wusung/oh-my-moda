**Task ID:** D-384
**PR:** #1193 https://github.com/wusung/oh-my-moda/pull/1193
**分支：** D-384-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-384-swe-20262796
**Head：** 6d89887c27ec5cdc74139276b2b39ae4c80a8a87
**標題：** 互動 plan 模式的 write/edit 改為詢問使用者
**開立：** task_pr.py 2027-01-01 07:30:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-384：互動 plan 模式的 `write`／`edit` 改為詢問使用者（REQ-203 FR-203-01、AC-203-01）。

行為：
- 互動 session：`write`／`edit` 先詢問；`allow` 規則與 PreToolUse `allow` 仍要詢問；`deny` 規則優先。
- 子代理同樣詢問，且不能免詢問寫主會話的計畫檔。
- `-p` 與遠端控制：一律拒絕，含受保護路徑，`--permission-prompt-tool` 回 allow 也不寫入（PM 定案的安全例外，與 Claude Code 不同）。一般檔案交核准工具另由 D-444 處理。

lead 審查通過。測試在 `cb6d4b9895`（之後的 `2ff5d69563` 只改文件）：

- `d384_`：12 項通過（run 53048353428）
- `d313_`：7 項通過（run 53048869966）
- `d314_`：18 項通過（run 53049396111）
- `sa203_`：4 項通過（run 53049738320）
- `oh-my-moda-agent --lib`：1736 項通過（run 53050091004）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
