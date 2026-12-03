# 功能說明
`/skill`、`/config`、`/help` 等 slash 指令允許使用者從程式中直接選擇或設定 Claude Code 的行為、設定、特定功能。

# Claude Code 行為（來源）
`claude --help` 在文標中描述：
- `/skill <name>` 啟用程式中的安裝插件（skill），向什麼不同自定和操作。
- `/config <key> <value>` 更新 Claude Code 設定（屬性）。
- `/help` 顯示各種可用指令與參數，包括 slash 指令、MCP 設定、

# 使用者故事
作為一名小組或小小組的開發者，需要將和開發環境或專案次組及開發作業感続合一，選取 slash 指令遵循文件搂國集或管理設定。

# 功能需求 (FR)
- FR-003-01：系統必須接受 `/skill` 和 `/config` 指令。
- FR-003-02：`/skill` 必須提供名稱、路径與描述。
- FR-003-03：`/config` 必須提供 key/value 樣式，帶有驗證下文。

# 非功能需求 (NFR)
- NFR-003-01：指令執行延遲不要超過 30ms，且應用其它機系正常功能。
- NFR-003-02：系統需提供可清除集與下載的 JSON 回應。

# 驗收條件（可測試）
- AC-003-01：執行 `omd /skill demo-plugin` 後，還得到 `Demo plugin activated` 輸出，退出碼 0。
- AC-003-02：執行 `omd /config max-budget-usd 10` 後，配置存在，退出碼 0，系統證证配置庫。
