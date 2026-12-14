# REQ-257：首回應逾時改為 5 分鐘

**狀態：** 草案（2026-12-15，SA）

## 功能描述
自訂基礎 URL、閘道、Bedrock、Vertex 與 Foundry 的首回應等待，改為 5 分鐘結束（此前為 5 至 6 分鐘）。如需更長等待，提升 `CLAUDE_STREAM_IDLE_TIMEOUT_MS`。

## Claude Code 行為（來源）
- Claude Code 2.1.347 changelog：「Changed the wait for a first response on custom base URLs, gateways, Bedrock, Vertex and Foundry to end at 5 minutes instead of 5 to 6. To wait longer, raise `CLAUDE_STREAM_IDLE_TIMEOUT_MS`」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為使用自訂基礎 URL、閘道或雲端模型的使用者，我希望首回應等待在固定 5 分鐘後結束，並能透過環境變數延長等待時間。

## 功能需求 (FR)
FR-257-01：自訂基礎 URL 的首回應等待必須在 5 分鐘後結束。
FR-257-02：閘道的首回應等待必須在 5 分鐘後結束。
FR-257-03：Bedrock、Vertex 與 Foundry 的首回應等待必須在 5 分鐘後結束。
FR-257-04：使用者必須能透過 `CLAUDE_STREAM_IDLE_TIMEOUT_MS` 延長等待時間。

## 非功能需求 (NFR)
NFR-257-01：逾時行為變更須在升級文件說明。
NFR-257-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-257-01：首回應等待應在 5 分鐘後結束（非 5 至 6 分鐘）。
AC-257-02：設定 `CLAUDE_STREAM_IDLE_TIMEOUT_MS` 後，等待時間應隨之延長。

## 相依
- REQ-162 OTel 遙測（若需追蹤逾時）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-162[REQ-162 OTel 遙測] --> REQ-257[REQ-257 首回應逾時 5 分鐘]
```

## 開放問題（待裁決）
- OQ-1：ommd 是否已有串流首回應逾時機制，由 lead 裁決。

## 變更紀錄
- 2026-12-15：新建，根據 Claude Code 2.1.347 changelog，定義首回應逾時 5 分鐘需求。