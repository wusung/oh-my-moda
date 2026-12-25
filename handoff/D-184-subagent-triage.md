**Task ID:** D-184（REQ-307 AC-307-14；子代理與遞迴）
**來源：** 驗收實測 D-184（qa 2026-12-26，`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-184.md`）：#14b FAIL（子代理無 MCP 工具）；另列崩潰：連續遞迴呼叫 `Agent` 約第 41 次 stack overflow（signal 6）
**Triage 日期：** 2026-12-26
**Backlog 狀態：** D-184 為 Deployed（PR #697 等）。本次為部署後缺陷。

## 判定

**需修，兩項，皆實作缺陷。** 不含 #10a、#10b（`notebook_edit`、`websearch` 不可用）：那是工具存在與否的需求問題，交 PM 判定（QA 已註記）。

### 缺陷 A：子代理無 MCP 工具（#14b）

根因（程式碼讀取，未實跑）：
- `crates/oh-my-moda-agent/src/tool/agent.rs` `invoke()`（約 `:233-318`）建立 `exec_agent = Agent::new(model, settings)`，設定了 `subagent_manager`、`is_subagent`、skills，但**沒有設定 `exec_agent.mcp`**（`agent.rs:26` 欄位，預設 `None`）。
- `agent.rs` `run` 內 `loop_.mcp = self.mcp.clone()`（約 `:616`）因此為 `None`，子代理的工具清單不含 MCP 工具。與 QA 觀察一致（主代理 22 個、子代理 19 個）。
- 與 Claude Code 不一致：CC 子代理可用 MCP 工具（QA 已依 CC 行為判定）。

修正方向：把父代理的 MCP session（`Arc<McpSession>`）傳入 `AgentTool`（建立 `AgentTool` 時或 `set_parent_*` 同步），`invoke()` 內 `exec_agent.mcp = …`。子代理的 MCP 工具仍受 `tool_filter` 與 `subagent` 的 tools 白名單限制（D-084 規則不變）。

### 缺陷 B：遞迴呼叫 `Agent` 堆疊溢位（崩潰）

根因（程式碼讀取，未實跑）：
- `invoke()` 直接 `exec_agent.run(...).await`，沒有巢狀深度計數，也沒有上限。子代理可再呼叫 `Agent`，每層都是同一執行緒上的巢狀 future，約第 41 層耗盡堆疊，行程以 signal 6 中止。
- 沒有錯誤回傳路徑：崩潰不可回復，會話與未儲存的內容一併失去。

修正方向：
- 在 `AgentTool`／`SubagentManager` 維護巢狀深度；超過上限時 `invoke()` 回傳工具錯誤（`is_error`），不再執行。上限值由 swe 依實測堆疊決定，並在 Reply 記錄實測（建議不超過 8；須能在預設執行緒堆疊內穩定運作）。
- 深度計數須在 `exec_agent` 建立時遞增、結束時遞減（含錯誤與取消路徑）。
- 測試：連續遞迴（stub 模型每次都回 `Agent`）在上限處回工具錯誤、行程正常結束，不 signal 6。

## 不改

- 子代理的 MCP 工具權限仍走既有核准流程（AC-307-14 的核准提示）。
- 單層子代理的行為不變。

## Reply

- 決定：需修，兩項實作缺陷；修正方向如上。
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-184-verify-fail.md`。
- 未實跑：本次未執行 cargo 或驗收腳本；根因為程式碼讀取結果。
- 不屬本單：#10a、#10b 的工具存在與否，交 PM 判定。
