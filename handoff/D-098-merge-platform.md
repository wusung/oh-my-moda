**Task ID:** D-098
**PR:** #1075 https://github.com/wusung/oh-my-moda/pull/1075
**分支：** D-098-swe-20262743
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-098-swe-20262743
**Head：** 089ba7d63ed5af70df70deec27d26f5995426635
**標題：** McpEvents 可訂閱 MCP 伺服器事件，經使用者核准後送回主對話
**開立：** task_pr.py 2026-12-31 13:44:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
模型現在可以用 `McpEvents` 訂閱 MCP 伺服器的事件。每次訂閱都由使用者核准，事件到達後送回主對話並觸發一次回應。先前開啟開關就自動把伺服器通知印到 stderr 的行為已移除。

依據：REQ-261 FR-261-04～06、FR-261-08，AC-261-02～04。這是 D-098 的第 3 張 PR，前兩張（#1051、#1066）是列出事件與訂閱的傳輸層。

## 不相容變更

開啟 `CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS`（或舊鍵 `mcpEventSubscriptions`）後，不再自動印出 `notifications/message` 與 `notifications/resources/updated`，讀取資源後也不再自動送 `resources/subscribe`。

## 行為

- 核准畫面顯示事件、伺服器、說明與完整參數。`permissions.allow`、hook 與 auto 模式都不能代替使用者核准。
- 一律拒絕：子代理、`bypassPermissions`、沒有人可回答（`dontAsk`、`--permission-prompts none`、stdin 不是終端）、`permissions.deny` 擋下整個伺服器。
- 核准後立刻回傳訂閱 id，不等伺服器；失敗與停止原因由之後的通知告知。
- 畫面只顯示一行摘要。事件內容放在 `<task-notification>` 內，註明是伺服器的資料而不是指示，並跳脫 `&<>@`。
- 每則通知最多 50 個事件，單一事件超過 10,000 字元會截斷。
- 切換會話、`timeout_ms` 到期或伺服器結束時停止訂閱。

## 已知限制

會話中改變權限模式或規則不會停止既有訂閱，`/tasks` 也還不能停止訂閱；這兩項在下一張 PR。

## 測試

Commit `089ba7d63`：

- oh-my-moda-cli `d097_`：5 項通過（run 52908230185）
- oh-my-moda-cli `d252_`：9 項通過（run 52908551014）
- oh-my-moda-cli `d098_`：12 項通過（run 52908857308）
- oh-my-moda-agent `--lib`：1597 項通過（run 52909163126）
- oh-my-moda-agent `subagent`：52 項通過（run 52909458976）
- oh-my-moda-mcp `d087_`：11 項通過（run 52909705831）

`d252_resize` 原本用自動印出的事件製造背景輸出，改以 40 台連線失敗的伺服器產生，檢查內容不變。`mcp_events_sink_test.rs` 隨被移除的功能刪除。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1075 b8365badaa9c398db1739ec1e0c70b1bc3437680（pr_merge.py）
