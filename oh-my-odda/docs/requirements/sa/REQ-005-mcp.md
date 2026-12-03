# 功能說明
`--mcp-config <path>` 允許使用者指定 MCP（Multiple Command Processor）設定檔路徑，以自訂 CLI 的多重指令處理行為。

# Claude Code 行為（來源）
根據 `claude --help` 顯示的選項：
- `--mcp-config <path>`：載入指定的 JSON/YAML 設定檔，定義額外的子指令、別名與前置/後置處理器 {: .claude-help}

# 使用者故事
作為開發者，我希望能透過外部設定檔擴充 CLI 功能，例如新增自訂指令或自動化工作流程，而不必修改程式碼。

# 功能需求 (FR)
- FR-005-01：系統必須接受 `--mcp-config` 參數，讀取並解析指定檔案內容。
- FR-005-02：設定檔中定義的子指令必須在 CLI 中可用，例如 `omd mycustomcmd --option`。
- FR-005-03：若檔案不存在或格式錯誤，系統必須回報清晰的錯誤訊息並退出。

# 非功能需求 (NFR)
- NFR-005-01：載入設定檔的延遲不得超過 150ms。
- NFR-005-02：錯誤訊息必須以可機器解析的 JSON 格式返回。

# 驗收條件（可測試）
- AC-005-01：執行 `omd --mcp-config ./mcp.json --mycustomcmd --print "test"` 時，系統正確執行 `mycustomcmd` 並輸出 `test`，退出碼為 0。
- AC-005-02：執行 `omd --mcp-config ./nonexistent.json --print "test"` 時，系統回報 `Error: MCP config file not found`，退出碼非 0。
- AC-005-03：設定檔語法錯誤時，系統回報 `Error: Invalid MCP config format`，退出碼非 0。
