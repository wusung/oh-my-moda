# REQ-247：Bedrock 與 Vertex 區域／模型設定警告

**狀態：** 草案（2026-12-12，SA）

## 功能描述
當使用者透過 Amazon Bedrock 或 Google Cloud Vertex AI 連接模型時，ommd 應在區域設定與所選模型不匹配，或只有部分模型設定具有特定標記（例如 `[1m]`）時，顯示警告。這協助使用者避免因區域錯誤導致模型請求失敗。

## Claude Code 行為（來源）
Claude Code 2.1.345 新增：「Added warnings on Bedrock and Vertex when your region settings don't fit your model, or when only some of your model settings have `[1m]`」。

來源：https://code.claude.com/docs/en/changelog（2.1.345 段落）

## 使用者故事
作為使用 Bedrock 或 Vertex AI 作為模型後端的企業開發者，我希望 ommd 在我的區域設定與選擇的模型不相容時提前警告，避免請求失敗後才發現問題。

## 功能需求 (FR)
FR-247-01：當模型提供者為 Bedrock 或 Vertex 時，ommd 應檢查區域設定與模型是否相容。
FR-247-02：若區域不相容，ommd 應在啟動或首次請求前顯示警告訊息，說明區域與模型的不匹配。
FR-247-03：若只有部分模型設定具有特定標記（例如 `[1m]`），ommd 應顯示相應警告。
FR-247-04：警告不應阻止請求發送，僅提示使用者。

## 非功能需求 (NFR)
NFR-247-01：警告訊息應明確指出問題區域與建議動作。
NFR-247-02：此檢查僅在 Bedrock／Vertex 提供者下啟用，不影響其他模型端點。

## 驗收條件（可測試）
AC-247-01：設定 Bedrock 提供者並指定該區域不支援的模型時，ommd 應顯示區域不匹配警告，但仍允許使用者繼續。
AC-247-02：使用非 Bedrock／Vertex 提供者時，不應出現此區域警告。

## 相依
- REQ-029-model（模型選擇）
- REQ-103-cloud（Cloud 功能）

## 建議里程碑
M3

## 開放問題
- OQ-1: 區域與模型的相容性清單由誰維護（ommd 端或 moda 平台端）？
- OQ-2: 警告是否應僅顯示一次，還是每次啟動皆顯示？
