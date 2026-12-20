**Task ID:** D-036
**PR:** #456 https://github.com/wusung/oh-my-moda/pull/456
**分支：** D-036-swe-20261917
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-036-swe-20261917
**Head：** cf1e5af025c678f90cb508e614b0611092bb2671
**標題：** Redo MCP server 子程序隨 ommd 結束收掉
**開立：** task_pr.py 2026-12-20 08:13:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-036 Redo：MCP server 子程序隨 ommd 結束收掉

- **Task ID:** D-036（Redo，驗收 FAIL #1d）
- **分支:** D-036-swe-20261917
- **Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-036-swe-20261917
- **交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-036-swe-20261917.md
- **退回依據:** docs/acceptance/D-036.md（PM 判定 2026-12-20 07:44:59）

```
cf1e5af02 D-036: Redo MCP server 子程序隨 ommd 結束收掉（process::exit／SIGINT／SIGTERM／SIGHUP）
```

### 退回原因 → 修正
| 退回條件（原文） | 修正 |
|---|---|
| #1d「ommd 結束 2 秒後不理會 stdin EOF 的 server 仍存活（未 kill）」；根因 `default.rs` `std::process::exit(0)` 使 `kill_on_drop` 不生效 | 新檔 `crates/oh-my-moda-mcp/src/child_registry.rs`：全域子程序登記表（atomic 陣列存 pid＋stdin fd，signal-safe）。首次 spawn 時註冊 `atexit`（涵蓋全部 `std::process::exit` 路徑與 main 正常返回）及 SIGINT／SIGTERM／SIGHUP handler（僅在處置為預設時安裝，處理完恢復預設並 re-raise，結束狀態不變）。收尾：關 stdin → 寬限 500ms → SIGTERM → 寬限 → SIGKILL → waitpid |
| PM Redo 範圍 1：McpClientPool 明確 `shutdown()` | `McpClientPool::shutdown()`／`McpClient::shutdown()`：關 stdin、寬限後 kill 並 wait；stdin 自 I/O 鎖拆出，工具執行中也能關；之後的呼叫回報 not running、不重新 spawn |
| PM Redo 範圍 2：所有結束路徑（process::exit、Ctrl-C、SIGTERM）先 shutdown，登記表放新檔 | 同上 atexit＋訊號 handler；未改 app.rs／default.rs（195 處 process::exit 皆由 atexit 涵蓋）。非 Unix 以 `child_registry_stub.rs` no-op（windows-build） |
| PM Redo 範圍 3：stub server 忽略 stdin EOF（linger）且工具執行中；`ommd -p` 結束後 PID 不存在 | 假 server 新增 `linger`／`stubborn`（另忽略 SIGTERM）模式與 `FAKE_MCP_PID_FILE`／`FAKE_MCP_SLEEP_LOG`／`FAKE_MCP_SLEEP_SECS`。`crates/oh-my-moda-cli/tests/d036_mcp_shutdown.rs`：mock 模型令 ommd 呼叫 sleep（30s），`MCP_TOOL_TIMEOUT=1000` 逾時後回答並 `process::exit(0)`，斷言 server PID 2 秒內不存在。`crates/oh-my-moda-mcp/tests/shutdown_test.rs`：pool.shutdown（linger、stubborn）、process::exit（linger、stubborn）、SIGTERM（ommd 仍因 SIGTERM 結束）共 5 項 |

### 驗證
- `cargo check --workspace --tests`：Finished。
- `cargo test -p oh-my-moda-mcp`：shutdown_test 5 passed、stdio_client_test 12 passed。
- `cargo test -p oh-my-moda-cli --test d036_mcp_shutdown`：1 passed。
- 反向驗證：停用 atexit／訊號安裝後 shutdown_test 3 項 FAIL（`server … still alive 2 s after std::process::exit(0)`／`after SIGTERM`），還原後通過。
- `cargo test --workspace --no-fail-fast`：passed 1398、failed 1 —— `commands::plugin::install::tests::run_install_commands_aggregates_any_failure`（`assertion failed: !printed`，plugin install 路徑，本 PR 未觸及），單獨重跑 `test result: ok. 1 passed`，判定既有 flaky。
- `module_lint.py`：MODULE-LINT OK。

### 驗收條件
- #1d：linger server 且工具執行中，`ommd -p` 結束 2 秒後 `pgrep` 找不到該 server。
- 其餘 #1～#5 行為不變（stdio_client_test、mcp_stdio_tool_test 通過）。

### 未做（範圍外）
- tools/list 接線：屬 SA-183。
- MCP 錯誤 tool_result 的 is_error 判定：屬 D-038。
- 已知限制：若同一行程另以 tokio::signal 註冊同一訊號（目前僅 `ommd mcp serve`，該模式不 spawn MCP client），本 handler 不安裝於非預設處置，不覆寫他人 handler。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
