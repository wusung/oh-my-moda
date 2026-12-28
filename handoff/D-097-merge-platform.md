**Task ID:** D-097
**PR:** #940 https://github.com/wusung/oh-my-moda/pull/940
**分支：** D-097-swe-20262537
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-097-swe-20262537
**Head：** 8ecace4bed8cb891b31dc09c46e41b274e233c23
**標題：** MCP 事件開關改用環境變數
**開立：** task_pr.py 2026-12-29 04:40:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-097：MCP 事件開關改用環境變數（REQ-261 AC-261-01 中本任務範圍）

**開關**
- `CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS`（去除前後空白後等於 `1` 才開啟；空白視為未設定；其他非空值視為關閉，不再讀舊鍵）。
- 環境變數未設定時才讀舊鍵 `mcpEventSubscriptions`（managed 優先，非布林視為未設定，`true` 開啟）。舊鍵整個行程只印一次棄用警告，點名舊鍵與新環境變數；本 PR 不移除舊鍵。
- 不另解析設定檔 `env`：啟動時 `settings_env::apply()` 已寫入受採用層（managed／`--settings`／使用者層）的 env；專案層與 local 層不採用。

**文件與說明文字**
- `--mcp-config` 說明、`mcp_events` 工具註解、`docs/usage.md`「MCP 事件訂閱」改為環境變數開法；`docs/usage.md` 加註 v0.12.0 起適用。

**測試**
- 單元：`oh-my-moda-config --lib mcp_events` 15 passed（含 `enabled_source` 各情境）。
- 整合：`oh-my-moda-cli d097_` 5 passed（T1 無設定無訂閱；T2 行程 env 訂閱；T3 使用者層 settings env 訂閱；T4 專案／local 層 env 不訂閱；T5 舊鍵訂閱且恰一次警告）。
- 既有使用處：`d252_resize` 9 passed、`mcp_events_sink` 2 passed。
- 反證：暫時忽略環境變數後，`d097_` 的 t2、t3 失敗，其餘通過；已 revert。
- module_lint OK，基準未調高。

**AC-261-01 未做的子項（屬 D-098，本 PR 不含）**
- 互動模式工具清單有 `McpEvents`：未做。
- 模型呼叫前不自動訂閱（自動訂閱行為）：未做。
- `McpEvents` 工具與自動訂閱行為：未做。

本 PR 只改開關來源與文件，不含 `McpEvents` 工具與啟動時自動訂閱。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #940 a09193b36d97ab3bab0676e323ae96fea7012f33（pr_merge.py）
