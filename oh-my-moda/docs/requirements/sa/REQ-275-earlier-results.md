# REQ-275：`claude -p --output-format json` earlier_results

**狀態：** 草案（2026-12-19，SA）

## 功能描述
Claude Code 2.1.353 新增 `earlier_results` 至 `claude -p --output-format json`：當背景工作啟動另一個 turn 時，輸出會包含 earlier turns 的答案，讓非互動模式能取得先前對話的結果。

## Claude Code 行為（來源）
- Claude Code 2.1.353 changelog：「Added `earlier_results` to `claude -p --output-format json`: the answers of earlier turns, when background work starts another turn」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為使用非互動模式（`claude -p` / `--print`）的開發者，我希望 JSON 輸出中包含 earlier turns 的答案，以便在背景工作啟動新 turn 時仍能取得先前對話結果，不需重複查詢。

## 功能需求 (FR)
FR-275-01：系統必須支援 `claude -p --output-format json` 輸出 `earlier_results` 欄位。
FR-275-02：當背景工作啟動另一個 turn 時，`earlier_results` 必須包含 earlier turns 的答案。
FR-275-03：未啟動背景工作或無 earlier turns 時，`earlier_results` 為空或省略。

## 非功能需求 (NFR)
NFR-275-01：`earlier_results` 不得影響 `--output-format json` 的其他欄位與結構。
NFR-275-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-275-01：`claude -p --output-format json` 輸出包含 `earlier_results` 欄位。
AC-275-02：背景工作啟動新 turn 時，`earlier_results` 包含 earlier turns 的答案。

## 相依
- REQ-012-non-interactive（-p / 輸出格式）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P3
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-012[REQ-012 非互動模式] --> REQ-275[REQ-275 claude -p --output-format json earlier_results]
```

## 開放問題（待裁決）
- OQ-1：ommd 非互動模式是否已支援背景工作與多 turn 輸出，由 lead 裁決；若無，本 REQ 可標不適用。

## 變更紀錄
- 2026-12-19：新建，根據 Claude Code 2.1.353 changelog，定義 `claude -p --output-format json` earlier_results 需求。
