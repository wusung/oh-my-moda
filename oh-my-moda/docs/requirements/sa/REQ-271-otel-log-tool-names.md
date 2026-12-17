# REQ-271：`OTEL_LOG_TOOL_NAMES` OpenTelemetry 工具名稱記錄

**狀態：** 草案（2026-12-18，SA）

## 功能描述
Claude Code 2.1.352 新增 `OTEL_LOG_TOOL_NAMES`，在 OpenTelemetry 的 tool、`skill_activated` 與 `plugin_loaded` 事件中記錄 MCP、技能與外掛名稱，不包含工具輸入。

## Claude Code 行為（來源）
- Claude Code 2.1.352 changelog：「Added `OTEL_LOG_TOOL_NAMES` to log MCP, skill and plugin names, without tool inputs, in OpenTelemetry's tool, `skill_activated` and `plugin_loaded` events」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為需要觀測與除錯的開發者，我希望 OpenTelemetry 事件中能記錄 MCP、技能與外掛的名稱，以便追蹤哪些工具被啟用，同時不洩漏工具輸入內容。

## 功能需求 (FR)
FR-271-01：系統必須支援 `OTEL_LOG_TOOL_NAMES` 環境變數。
FR-271-02：設定後，OpenTelemetry 的 tool、`skill_activated` 與 `plugin_loaded` 事件必須記錄 MCP、技能與外掛名稱。
FR-271-03：記錄的事件不得包含工具輸入內容。

## 非功能需求 (NFR)
NFR-271-01：工具名稱記錄不得影響 OpenTelemetry 其他事件的正常運作。
NFR-271-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-271-01：設定 `OTEL_LOG_TOOL_NAMES` 後，OpenTelemetry 事件中包含 MCP、技能與外掛名稱。
AC-271-02：OpenTelemetry 事件不得包含工具輸入內容。

## 相依
- REQ-162 OTel 遙測（OpenTelemetry 遙測系統）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P3
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-162[REQ-162 OTel 遙測] --> REQ-271[REQ-271 OTEL_LOG_TOOL_NAMES 工具名稱記錄]
```

## 開放問題（待裁決）
- OQ-1：ommd 是否有 OpenTelemetry 遙測基礎設施，由 lead 裁決；若無，本 REQ 可標不適用。

## 變更紀錄
- 2026-12-18：新建，根據 Claude Code 2.1.352 changelog，定義 `OTEL_LOG_TOOL_NAMES` OpenTelemetry 工具名稱記錄需求。
