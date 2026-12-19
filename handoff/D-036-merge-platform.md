**Task ID:** D-036
**PR:** #434 https://github.com/wusung/oh-my-moda/pull/434
**分支：** D-036-swe-20261895
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-036-swe-20261895
**Head：** bd34074c6300041b5dca6530156e028057804b3d
**標題：** D-036: stdio MCP client（oh-my-moda-mcp），mcp call_tool／read_resource 接上
**開立：** task_pr.py 2026-12-20 05:00:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-036：MCP stdio transport

- **Task ID：** D-036
- **分支：** D-036-swe-20261895
- **Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-036-swe-20261895
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-036-swe-20261895.md
- **git log --oneline main..HEAD：**
  - `bd34074c6 D-036: stdio MCP client（新 crate oh-my-moda-mcp），mcp 工具 call_tool／read_resource 接上`

## 改了哪些檔與原因
- `oh-my-moda/crates/oh-my-moda-mcp/`（新 crate；client／connection／pool／stderr_tail／timeouts 各一檔）：spawn `command`/`args`/`env`，換行分隔 JSON-RPC 2.0；`initialize`（protocolVersion `2025-06-18`，clientInfo `ommd`）→ `notifications/initialized`；`tools/list`、`tools/call`、`resources/read`；交握逾時 `MCP_TIMEOUT`（預設 30000 ms）、單次請求逾時 `MCP_TOOL_TIMEOUT`（預設 600000 ms），錯誤含 server、method、環境變數名；stderr 擷取不混入 ommd 輸出；`kill_on_drop`；同 server 每 session lazy spawn 一次，程序結束後回 `not running` 不自動重啟（對齊 Claude Code）。
- `oh-my-moda/Cargo.toml`、`crates/oh-my-moda-agent/Cargo.toml`：加入新 crate 與依賴。
- `crates/oh-my-moda-agent/src/tool/mcp.rs`：call_tool／read_resource 接上 client；`isError: true` → 工具錯誤；成功結果移除 `isError` 欄位（loop_.rs:891 以 `contains("Error")` 判錯，否則成功也被標錯）；url-only server → `HTTP MCP transport not yet supported`；`list_servers` 不變。
- `crates/oh-my-moda-agent/tests/mcp_stdio_tool_test.rs`（新，5 項）、`crates/oh-my-moda-mcp/tests/stdio_client_test.rs`（新，12 項，`python3 -I` 假 server `tests/fixtures/fake_mcp_server.py`）。
- `crates/oh-my-moda-agent/tests/mcp_strict_test.rs`：alpha 改用不存在的指令（原 `npx -y alpha-mcp` 接上 transport 後會真的下載執行）。

## 驗收條件（交接單）
- 交握、tools/call 成功、isError、resources/read、逾時（交握＋請求）、server 程序結束後的錯誤：測試涵蓋，全數通過。
- url-only server 明確錯誤：測試涵蓋。
- 本機：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 1322 passed／2 failed（`tool::todo` 測試共用環境變數的既有競爭，`--test-threads=1` 6/6 通過，todo 檔與 main 無差異；CI nextest 每測試獨立行程）；`module_lint.py` → `MODULE-LINT OK 341`。
- 黑箱：假 Anthropic 端點＋假 MCP server，`timeout 60 ommd --mcp-config … --permission-prompts auto -p "call tool echo on server t with text hi"` → exit 0；tool_result `{"content":[{"text":"hi","type":"text"}]}`、`is_error: false`；結束後無殘留 server 程序。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #434 9a7ec85e5cdf3c424bd645b2702d05131f6dcc3c（pr_merge.py）
