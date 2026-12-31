**Task ID:** D-390
**PR:** #1138 https://github.com/wusung/oh-my-moda/pull/1138
**分支：** D-390-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-390-swe-20262788
**Head：** f3f7026e6f4ce84567cbfeda87ee101a2fc5f765
**標題：** API 錯誤的 result.subtype 改為 success
**開立：** task_pr.py 2027-01-01 01:57:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-390
**分支:** D-390-swe-20262788

`-p` 遇到模型 API 錯誤時，`result` 的 `subtype` 改為 `success`、`is_error` 為 `true`，與 Claude Code 相同。結束碼仍為 1。

- **不相容改動：** 先前的 `subtype` 是 `error_during_execution`。判斷成敗請看 `is_error` 或結束碼。
- 只依錯誤型別判斷，不比對文字。超過 `--max-turns`、結構化輸出重試用盡等情形的 `subtype` 不變。
- 互動模式的錯誤畫面不變。
- 驗收腳本 `D-107.sh`、`D-048.sh` 依部署版 commit 判斷應接受的值。

## 測試

Commit `7c72d95d9`（之後只併入 main，修正 main 帶來的 lint 錯誤；完整測試以本 PR 的 CI 為準）：

- oh-my-moda-model `--lib`：214 項通過（run 53003900796）
- oh-my-moda-agent `--lib`：1726 項通過（run 53004209590）
- oh-my-moda-cli `d390_`：7 項通過（run 53004583952）
- oh-my-moda-cli `d216_`：13 項通過（run 53005035418）
- oh-my-moda-cli `d213_`：7 項通過（run 53005594303）
- oh-my-moda-cli `sa012_`：16 項通過（run 53006441038）
- oh-my-moda-cli `sa013_`：9 項通過（run 53007178653）
- oh-my-moda-cli `json_schema`：13 項通過（run 53010943456）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
