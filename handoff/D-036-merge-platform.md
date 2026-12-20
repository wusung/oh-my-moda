**Task ID:** D-036
**PR:** #456 https://github.com/wusung/oh-my-moda/pull/456
**分支：** D-036-swe-20261917
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-036-swe-20261917
**Head：** 022390187cfb19c664f88b5192a4d60a851cc548
**標題：** Redo MCP server 子程序隨 ommd 結束收掉
**開立：** task_pr.py 2026-12-20 09:01:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-036 Redo：MCP server 子程序隨 ommd 結束收掉（merge main 解衝突）

- **Task ID:** D-036（Redo，驗收 FAIL #1d；本輪：PR #456 與 main 衝突）
- **分支:** D-036-swe-20261917
- **Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-036-swe-20261917
- **交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-036-swe-20261925.md
- **退回依據:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-036-verify-fail.md（退回原因：衝突）

```
022390187 D-036: merge main 解衝突（SA-267 reader task 與 MCP 子程序 shutdown／registry 整合）
cf1e5af02 D-036: Redo MCP server 子程序隨 ommd 結束收掉（process::exit／SIGINT／SIGTERM／SIGHUP）
```

### 本次修正：merge main 解衝突
衝突來源：SA-267（7dae01d97）把 `connection.rs` 改為背景 reader task（`reader.rs`），stdin 以 `Arc<Mutex<ChildStdin>>` 與 reader 共用；D-036 需要 shutdown 時能關 stdin。

| 檔案 | 解法 |
|---|---|
| `crates/oh-my-moda-mcp/src/connection.rs` | 以 main 的 reader-task 架構為底；stdin 改 `SharedStdin = Arc<Mutex<Option<ChildStdin>>>`，`write_line` 遇 `None` 回 BrokenPipe（stdin closed by shutdown）；保留 D-036 的 `pid`、`child_registry::register`、`shutdown()`（關 stdin → GRACE → kill → reap，進行中請求在 stdout EOF 時由 reader 失敗）、`exited()` 成功時 unregister；Drop 同時 `reader.abort()` 與 `child_registry::unregister` |
| `crates/oh-my-moda-mcp/src/reader.rs` | `run()` 的 stdin 參數改用 `SharedStdin`（僅型別） |
| `crates/oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py` | docstring 合併兩邊模式說明（events／linger／stubborn 與各環境變數）；程式碼已自動合併 |

### 驗證
- `cargo check --workspace --tests`：Finished。
- `cargo test -p oh-my-moda-mcp`：event_subscription_test 6 passed、shutdown_test 5 passed、stdio_client_test 12 passed。
- `cargo test --workspace --no-fail-fast`：passed 1452、failed 2 —— `d018_input_echo` 的 `d018_echo_restored_after_session_exit`／`d018_backspace_edits_line`（PTY 互動測試，本 PR 未觸及；全量並行時逾時），單獨重跑 `test result: ok. 4 passed`，判定負載下 flaky。
- `module_lint.py`：MODULE-LINT OK 374。
- 與目前 main（07c9db568）`git merge-tree` 無衝突；之後 main 新增變更不含 crates/。

### 驗收條件
- #1d：linger server 且工具執行中，`ommd -p` 結束 2 秒後 `pgrep` 找不到該 server（`d036_mcp_shutdown`、`shutdown_test`）。
- SA-267 事件訂閱行為不變（`event_subscription_test` 通過）。
- 其餘 #1～#5 行為不變（stdio_client_test、mcp_stdio_tool_test 通過）。

### 未做（範圍外）
- tools/list 接線：屬 SA-183。
- MCP 錯誤 tool_result 的 is_error 判定：屬 D-038。
- 已知限制：若同一行程另以 tokio::signal 註冊同一訊號（目前僅 `ommd mcp serve`，該模式不 spawn MCP client），本 handler 不安裝於非預設處置，不覆寫他人 handler。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #456 73df8c3fc03289499e2d8bcd84e54d1614738587（pr_merge.py）
