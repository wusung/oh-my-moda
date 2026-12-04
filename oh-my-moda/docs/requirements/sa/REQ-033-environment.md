# 功能說明
`--environment <env_id>` 允許使用者指定自己推向的雲端環境 ID，以在 CLI 執行時建立或切換至對應的測試或部署環境。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `--environment <environment_id>`：建立或切換至使用者提供的環境 ID，以供後續指令在該環境中執行。{: .claude-help}

# 使用者故事
作為開發者，我需要在 CI 或本地測試時指定自建的雲端環境，確保指令在正確的資源上下文中執行，避免影響共用環境。

# 功能需求 (FR)
- FR-033-01：系統必須接受 `--environment <env_id>` 參數，並在執行時切換至該環境。
- FR-033-02：若指定的 `env_id` 不存在，系統必須回報錯誤訊息並中止執行。
- FR-033-03：環境切換成功時，必須在日誌中顯示所使用的環境 ID。

# 非功能需求 (NFR)
- NFR-033-01：環境切換的延遲不得超過 2 秒。
- NFR-033-02：錯誤訊息必須清晰且具備可機器解析的格式（例如 `Error: environment "<id>" not found`）。

# 驗收條件（可測試）
- AC-033-01：執行 `ommd --environment test-env --print "test"` 時，系統應在輸出中包含 `Using environment: test-env` 並正常執行後續指令。
- AC-033-02：執行 `ommd --environment unknown --print "test"` 時，系統應回報 `Error: environment "unknown" not found` 並以非零退出碼結束。

# 相依
- 雲端環境管理 API（建立／切換／查詢自建環境）
- 驗證與憑證管理（environment 存取權限）

# 建議里程碑
M1 — 自建環境為部署與測試關鍵路徑，建議早期實作

# 開放問題
- 環境不存在時的預設行為（報錯退出 vs 自動建立）？
- 是否需要 `--environment` 的離線／本地 mock 模式以利 CI？
- 環境 ID 的格式與驗證規則為何？
