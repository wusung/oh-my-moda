# REQ-270：Claude Models on Google Cloud 的 fast mode

**狀態：** 草案（2026-12-18，SA）

## 功能描述
Claude Code 2.1.352 在 Claude Models on Google Cloud（Anthropic 受管理）上啟用 fast mode（`/fast`），適用於 Opus 5.5 與最新 Fable，Claude Desktop 除外；若被拒絕則回退至標準速度。

## Claude Code 行為（來源）
- Claude Code 2.1.352 changelog：「Added fast mode (`/fast`) on Claude Models on Google Cloud (Anthropic managed), except in Claude Desktop, for Opus 5.5 and the newest Fable; it falls back to standard speed if refused」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為使用 Claude Models on Google Cloud 的開發者，我希望能在支援的模型上使用 fast mode 獲得更快回應，並在被拒絕時自動回退至標準速度。

## 功能需求 (FR)
FR-270-01：系統必須在 Claude Models on Google Cloud 上支援 `/fast` 快速模式。
FR-270-02：快速模式必須適用於 Opus 5.5 與最新 Fable 模型。
FR-270-03：Claude Desktop 環境不得啟用此快速模式。
FR-270-04：當快速模式被拒絕時，必須回退至標準速度。

## 非功能需求 (NFR)
NFR-270-01：快速模式不得影響非 Google Cloud 環境的模型行為。
NFR-270-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-270-01：在 Claude Models on Google Cloud 上，Opus 5.5 與最新 Fable 支援 `/fast` 快速模式。
AC-270-02：快速模式被拒絕時，系統自動回退至標準速度。

## 相依
- REQ-085 快速模式（fast mode 基礎）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P3
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-085[REQ-085 快速模式] --> REQ-270[REQ-270 Claude Models on Google Cloud 的 fast mode]
```

## 開放問題（待裁決）
- OQ-1：ommd 是否有 Google Cloud 模型提供者整合，由 lead 裁決；若無，本 REQ 可標不適用。

## 變更紀錄
- 2026-12-18：新建，根據 Claude Code 2.1.352 changelog，定義 Claude Models on Google Cloud 的 fast mode 需求。
