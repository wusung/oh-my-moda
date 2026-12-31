**Task ID:** D-090
**PR:** #1070 https://github.com/wusung/oh-my-moda/pull/1070
**分支：** D-090-swe-20262744
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-090-swe-20262744
**Head：** 39831cd386c7cbc3c187cfba1ed7b1359578a105
**標題：** 修正 /statusline 多字描述與 cost 行數累計
**開立：** task_pr.py 2026-12-31 13:54:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
`/statusline` 之後的多字描述現在會完整寫入，先前只取第一個字。狀態列命令收到的 `cost.total_lines_added`、`cost.total_lines_removed` 改為會話中 Edit／Write 實際增刪的行數，先前固定為 0。

依據：backlog D-090。

## 行為

- `/statusline delete`、`clear`、`remove` 只有單獨一個字時才是移除；`/statusline delete foo` 會當成描述。
- 行數以檔案前後內容的差異計算，與畫面上的增刪摘要相同；工具執行成功才計入。子代理與 `-p` 的修改也計入。
- 累計值以獨立的 `line_changes` 行存在會話紀錄檔，`--continue`／`--resume` 接回後繼續累加，壓縮後也保留。
- Edit／Write 傳給模型與 PostToolUse hook 的結果不變。前一版把行數放進工具結果，造成 `d215_tool_style` 與 `sa346_updated_output` 失敗，已還原。
- 不在本 PR：`total_cost_usd`、`total_api_duration_ms`（D-081）。

## 測試

Commit `39831cd38`：

- oh-my-moda-cli `d090_`：2 項通過（run 52907831437）
- oh-my-moda-agent `--lib`：1561 項通過（run 52908107088）
- oh-my-moda-agent `subagent`：52 項通過（run 52908405325）
- oh-my-moda-cli `d215_`：9 項通過（run 52908632110）
- oh-my-moda-cli `sa346_`：100 項通過（run 52908891970）

`d090_` 在兩次執行間以 `--continue` 接回會話，確認狀態列命令收到的累計值。`statusline/payload/tests.rs` 屬 CLI 執行檔的單元測試，由本 PR 的完整 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1070 f5fba58059fb6fc2b2983cecdf0aa3056b87f0b4（pr_merge.py）
