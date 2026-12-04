# 功能描述
Chrome 模式選項 (--chrome) 允許使用者在 Chrome 瀏覽器中啟動 Claude Code 介面，提供圖形化的使用體驗，支援網頁端的即時互動與視覺化功能。

# Claude Code 行為（含來源）
基於 `claude --help` 顯示的選項：
- `--chrome`: 於 Chrome 瀏覽器中開啟 Claude Code 介面（包括 UI、編輯器與即時回饋）【來源: claude --help】{: .claude-help}

# 使用者故事
作為一名開發者，我想要在 Chrome 瀏覽器中使用 Claude Code，這樣我可以利用瀏覽器的 UI 功能、插件支援與更大的螢幕空間進行編輯與對話，而不必僅限於終端機介面。

# 功能需求 (FR)
FR-024-01: 系統必須接受 `--chrome` 選項以在 Chrome 中啟動 UI。
FR-024-02: 當啟用 `--chrome` 時，系統應自動開啟預設 Chrome 瀏覽器並載入 Claude Code 前端介面 URL。
FR-024-03: 若未安裝 Chrome，系統必須提供清晰的錯誤訊息與安裝指引。
FR-024-04: Chrome 模式必須支援與其它選項（如 `--verbose`、`--print`）共存，保持功能完整。

# 非功能需求
NFR-024-01: 啟動 Chrome 模式不應顯著增加啟動時間。
NFR-024-02: 系統應提供文件說明如何在不同作業系統上配置 Chrome 路徑。
NFR-024-03: 與 Chrome 的整合應保持安全，避免執行任意程式碼。

# 驗收條件（可測試）
AC-024-01: 執行 `claude --chrome --print "test"` 時，系統應自動開啟 Chrome 並顯示測試輸出。
AC-024-02: 在無 Chrome 環境下執行 `--chrome` 時，系統應返回明確的錯誤訊息指出缺少瀏覽器。
AC-024-03: 結合 `--chrome` 與 `--verbose` 時，系統仍應正常啟動 Chrome 並顯示詳細日誌。
AC-024-04: 結合 `--chrome` 與 `--session-id <uuid>` 時，系統應在 Chrome 中恢復指定會話。

# 相依
- 瀏覽器啟動管理系統（必須能檢測並呼叫 Chrome）
- UI 前端服務（必須在本機或遠端提供可供 Chrome 連線的 UI）
- 設定管理系統（允許指定自訂 Chrome 路徑）

# 建議里程碑
M1 - 基本的 Chrome 啟動功能於初始階段完成，支援 `--chrome` 開啟預設 UI。

# 開放問題
- 若使用者希望自訂 Chrome 執行檔路徑或使用其他 Chromium 系列瀏覽器，系統應如何支援？
- Chrome 模式下的安全性如何確保，防止惡意腳本注入？
- UI 前端的部署方式（本地伺服器 vs 雲端）對 Chrome 模式有何影響？