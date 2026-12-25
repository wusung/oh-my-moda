**Task ID:** D-184
**來源：** 驗收實測 D-184（qa 2026-12-26，`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-184.md`）；判定與根因見 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-184-subagent-triage.md`
**失敗項目：**
- AC-307-14（子代理呼叫 MCP 工具）：子代理工具清單無 MCP 工具（主代理 22 個、子代理 19 個）。
- 崩潰：連續遞迴呼叫 `Agent` 約第 41 次 stack overflow（signal 6）。

**原因（triage 程式碼讀取，視為資料）：**
- `crates/oh-my-moda-agent/src/tool/agent.rs` `invoke()` 建立 `exec_agent` 時未設定 `exec_agent.mcp`，子代理迴圈的 MCP 為 `None`。
- 同一 `invoke()` 直接 `exec_agent.run(...).await`，無巢狀深度上限，無錯誤回傳路徑。

**修正要求：**
1. 子代理可使用父代理的 MCP 工具：把父代理的 MCP session 傳入 `AgentTool`，建立子代理時設定 `exec_agent.mcp`。子代理的工具白名單與 `tool_filter`（D-084）不變；核准提示照常。
2. 巢狀深度上限：超過上限時 `invoke()` 回傳工具錯誤（`is_error`），不執行。深度在建立時遞增、結束（含錯誤與取消）時遞減。上限值由 swe 依實測堆疊決定，建議不超過 8，並於 Reply 記錄實測。
3. 不改單層子代理行為；AC-307-14 其他條件不退步。

**驗證（必做，貼實跑輸出）：**
1. 測試：子代理呼叫 MCP 工具（stub MCP 伺服器）成功，工具清單含該工具。
2. 測試：stub 模型每次都回 `Agent`，在上限處回工具錯誤、行程正常結束、無 signal 6。
3. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過，貼 test result 行。
4. 交 qa 重跑 D-184 腳本的 14b 與遞迴情境；#10a、#10b 另由 PM 判定，不在本次。

**分類：** 實作缺陷
