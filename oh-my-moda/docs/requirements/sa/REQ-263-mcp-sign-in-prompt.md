# REQ-263：MCP 伺服器與連接器登入提示

**狀態：** 草案（2026-12-17，SA）

## 功能描述
Claude Code 2.1.349 新增當 MCP 伺服器或 claude.ai 連接器在工具呼叫期間要求驗證時的登入提示，讓使用者在工具呼叫流程中完成身份驗證。

## Claude Code 行為（來源）
- Claude Code 2.1.349 changelog：「Added a sign-in prompt when an MCP server or a claude.ai connector asks for authentication during a tool call」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為使用 MCP 伺服器或 claude.ai 連接器的開發者，我希望在工具呼叫需要驗證時能收到登入提示，以便完成身份驗證並繼續使用工具。

## 功能需求 (FR)
FR-263-01：當 MCP 伺服器或 claude.ai 連接器在工具呼叫期間要求驗證時，系統必須顯示登入提示。
FR-263-02：登入提示必須在工具呼叫流程中呈現，不阻塞其他獨立操作。

## 非功能需求 (NFR)
NFR-263-01：登入提示不得影響不需要驗證的 MCP 工具呼叫。
NFR-263-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-263-01：MCP 伺服器要求驗證時，必須顯示登入提示。
AC-263-02：完成登入後，相關工具呼叫必須能繼續執行。

## 相依
- REQ-005 MCP（Model Context Protocol）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-005[REQ-005 MCP] --> REQ-263[REQ-263 MCP 登入提示]
```

## 開放問題（待裁決）- 已裁決（Lead，2026-12-17）
- OQ-1：登入提示的 UI 型式（終端機提示 vs 彈出視窗）。
  - **裁決：終端機提示（terminal prompt）。** 既有 MCP OAuth 流程（crates/oh-my-moda-cli/src/commands/mcp/login.rs：印出授權 URL，從 stdin 讀取重新導向 URL）與 device code flow（crates/oh-my-moda-agent/src/device_code_flow.rs：印出指示碼與等待訊息）均為終端機提示。omod 是終端機 CLI 工具，不具備彈出視窗機制；終端機提示亦可在非互動模式（-p）透過管線輸入處理，與現有實作一致。
  - 實作由 moda swe 執行，不派 swe-ommd；不需通知 coordinator。

## 變更紀錄
- 2026-12-17：新建，根據 Claude Code 2.1.349 changelog，定義 MCP 伺服器與連接器登入提示需求。
