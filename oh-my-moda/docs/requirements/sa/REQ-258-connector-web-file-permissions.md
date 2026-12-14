# REQ-258：連接器與網頁儲存檔案權限

**狀態：** 草案（2026-12-15，SA）

## 功能描述
Claude 從連接器與網頁儲存的檔案（使用者已登入 Claude 時），在 macOS 與 Linux 上僅本人可讀，macOS 與 Windows 會將其標記為已下載。

## Claude Code 行為（來源）
- Claude Code 2.1.347 changelog：「Changed files that Claude saves from connectors and the web, when you're signed in to Claude: only you can read them on macOS and Linux, and macOS and Windows mark them as downloaded」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為從連接器或網頁儲存檔案的使用者，我希望儲存的檔案僅本人可讀，並在 macOS／Windows 上標記為已下載，以保護檔案隱私。

## 功能需求 (FR)
FR-258-01：從連接器儲存的檔案，在 macOS 與 Linux 上必須僅本人可讀。
FR-258-02：從網頁儲存的檔案，在 macOS 與 Linux 上必須僅本人可讀。
FR-258-03：在 macOS 與 Windows 上，上述檔案必須標記為已下載。

## 非功能需求 (NFR)
NFR-258-01：權限變更不得影響非連接器／網頁來源的檔案。
NFR-258-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-258-01：連接器儲存檔案在 macOS／Linux 上應僅本人可讀。
AC-258-02：網頁儲存檔案在 macOS／Linux 上應僅本人可讀。
AC-258-03：上述檔案在 macOS／Windows 上應標記為已下載。

## 相依
- REQ-093 Artifact 搜尋（若涉及連接器檔案）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-093[REQ-093 Artifact 搜尋] --> REQ-258[REQ-258 連接器與網頁檔案權限]
```

## 開放問題（待裁決）
- OQ-1：ommd 是否有連接器／網頁檔案儲存機制，由 lead 裁決。

## 變更紀錄
- 2026-12-15：新建，根據 Claude Code 2.1.347 changelog，定義連接器與網頁儲存檔案權限需求。