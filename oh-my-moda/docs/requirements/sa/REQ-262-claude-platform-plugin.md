# REQ-262：Claude Platform 內建外掛

**狀態：** 草案（2026-12-17，SA）

## 功能描述
Claude Code 2.1.349 新增 Claude Platform，一個內建外掛，在開發時搜尋 Claude API 文件。預設在 Pro、Max、Ultra 的互動終端機工作階段中啟用，可在 `/plugin` 中關閉。

## Claude Code 行為（來源）
- Claude Code 2.1.349 changelog：「Added Claude Platform, a built-in plugin that searches the Claude API docs as you build, on Pro, Max and Ultra in interactive terminal sessions; turn it off in `/plugin`」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為開發者，我希望 Claude Code 內建一個搜尋 Claude API 文件的外掛，在編寫程式時能即時查到相關文件，且可隨時關閉。

## 功能需求 (FR)
FR-262-01：系統必須提供內建外掛，能在開發時搜尋 Claude API 文件。
FR-262-02：內建外掛預設在互動終端機工作階段中啟用。
FR-262-03：使用者必須能在 `/plugin` 介面中關閉該外掛。

## 非功能需求 (NFR)
NFR-262-01：內建外掛不得干擾其他外掛的正常載入與運行。
NFR-262-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-262-01：Claude Platform 內建外掛可在 `/plugin` 中開啟／關閉。
AC-262-02：啟用後，外掛能搜尋 Claude API 文件並回傳結果。

## 相依
- REQ-006 skills（外掛／技能系統）
- REQ-007 skills 命令（`/plugin` 介面）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-006[REQ-006 skills] --> REQ-262[REQ-262 Claude Platform 內建外掛]
    REQ-007[REQ-007 /plugin 介面] --> REQ-262
```

## 開放問題（待裁決）- 已裁決（Lead，2026-12-17）
- OQ-1：Claude Platform 的文件來源是否僅限 Claude API 文件。
  - **裁決：僅限 Claude API 文件。** 依產品原則「對標 Claude Code」，Claude Platform 是「在開發時搜尋 Claude API 文件」的內建外掛（REQ-262 功能描述與 changelog 來源皆明確指向 Claude API 文件）。文件來源不擴充至其他文件集；若未來需擴充，由 PM 另提需求。
  - 實作由 moda swe 執行，不派 swe-ommd；不需通知 coordinator。

## 變更紀錄
- 2026-12-17：新建，根據 Claude Code 2.1.349 changelog，定義 Claude Platform 內建外掛需求。
