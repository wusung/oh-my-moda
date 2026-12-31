**暫緩合併：** lead 審查退回（政策擋下的同名伺服器會改載入較低層的版本、CLI 編譯不過）；修正並經 lead 審查後由 lead 刪除本行。
**Task ID:** D-080
**PR:** #1065 https://github.com/wusung/oh-my-moda/pull/1065
**分支：** D-080-swe-20262732
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-080-swe-20262732
**Head：** 0b6a68dd6a94db53d619dc8974cde48d8410f5a6
**標題：** D-080: 區分 MCP server 未核准／被停用／被政策拒絕／未設定的 tool_result 訊息
**開立：** task_pr.py 2026-12-31 10:44:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-080：未核准／被停用／被政策拒絕的專案 MCP server，模型呼叫時 tool_result 一律回「MCP server '<name>' is not configured; pass --mcp-config <file> listing it to enable it」，引導錯誤。

修法：`McpSession::check_server` 依拒絕原因區分 tool_result 訊息：
- 被 `deniedMcpServers` 政策拒絕 → blocked by policy (deniedMcpServers)
- 被 `disabledMcpjsonServers` 停用 → disabled (disabledMcpjsonServers)
- 未核准 → 未核准，請互動 `/mcp` 核准，或列入 enabledMcpjsonServers / enableAllProjectMcpServers
- 真的未設定 → 保留既有「pass --mcp-config」提示

`session_load`／`resolve_mcp_config` 在啟動時計算各伺服的拒絕原因，經 `register_mcp_tools` 傳入 `McpSession`。

新增測試 `mcp_session_test::check_server_distinguishes_refusal_reasons`，以 ReadMcpResourceTool 分別驗證四種訊息。

測試結果（本機 `cargo test -p oh-my-moda-agent --test it mcp_session`）：6 項全 PASS。

註：`oh-my-moda-agent` lib 測試編譯有既成錯誤（`cli_session_store::SessionRecord` 缺欄位 `agent_provider`，與本改動無關），故 `quick_test.py check --lib` 本機無法通過；整合測試二進位檔可編譯並通過。

commit: 0b6a68dd6

TASKPR OPEN
