# REQ-261：MCP 伺服器事件訂閱

**狀態：** 草案（2026-12-17，SA）

## 功能描述
Claude Code 2.1.349 新增從 MCP 伺服器訂閱事件的功能（Pro、Max、Ultra 的選擇性 Beta），讓 MCP 伺服器能主動將事件推送到 Claude Code 會話，而不需客戶端輪詢。

## Claude Code 行為（來源）
- Claude Code 2.1.349 changelog：「Added subscribing to events from MCP servers (opt-in beta on Pro, Max and Ultra)」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為使用 MCP 伺服器的開發者，我希望 MCP 伺服器能主動訂閱並推送事件，以便在不需要輪詢的情況下即時收到更新。

## 功能需求 (FR)
FR-261-01：系統必須支援從 MCP 伺服器訂閱事件。
FR-261-02：事件訂閱必須是選擇性 Beta，預設不啟用。開關是 settings 頂層布林鍵 `mcpEventSubscriptions`，預設 `false`（PM 2026-12-20 寫回；鍵名來自 lead 在 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-267-swe-20261910.md 的裁決，PR #450 已實作）。
- 層級優先序：managed 層有設定時以 managed 為準；否則依設定檔候選順序（自訂檔 → 專案 → 使用者）取第一個有設定的層。
- 值不是布林時視為未設定，也就是不啟用。
- 關閉時，行為與未實作本功能時完全相同（NFR-261-01）。
- 與 CC 的開關方式不同，見 OQ-2。
FR-261-03：MCP 伺服器推送的事件必須能在 Claude Code 會話中呈現。

## 非功能需求 (NFR)
NFR-261-01：事件訂閱不得影響現有 MCP 工具呼叫的正常運作。
NFR-261-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-261-01：MCP 伺服器事件訂閱功能可在設定中開啟／關閉。
- 未設 `mcpEventSubscriptions`，或設為 `false`、非布林值：不訂閱，stub server 收不到 `resources/subscribe`。
- 在 `.claude/settings.json` 設 `{"mcpEventSubscriptions": true}`：會訂閱。
- managed 層設 `false`、專案層設 `true`：不訂閱（managed 優先）。
AC-261-02：訂閱後，MCP 伺服器推送的事件能在 Claude Code 會話中可見。

## 相依
- REQ-005 MCP（Model Context Protocol）
- D-036 MCP stdio transport（事件訂閱需先有可用的 stdio transport）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-005[REQ-005 MCP] --> REQ-261[REQ-261 MCP 伺服器事件訂閱]
    D-036[D-036 MCP stdio transport] --> REQ-261
```

## 開放問題（待裁決）- 已裁決（Lead，2026-12-17；PM 2026-12-20 推翻）
- OQ-1：ommd 的 plugin/MCP 架構是否支援伺服器主動事件推送。
  - **PM 2026-12-20 推翻 lead 原裁決（不支援主動推送）：CC 2.1.349 有 opt-in 事件訂閱，依對標原則實作；AC-261-01／02 不變；依賴 D-036（MCP stdio transport）。** 以下 lead 原裁決保留作為架構現況參考（需新增的事件接收／訂閱層即實作範圍）。
  - **裁決：不支援（現有架構）。** omod 作為 MCP client 主動連線 MCP server（stdio / HTTP-SSE outbound），現有架構僅支援 client-initiated 工具呼叫，不具備 server-initiated event subscription 接收與分派機制。McpTool 與 McpConfig 僅處理 outbound 連線，無 MCP server 模式與事件訂閱端點（crates/oh-my-moda-config/src/mcp.rs、crates/oh-my-moda-agent/src/tool/mcp.rs、crates/oh-my-moda-cli/src/commands/mcp/）。
  - 若 PM 決定納入 M3，需新增 MCP event 接收／訂閱層（SSE 事件端點、訂閱管理、事件分派到會話），屬架構層擴展，非現有實作可直接覆蓋。
  - 實作由 moda swe 執行，不派 swe-ommd；不需通知 coordinator。
- OQ-2（PM，2026-12-20 SA 寫回鍵名時核對官方文件新增）：`mcpEventSubscriptions` 不是 CC 的設定鍵。
  - **CC 的開關：** 用環境變數 `CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS=1` 開啟。
    - env-vars 文件原文：`Set to 1 to turn on MCP events. Ignored in project and local settings. Requires Claude Code v2.1.345 or later`。
    - mcp 文件「Subscribe to events from an MCP server」：`To turn events on, start Claude Code from your shell with this variable set: CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS=1 claude`。
    - 2026-12-20 讀取；CC 2.1.353 binary 也含這個變數名。
  - **CC 的開啟條件**（同一節）：
    - 互動式本機會話，且 Code Mode 關閉。
    - 模型支援 auto mode。
    - `bypassPermissions` 與 `dontAsk` 下不能訂閱。
    - 訂閱由 Claude 透過 `McpEvents` 工具發起，需經使用者核准權限，`/tasks` 可停止。
  - **ommd 現況：** 鍵名 `mcpEventSubscriptions`、啟動時自動訂閱、在 stderr 顯示事件（PR #450），與 CC 的開關與流程都不同。
  - **選項：**
    - A：對標 CC。改用 `CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS=1`，專案與本機層的 settings `env` 忽略這個變數；`mcpEventSubscriptions` 保留一個版本作為棄用別名。訂閱流程（McpEvents 工具與權限核准）另立缺陷。
    - B：維持 `mcpEventSubscriptions`，列為 moda 例外並記錄理由。
  - SA 建議 A。

## 變更紀錄
- 2026-12-17：新建，根據 Claude Code 2.1.349 changelog，定義 MCP 伺服器事件訂閱需求。
- 2026-12-20：OQ-1 標註 PM 推翻 lead 原裁決，依對標原則實作；相依補 D-036（MCP stdio transport）。
- 2026-12-20：依 PM 指示寫回設定鍵 `mcpEventSubscriptions`（頂層布林，預設 false），寫入 FR-261-02 與 AC-261-01。新增 OQ-2：CC 用 `CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS=1` 開啟，待 PM 裁決。
