# REQ-273：`CLAUDE_CONFIG_DIR` 以 `~` 開頭警告

**狀態：** 草案（2026-12-18，SA）

## 功能描述
Claude Code 2.1.352 新增啟動警告：當 `CLAUDE_CONFIG_DIR` 以 `~` 開頭時，提示該路徑不會被展開，因此每個專案會取得其自己的設定資料夾。

## Claude Code 行為（來源）
- Claude Code 2.1.352 changelog：「Added a warning at startup when `CLAUDE_CONFIG_DIR` starts with `~`: it isn't expanded, so each project gets its own config folder」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為設定 `CLAUDE_CONFIG_DIR` 的使用者，我希望當路徑以 `~` 開頭時收到啟動警告，以便了解該路徑不會被展開，避免每個專案意外取得獨立設定資料夾。

## 功能需求 (FR)
FR-273-01：系統必須在啟動時檢查 `CLAUDE_CONFIG_DIR` 是否以 `~` 開頭。
FR-273-02：若以 `~` 開頭，必須顯示警告說明路徑不會被展開，每個專案會取得其自己的設定資料夾。

## 非功能需求 (NFR)
NFR-273-01：警告不得阻止 Claude Code 啟動。
NFR-273-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-273-01：設定 `CLAUDE_CONFIG_DIR=~/.claude` 啟動時，必須顯示關於 `~` 不會被展開的警告。
AC-273-02：設定絕對路徑（如 `/home/user/.claude`）啟動時，不得顯示此警告。

## 相依
- REQ-011 設定檔層級（`CLAUDE_CONFIG_DIR` 設定來源）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P3
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-011[REQ-011 設定檔層級] --> REQ-273[REQ-273 CLAUDE_CONFIG_DIR 以 ~ 開頭警告]
```

## 開放問題（待裁決）
- OQ-1：ommd 是否支援 `CLAUDE_CONFIG_DIR` 環境變數，由 lead 裁決；若無，本 REQ 可標不適用。

## 變更紀錄
- 2026-12-18：新建，根據 Claude Code 2.1.352 changelog，定義 `CLAUDE_CONFIG_DIR` 以 `~` 開頭警告需求。
