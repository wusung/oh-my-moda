# REQ-266：MCP 工具參數級 deny/ask 規則

**狀態：** 草案（2026-12-18，SA）

## 功能描述
Claude Code 2.1.352 新增設定檔支援對單一 MCP 工具參數的 deny 與 ask 規則，例如 `mcp__github__create_pull_request(repo:acme*)`，允許更細緻的 MCP 工具呼叫權限控管。

## Claude Code 行為（來源）
- Claude Code 2.1.352 changelog：「Added support in settings files for deny and ask rules on one parameter of an MCP tool, such as `mcp__github__create_pull_request(repo:acme*)`」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為使用 MCP 工具的開發者，我希望能針對特定 MCP 工具的特定參數設定拒絕或詢問規則，以便更精確地控管哪些操作需要權限確認。

## 功能需求 (FR)
FR-266-01：系統必須支援設定檔中對單一 MCP 工具參數的 deny 與 ask 規則。
FR-266-02：規則格式必須支援 `mcp__<server>__<tool>(<param>:<pattern>)` 語法。
FR-266-03：符合規則的 MCP 工具呼叫必須被拒絕或提示使用者確認。

## 非功能需求 (NFR)
NFR-266-01：參數級規則不得影響現有整體 MCP 工具層級的 deny/ask 規則。
NFR-266-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-266-01：設定 `mcp__github__create_pull_request(repo:acme*)` 的 deny 規則後，符合條件的 MCP 工具呼叫被拒絕。
AC-266-02：設定 ask 規則後，符合條件的 MCP 工具呼叫提示使用者確認。

## 相依
- REQ-005 MCP（Model Context Protocol）
- REQ-153 權限規則（權限規則系統）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-005[REQ-005 MCP] --> REQ-266[REQ-266 MCP 工具參數級 deny/ask 規則]
    REQ-153[REQ-153 權限規則] --> REQ-266
```

## 開放問題（待裁決）
- OQ-1：ommd 權限規則系統是否支援參數層級 pattern matching，由 lead 裁決。

## 變更紀錄
- 2026-12-18：新建，根據 Claude Code 2.1.352 changelog，定義 MCP 工具參數級 deny/ask 規則需求。
