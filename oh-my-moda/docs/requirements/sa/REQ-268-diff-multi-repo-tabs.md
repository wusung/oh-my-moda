# REQ-268：`/diff` 支援多個儲存庫分頁

**狀態：** 草案（2026-12-18，SA）

## 功能描述
Claude Code 2.1.352 新增 `/diff` 對工作階段中各儲存庫的分頁支援，例如使用 `/add-dir` 新增的儲存庫，以及在含多個儲存庫的資料夾中啟動的工作階段支援 `/diff`。

## Claude Code 行為（來源）
- Claude Code 2.1.352 changelog：「Added tabs to `/diff` for your session's repositories, such as one added with `/add-dir`, and `/diff` support for sessions started in a folder that holds several repositories」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為在多個儲存庫中工作的開發者，我希望 `/diff` 能以分頁方式顯示各儲存庫的差異，方便在跨儲存庫工作階段中比較變更。

## 功能需求 (FR)
FR-268-01：系統必須在 `/diff` 中為工作階段中的各儲存庫提供分頁。
FR-268-02：系統必須支援在含多個儲存庫的資料夾中啟動的工作階段中使用 `/diff`。
FR-268-03：使用 `/add-dir` 新增的儲存庫必須出現在 `/diff` 分頁中。

## 非功能需求 (NFR)
NFR-268-01：多儲存庫分頁不得影響單一儲存庫 `/diff` 的正常運作。
NFR-268-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-268-01：工作階段包含多個儲存庫時，`/diff` 能以分頁顯示各儲存庫差異。
AC-268-02：使用 `/add-dir` 新增的儲存庫能出現在 `/diff` 分頁中。

## 相依
- REQ-015 add-dir（`/add-dir` 自訂存取目錄）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P3
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-015[REQ-015 add-dir] --> REQ-268[REQ-268 /diff 多個儲存庫分頁]
```

## 開放問題（待裁決）
- OQ-1：ommd 是否有多儲存庫工作階段機制，由 lead 裁決。

## 變更紀錄
- 2026-12-18：新建，根據 Claude Code 2.1.352 changelog，定義 `/diff` 支援多個儲存庫分頁需求。
