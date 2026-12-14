# REQ-254：`/logout` 與 `claude auth logout` MCP 撤銷警告

**狀態：** 草案（2026-12-15，SA）

## 功能描述
`/logout` 與 `claude auth logout` 會顯示警告，點出無法撤銷的 MCP 伺服器登入名稱。

## Claude Code 行為（來源）
- Claude Code 2.1.347 changelog：「Added a warning to `/logout` and `claude auth logout` that names the MCP server logins that could not be revoked」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為使用 MCP 伺服器的使用者，我希望在登出時知道哪些 MCP 伺服器登入無法被撤銷，以便手動處理。

## 功能需求 (FR)
FR-254-01：`/logout` 必須在登出時顯示無法撤銷的 MCP 伺服器登入名稱警告。
FR-254-02：`claude auth logout` 必須在登出時顯示無法撤銷的 MCP 伺服器登入名稱警告。

## 非功能需求 (NFR)
NFR-254-01：警告僅列出確實無法撤銷的 MCP 伺服器登入。
NFR-254-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-254-01：`/logout` 執行後，應顯示無法撤銷的 MCP 伺服器登入名稱（若有）。
AC-254-02：`claude auth logout` 執行後，應顯示無法撤銷的 MCP 伺服器登入名稱（若有）。

## 相依
- REQ-181 MCP 登入管理（若存在）
- REQ-063 plugin 命令（若涉及 plugin）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-181[REQ-181 MCP 登入管理] --> REQ-254[REQ-254 /logout MCP 撤銷警告]
```

## 開放問題（待裁決）
- OQ-1：ommd 是否已實作 MCP 伺服器登入撤銷機制？

## 變更紀錄
- 2026-12-15：新建，根據 Claude Code 2.1.347 changelog，定義 `/logout` 與 `claude auth logout` MCP 撤銷警告需求。