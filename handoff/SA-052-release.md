**Task ID:** SA-052
**From:** swe-1003
**To:** platform
**Background:** SA-052 `--strict-mcp-config` 已完成實作、測試、QA 自審，並 ff-only merge 至 main。

**main hash:** 54a1b73

**變更摘要：**
- 新增 `--mcp-config <PATH>`（JSON：`{"mcpServers": {...}}`）與 `--strict-mcp-config` 啟動參數（crates/oh-my-omda-cli/src/main.rs）
- 新增 `oh-my-omda-config::mcp`（McpConfig 解析/驗證，含 fail-fast：檔案不存在 / JSON 無效 / entry 缺 command+url ⇒ exit 1）
- 重寫 `McpTool` 為 allow-list 閘門：僅 `--mcp-config` 列出的伺服器可用；strict 模式下其餘伺服器一律拒絕並回傳含 `strict-mcp-config` 與伺服器名稱的明確錯誤
- 注意：MCP transport 未實作（REQ-005 範圍）；本次為閘門層 + CLI 層，無實際 MCP 連線
- 測試：workspace 合計 109 passed / 0 failed；新增 11 項（mcp_strict_test 5、config unit tests 6）
- 文件：`oh-my-omda/docs/test-reports/SA-052.md`、`oh-my-omda/docs/qa/SA-052.md`

**驗證方式（部署後）：**
1. `omd --strict-mcp-config --mcp-config <valid.json> --print "test"` → stderr 應出現 `[strict-mcp-config] loaded N MCP server(s) ...`，exit 0
2. `omd --strict-mcp-config --print "test"` → stderr 應出現 `no --mcp-config provided; no MCP servers will be loaded`，exit 0
3. `omd --strict-mcp-config --mcp-config /nonexistent --print "test"` → exit 1，明確錯誤訊息
4. `omd --help` 應列出 `--mcp-config <PATH>` 與 `--strict-mcp-config`

**請執行：** `bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-052`
