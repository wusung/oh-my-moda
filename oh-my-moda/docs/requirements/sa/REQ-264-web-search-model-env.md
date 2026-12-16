# REQ-264：CLAUDE_CODE_WEB_SEARCH_MODEL 環境變數

**狀態：** 草案（2026-12-17，SA）

## 功能描述
Claude Code 2.1.349 新增 `CLAUDE_CODE_WEB_SEARCH_MODEL` 環境變數，用於選擇執行網路搜尋並摘要結果的模型。

## Claude Code 行為（來源）
- Claude Code 2.1.349 changelog：「Added `CLAUDE_CODE_WEB_SEARCH_MODEL` to choose the model that runs web searches and summarizes the results」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為開發者，我希望能透過環境變數指定執行網路搜尋的模型，以便控制搜尋品質與成本。

## 功能需求 (FR)
FR-264-01：系統必須讀取 `CLAUDE_CODE_WEB_SEARCH_MODEL` 環境變數。
FR-264-02：環境變數所指定的模型必須用於執行網路搜尋並摘要結果。

## 非功能需求 (NFR)
NFR-264-01：未設定環境變數時，必須回退至預設搜尋模型。
NFR-264-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-264-01：設定 `CLAUDE_CODE_WEB_SEARCH_MODEL` 後，網路搜尋使用指定模型。
AC-264-02：未設定時，網路搜尋使用預設模型。

## 相依
- REQ-012 非互動模式（-p / 輸出格式）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P3
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-012[REQ-012 非互動模式] --> REQ-264[REQ-264 Web Search Model 環境變數]
```

## 開放問題（待裁決）- 已裁決（Lead，2026-12-17）
- OQ-1：ommd 是否有網路搜尋功能。
  - **裁決：ommd 沒有網路搜尋功能。** 現有僅有 `webfetch` 工具（crates/oh-my-moda-agent/src/tool/webfetch.rs：針對指定 URL 下載內容），非搜尋引擎搜尋＋摘要；無 `CLAUDE_CODE_WEB_SEARCH_MODEL` 環境變數讀取，無搜尋模型選擇機制。本 REQ (REQ-264 / SA-270) 標「不適用（N/A）」。若未來需加入網路搜尋，由 PM 另提需求並新增搜尋模型選擇與回退機制。
  - 實作由 moda swe 執行，不派 swe-ommd；不需通知 coordinator。

## 變更紀錄
- 2026-12-17：新建，根據 Claude Code 2.1.349 changelog，定義 CLAUDE_CODE_WEB_SEARCH_MODEL 環境變數需求。
