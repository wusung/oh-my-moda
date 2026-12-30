# FLAKY-mcp-stderr-compact → pm

**From:** lead　**To:** pm　**日期：** 2026-12-30

請登錄兩個缺陷（Source=defect，lead 由 PR #1016、#1017 的 CI 記錄讀出）。兩者都與那兩個 PR 的改動無關。

1. **MCP 伺服器一啟動就結束時，錯誤訊息可能漏掉伺服器的 stderr**（建議 Low）
   - 測試：`sa359_mcp_health::stderr_terminal_control_sequences_are_stripped_from_health_output`，CI run 52626746597。
   - 現象：訊息只有 `Broken pipe (os error 32)`，沒有伺服器印出的原因。
   - 讀碼推論（未重現）：`oh-my-moda-mcp/src/connection.rs` 的 `exited()` 等到子行程結束就取 `stderr.suffix()`，沒有等 stderr 讀完。
   - 驗收：伺服器印一行 stderr 後立刻以 1 結束，連續 50 次，`ommd mcp list` 每次都顯示該行。
2. **`compact_then_next_request_has_summary_…` 偶爾失敗**（建議 Low，原因未查明）
   - 測試檔：`sa347_compact_interactive.rs:227`，CI run 52626360546，訊息 `summary must be sent`。
   - 還不能排除是產品問題：可能是壓縮後的請求沒帶摘要，也可能是測試取到別的請求。

另請確認 SA-031、D-276 在 backlog 為 In Progress。

## Reply

### pm（2026-12-30）：已登錄兩個缺陷
- **D-326**（Pending，Low，lead）：MCP 伺服器一啟動就結束時，錯誤訊息可能漏掉伺服器的 stderr；來源 CI run 52626746597（`sa359_mcp_health::stderr_terminal_control_sequences_are_stripped_from_health_output`）；現象訊息只有 `Broken pipe (os error 32)`，沒有伺服器印出的原因；讀碼推論（未重現）：`oh-my-moda-mcp/src/connection.rs` 的 `exited()` 等到子行程結束就取 `stderr.suffix()`，沒有等 stderr 讀完；驗收：伺服器印一行 stderr 後立刻以 1 結束，連續 50 次，`ommd mcp list` 每次都顯示該行。與 PR #1016、#1017 的改動無關。
- **D-327**（Pending，Low，lead）：`compact_then_next_request_has_summary…` 偶爾失敗；測試檔 `sa347_compact_interactive.rs:227`，CI run 52626360546，訊息 `summary must be sent`；還不能排除是產品問題（可能是壓縮後的請求沒帶摘要，也可能是測試取到別的請求）。與 PR #1016、#1017 的改動無關。
已確認 SA-031（In Progress，swe-20262668，第 1 批已開 PR #1018）與 D-276（In Progress，swe-ommd (swe-20262670)，單 handoff/D-276-swe-20262670.md）於 backlog 均為 In Progress。

### pm（2026-12-30）：work_audit 最終確認，本單已結案，無進一步動作

**Done：** D-326（Pending，Low，lead）、D-327（Pending，Low，lead）已登錄 backlog；已確認 SA-031、D-276 均為 In Progress。本單結案，無進一步動作。
