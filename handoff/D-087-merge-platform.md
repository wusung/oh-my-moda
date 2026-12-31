**Task ID:** D-087
**PR:** #1068 https://github.com/wusung/oh-my-moda/pull/1068
**分支：** D-087-swe-20262739
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-087-swe-20262739
**Head：** 30f82bfeba272f605a83d8a1a01401e8427d24cf
**標題：** MCP 支援 WebSocket（ws）伺服器
**開立：** task_pr.py 2026-12-31 12:42:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-087（附帶 D-078 的 CLI 解析測試）
**分支：** D-087-swe-20262739
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-087-swe-20262739.md

## 結果

MCP 支援 WebSocket 伺服器。`.mcp.json`、`--mcp-config`、使用者設定與 `ommd mcp add-json` 接受 `"type": "ws"`，會話、工具呼叫與健康檢查都實際連線。

- 網址只接受 `ws://`、`wss://`；設定的 `headers` 在建立連線時送出。
- 連線、升級與 `initialize` 合計受 `MCP_TIMEOUT` 限制。
- 斷線後不自動重連：進行中的呼叫立即失敗並標示結果不明，之後的呼叫回報連線已關閉。
- `ommd mcp add` 維持拒絕 WebSocket，與 Claude Code 相同（REQ-066 FR-066-04）。

## 位置

- 連線：`oh-my-moda-mcp/src/ws.rs`；升級請求：`oh-my-moda-mcp/src/ws/upgrade.rs`（經由 reqwest，TLS、代理、轉址政策與 HTTP 傳輸相同）。
- `reader.rs` 的 `handle_frame` 由 stdio 與 WebSocket 共用，stdio 行為不變。
- 新增相依：`tokio-tungstenite`（只開 `handshake`）、`futures-util`。

## 既有測試的改動

- `d053_` (i)：`add-json` 的 `ws` 由拒絕改為接受。
- `d207_`：不認得的型別原本以 `ws` 為例，改用 `carrier`。

## 測試

GitHub Actions（quick-test）：

Commit `30f82bfeb`：

- oh-my-moda-mcp `d087_`：11 項通過（run 52901233672）
- oh-my-moda-cli `d087_`：2 項通過（run 52901462173）
- oh-my-moda-mcp `d098_`：32 項通過（run 52901779108）
- oh-my-moda-mcp `--lib`：74 項通過（run 52902013665）
- oh-my-moda-cli `d053_`：13 項通過（run 52902223916）
- oh-my-moda-cli `d207_`：8 項通過（run 52902555191）
- oh-my-moda-config `--lib`：1264 項通過（run 52902889793）

編譯檢查（mcp、agent、cli，含測試）與 `module_lint` 通過。全套測試由本 PR 的 CI 執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)


**已合入：** PR #1068 35c261ceff027d849f6f1f3b97a3305075a777a8（pr_merge.py）
