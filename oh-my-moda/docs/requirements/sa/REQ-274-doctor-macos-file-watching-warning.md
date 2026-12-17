# REQ-274：`/doctor` 與 `claude doctor` macOS 檔案監視記憶體與 shell 啟動慢警告

**狀態：** 草案（2026-12-18，SA）

## 功能描述
Claude Code 2.1.352 新增 `/doctor` 與 `claude doctor` 警告：當 macOS 的檔案監視服務使用過多記憶體，或使用者的 shell 在沒有啟動檔案的情況下啟動緩慢時，發出警告。

## Claude Code 行為（來源）
- Claude Code 2.1.352 changelog：「Added warnings to `/doctor` and `claude doctor` when macOS's file-watching service uses too much memory or your shell is slow to start even without its startup files」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為 macOS 使用者，我希望 `/doctor` 能在檔案監視服務耗用過多記憶體或 shell 啟動緩慢時發出警告，以便我排除效能問題。

## 功能需求 (FR)
FR-274-01：系統必須在 `/doctor` 與 `claude doctor` 中檢查 macOS 檔案監視服務記憶體使用。
FR-274-02：當檔案監視服務記憶體使用過多時，必須顯示警告。
FR-274-03：系統必須檢查 shell 在沒有啟動檔案的情況下啟動是否緩慢。
FR-274-04：當 shell 啟動緩慢時，必須顯示警告。

## 非功能需求 (NFR)
NFR-274-01：警告不得阻止 `/doctor` 正常完成。
NFR-274-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-274-01：macOS 檔案監視服務記憶體使用過多時，`/doctor` 必須顯示警告。
AC-274-02：shell 在沒有啟動檔案的情況下啟動緩慢時，`/doctor` 必須顯示警告。

## 相依
- REQ-065 doctor 命令（`claude doctor` 診斷工具）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P3
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-065[REQ-065 doctor 命令] --> REQ-274[REQ-274 /doctor macOS 檔案監視與 shell 啟動警告]
```

## 開放問題（待裁決）
- OQ-1：ommd 是否有 `/doctor` 診斷命令實作，由 lead 裁決；若無，本 REQ 可標不適用。

## 變更紀錄
- 2026-12-18：新建，根據 Claude Code 2.1.352 changelog，定義 `/doctor` 與 `claude doctor` macOS 檔案監視記憶體與 shell 啟動慢警告需求。
