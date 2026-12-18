# REQ-272：`/claude-api` 技能支援 Rust

**狀態：** 草案（2026-12-18，SA）

## 功能描述
Claude Code 2.1.352 為 `/claude-api` 技能新增 Rust 支援：在 Rust 專案中，Claude 現在使用 Anthropic SDK for Rust，而非建議使用 cURL。

## Claude Code 行為（來源）
- Claude Code 2.1.352 changelog：「Added Rust to the `/claude-api` skill: in Rust projects, Claude now uses the Anthropic SDK for Rust instead of suggesting cURL」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為 Rust 開發者，我希望在 Claude 使用 `/claude-api` 技能協助我時，能直接獲得 Anthropic SDK for Rust 的程式碼範例，而非 cURL 指令，以便更自然地整合到 Rust 專案中。

## 功能需求 (FR)
FR-272-01：系統必須在 `/claude-api` 技能中偵測 Rust 專案。
FR-272-02：在 Rust 專案中，`/claude-api` 技能必須使用 Anthropic SDK for Rust 提供程式碼範例。
FR-272-03：在 Rust 專案中，不得預設建議使用 cURL。

## 非功能需求 (NFR)
NFR-272-01：Rust 支援不得影響 `/claude-api` 技能在其他語言專案中的行為。
NFR-272-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-272-01：在 Rust 專案中，`/claude-api` 技能提供 Anthropic SDK for Rust 程式碼範例。
AC-272-02：在 Rust 專案中，`/claude-api` 技能不預設建議使用 cURL。

## 相依
- REQ-006 skills（技能系統）
- REQ-007 skills 命令（`/claude-api` 作為技能）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P3
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-006[REQ-006 skills] --> REQ-272[REQ-272 /claude-api 技能支援 Rust]
    REQ-007[REQ-007 skills 命令] --> REQ-272
```

## 開放問題（待裁決）
- OQ-1：ommd 是否有 `/claude-api` 技能實作，由 lead 裁決；若無，本 REQ 可標不適用。

## 變更紀錄
- 2026-12-18：新建，根據 Claude Code 2.1.352 changelog，定義 `/claude-api` 技能 Rust 支援需求。
