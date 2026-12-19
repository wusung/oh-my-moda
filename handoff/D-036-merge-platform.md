**Task ID:** D-036
**PR:** #434 https://github.com/wusung/oh-my-moda/pull/434
**分支：** D-036-swe-20261895
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-036-swe-20261895
**Head：** bd34074c6300041b5dca6530156e028057804b3d
**標題：** D-036: stdio MCP client（oh-my-moda-mcp），mcp call_tool／read_resource 接上
**開立：** task_pr.py 2026-12-20 04:56:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-036：MCP stdio transport

- 新 crate `oh-my-moda-mcp`（client／connection／pool／stderr_tail／timeouts 各一檔）：spawn `command`/`args`/`env`，換行分隔 JSON-RPC 2.0；`initialize`（protocolVersion `2025-06-18`，clientInfo `ommd`）→ `notifications/initialized`；`tools/list`、`tools/call`、`resources/read`。
- 逾時：交握 `MCP_TIMEOUT`（預設 30000 ms）、單次請求 `MCP_TOOL_TIMEOUT`（預設 600000 ms）；錯誤訊息含 server、method、環境變數名。
- server stderr 擷取（只留最後 20 行附在結束錯誤），不混入 ommd 輸出；`kill_on_drop`；同 server 每 session lazy spawn 一次，程序結束後回 `not running`，不自動重啟（對齊 Claude Code）。
- `tool/mcp.rs`：call_tool／read_resource 接上 client；`isError: true` → 工具錯誤；成功結果移除 `isError` 欄位（loop_.rs:891 以 `contains("Error")` 判錯，否則成功也被標錯）；`list_servers` 不變。
- url-only server：`HTTP MCP transport not yet supported`。

## 測試
- `crates/oh-my-moda-mcp/tests/stdio_client_test.rs`（12 項，python3 -I 假 server）：交握、tools/call 成功、isError、JSON-RPC error、resources/read、請求逾時、交握逾時、server 結束、spawn 一次、url、指令不存在、環境變數解析。
- `crates/oh-my-moda-agent/tests/mcp_stdio_tool_test.rs`（5 項）。
- `mcp_strict_test`：alpha 改用不存在的指令（原 `npx -y alpha-mcp` 接上 transport 後會真的下載執行）。
- 本機：cargo check OK；cargo test 1322 passed／2 failed（`tool::todo` 既有環境變數競爭，`--test-threads=1` 6/6 通過，檔案與 main 無差異）；module_lint OK 341。
- 黑箱：假 Anthropic 端點＋假 MCP server，`ommd --mcp-config … -p "call tool echo on server t with text hi"` → tool_result `{"content":[{"text":"hi",...}]}`、`is_error: false`，結束後無殘留 server 程序。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
