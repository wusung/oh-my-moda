**Task ID:** D-098
**PR:** #1066 https://github.com/wusung/oh-my-moda/pull/1066
**分支：** D-098-swe-20262722
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-098-swe-20262722
**Head：** 8bbba9d87a180f523e72a45818fc1a93000f29cd
**標題：** MCP 事件訂閱的傳輸層：推送、輪詢與斷線接續
**開立：** task_pr.py 2026-12-31 10:56:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-098 第 2 張 PR：MCP 事件訂閱的傳輸層（REQ-261 FR-261-07）。只在 `oh-my-moda-mcp` 加入 `McpClient::subscribe_event`，本 PR 還沒有產品程式呼叫它，使用者看不到變化；第 3 張 PR 才由 `McpEvents` 工具使用。

- 傳遞方式：伺服器支援 `push` 時用 `events/stream`（stdio 與 HTTP），否則用 `events/poll`；都沒有就停止並說明原因。
- 訂閱回傳的內容：`Active`（整個訂閱只送一次）、`Event`、`Gap`（伺服器略過了事件）、`Error`（單次失敗，訂閱仍有效）、`Stopped`（結束與原因）。重複的事件不再送出。
- 中斷後從最後的位置接續，間隔 1、2、4、8、16、30 秒。連續 5 次沒有得到確認就停止。HTTP 超過心跳間隔的 3 倍沒有訊息時視為斷線。
- 伺服器拒絕或終止訂閱時停止，不重試。HTTP 回 `-32020`（參數標頭不符）時重新列出事件並再訂閱一次。
- 丟棄接收端就是取消：stdio 送 `notifications/cancelled`，HTTP 關閉連線。訂閱只持有連線的 `Weak`，不會讓連線一直存在；stdio 讀取迴圈不等待訂閱端，工具呼叫不受影響。
- HTTP 的 `events/poll`、`events/stream` 帶 `Mcp-Name` 與 `Mcp-Param-*`；`events/list` 中 `x-mcp-header` 標註不合規格的事件不列出。

不在本 PR：`McpEvents` 的訂閱、核准與通知（第 3 張 PR），`/tasks` 停止（第 4 張 PR）。

測試（GitHub Actions，commit `02a8a6573`）：
- oh-my-moda-mcp `d098_` 32 項通過（run 52882345646）。前一個 commit `87f32a6d6` 有 1 項失敗（run 52881859800）：連線釋放時串流沒有立刻關閉，是產品缺陷，已在 `02a8a6573` 修正。
- oh-my-moda-mcp `--lib` 74 項通過（run 52882591684）
- oh-my-moda-mcp 全部整合測試 187 項通過（run 52882769026）
- oh-my-moda-cli `d098_` 5 項通過（run 52883123819）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1066 45dfb7e8c3c30ea616041aa8631ba6fd8b584ab4（pr_merge.py）
