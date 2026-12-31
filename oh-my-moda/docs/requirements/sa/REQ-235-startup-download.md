# 功能描述
啟動下載 (--startup-download)：Download startup files【來源: ommd --help】

# Claude Code 行為（含來源）
基於 `ommd --help` 顯示，--startup-download 選項用於下載啟動檔案。

# 使用者故事
作為一個希望在啟動時自動載入特定設定或腳本的開發者，我希望能使用 --startup-download 旗標來指定要下載的檔案，這樣我在啟動 ommd 時就能自動獲取所需的資源。

# 功能需求 (FR)
FR-235-01: 系統必須實作 --startup-download 選項。
FR-235-02: --startup-download 選項必須接受一個或多個檔案規格作為參數。
FR-235-03: 每個檔案規格必須遵循 file_id:relative_path 格式。
FR-235-04: 系統必須在啟動時從模型端點下載指定的檔案並儲存至指定的相對路徑。
FR-235-05: 系統必須在下載完成後才開始正常的互動會話。

# 非功能需求
NFR-235-01: --startup-download 選項應該在合理時間內完成下載。
NFR-235-02: --startup-download 選項應該適當處理錯誤情況（例如，網路失效、檔案不存在）並提供有意義的錯誤訊息。
NFR-235-03: --startup-download 選項應該支援同時下載多個檔案。
NFR-235-04: --startup-download 選項應該遵守既有的權限模式（若適用於檔案寫入）。

# 驗收條件（可測試）
AC-235-01: 給定一個有效的檔案規格 (例如，file_abc:doc.txt)，使用 ommd --startup-download file_abc:doc.txt 應該能夠從模型端點下載該檔案並儲存至目前目錄的 doc.txt。
AC-235-02: 給定多個有效的檔案規格，使用 ommd --startup-download 應該能夠下載所有指定的檔案。
AC-235-03: 給定一個無效的檔案規格，使用 ommd --startup-download 應該返回明確的錯誤訊息。
AC-235-04: --startup-download 選項應該在其他啟動選項之前處理完成。

# 相依
- 網路存取層（必須能夠從模型端點下載檔案）
- 檔案系統存取層（必須能夠在指定路徑建立和寫入檔案）
- 模型端點整合（必須能夠解析 file_id 並從適當的端點下載內容）

# 建議里程碑
M1 - 這是一個核心功能，應該在實作的最初階段就完成。

# 開放問題
- --startup-download 選項應該如何處理下載失敗時的回退機制？
- 是否應該提供選項來指定下載的超時時間？
- --startup-download 選項應該如何與 existing --settings 或 --plugin-dir 選項互動？

# 2026-12-31 D-356 處置：移除（取代本文 FR、AC）

- CC 沒有 `--startup-download`（CC 2.1.358 實測：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/d-356/out/startup.txt`：unknown option，rc=1）。「Files to download at startup」是 CC `--file <specs...>` 的說明文字，ommd 已有 `--file`。
- ommd 現況：只下載一張 logo 後結束（`cli/src/startup.rs` `run_startup_download`）。
- 移除旗標與 `run_startup_download`、相關代理檢查條件。AC：`ommd --startup-download` → 未知參數、非 0；`--file` 行為不變。
