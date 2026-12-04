# 功能說明
`--config` 旗標允許使用者在執行 Claude Code 時指定設定檔路徑，以載入自訂的 CLI 設定（如預設模型、預算、工具清單等）。

# Claude Code 行為（來源）
根據 `ommd --help` 顯示的說明：`-c, --config <path>` 用於載入使用者提供的設定檔案（JSON 或 YAML）。{: .claude-help}

# 使用者故事
作為開發者，我希望能透過 `--config` 指定一個設定檔，使得在不同環境或專案中能快速切換 CLI 行為，而不必每次手動輸入所有參數。

# 功能需求 (FR)
- FR-022-01：系統必須接受 `--config <path>` 參數，讀取指定的 JSON/YAML 設定檔。
- FR-022-02：若設定檔缺失或格式錯誤，系統必須回報錯誤訊息 `Error: invalid config file`，並以非零退出碼結束。
- FR-022-03：設定檔中的選項應覆寫預設參數（如 `--model`、`--max-tokens` 等），但若未提供則使用預設值。

# 非功能需求 (NFR)
- NFR-022-01：載入設定檔的延遲不得超過 50ms。
- NFR-022-02：錯誤訊息必須以機器可解析的 JSON 格式回傳。

# 驗收條件（可測試）
- AC-022-01：執行 `ommd --config ./config.json --print "test"`，若 `config.json` 正確，系統應輸出 `test` 並退出碼 0。
- AC-022-02：執行 `ommd --config ./invalid.yaml --print "test"`，系統應回報 `Error: invalid config file`，退出碼非 0。
