# REQ-256：閘道與 Bedrock／Vertex／Foundry 400 錯誤恢復

**狀態：** 草案（2026-12-15，SA）

## 功能描述
從閘道與 Bedrock、Google Cloud、Claude apps gateway 上的不明 400 錯誤恢復時，Claude Code 先重試一次，接著關閉選用 API 功能，直到使用者執行 `/clear`。

## Claude Code 行為（來源）
- Claude Code 2.1.347 changelog：「Changed recovery from unexplained 400 errors behind gateways and on Bedrock, Vertex and Foundry: Claude Code retries once, then turns off optional API features until `/clear`」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為使用閘道或雲端模型（Bedrock／Vertex／Foundry）的使用者，我希望在遇到不明 400 錯誤時系統能自動重試一次，並在失敗時降級至停用選用功能，以便我透過 `/clear` 恢復。

## 功能需求 (FR)
FR-256-01：系統必須在閘道與 Bedrock／Vertex／Foundry 遇到不明 400 錯誤時重試一次。
FR-256-02：重試仍失敗時，系統必須關閉選用 API 功能。
FR-256-03：選用功能關閉後，使用者執行 `/clear` 即可恢復。

## 非功能需求 (NFR)
NFR-256-01：重試行為不得導致重複計費或重複副作用。
NFR-256-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-256-01：遇到不明 400 錯誤時，系統應重試一次。
AC-256-02：重試失敗後，選用 API 功能應關閉，直到 `/clear` 執行。

## 相依
- REQ-162 OTel 遙測（若需追蹤 400 錯誤與重試）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-162[REQ-162 OTel 遙測] --> REQ-256[REQ-256 400 錯誤恢復]
```

## 開放問題（待裁決）
- OQ-1：哪些 API 功能屬「選用功能」，由 lead 裁決。

## 變更紀錄
- 2026-12-15：新建，根據 Claude Code 2.1.347 changelog，定義 400 錯誤恢復需求。