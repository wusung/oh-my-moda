# REQ-259：`rm` 檢查的 PATH 變更

**狀態：** 草案（2026-12-15，SA）

## 功能描述
Claude 的 `PATH` 針對新的 `rm` 檢查進行變更：若 Bazel 8 或以下版本在 Claude 與使用者輪替時重建，須在其設定中設定 `--action_env=PATH=<your PATH>` 與 `--host_action_env=PATH=<your PATH>`。

## Claude Code 行為（來源）
- Claude Code 2.1.347 changelog：「Changed Claude's `PATH` for the new `rm` check: if Bazel 8 or earlier rebuilds as you and Claude take turns, set `--action_env=PATH=<your PATH>` and `--host_action_env=PATH=<your PATH>` in its config」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為使用 Bazel 8 或以下版本的開發者，我希望能在 Bazel 設定中明確指定 PATH，以確保 `rm` 檢查在 Claude 輪替時正常運作。

## 功能需求 (FR)
FR-259-01：系統必須針對新的 `rm` 檢查調整 Claude 的 `PATH`。
FR-259-02：Bazel 8 或以下重建時，使用者必須能透過 `--action_env=PATH` 與 `--host_action_env=PATH` 設定 PATH。

## 非功能需求 (NFR)
NFR-259-01：`rm` 檢查不得因 `PATH` 誤植而刪除錯誤檔案。
NFR-259-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-259-01：`rm` 檢查應使用經過調整的 `PATH`。
AC-259-02：Bazel 重建時，使用者應能透過 `--action_env=PATH` 與 `--host_action_env=PATH` 指定 PATH。

## 相依
- REQ-248 安全拒絕界限（`rm` 拒絕 home／磁碟檢查）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-248[REQ-248 安全拒絕界限] --> REQ-259[REQ-259 rm 檢查 PATH]
```

## 開放問題（待裁決）
- OQ-1：ommd 是否有 `rm` 檢查機制，由 lead 裁決。

## 變更紀錄
- 2026-12-15：新建，根據 Claude Code 2.1.347 changelog，定義 `rm` 檢查 PATH 變更需求。