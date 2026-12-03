# 功能說明
`--settings` 與 `--setting-sources` 允許使用者在 CLI 中分層設定配置檔，從全域到專案再到指令層級，支援遞迴覆寫。

# Claude Code 行為（來源）
根據 `claude --help` 說明：
- `--settings <key>=<value>`：直接在指令列設定單一參數，例如 `--settings max-budget-usd=10`。
- `--setting-sources <path>`：載入 JSON 或 YAML 檔案作為設定來源，支援多層疊加與覆寫。
{: .claude-help}

# 使用者故事
作為開發者，我需要在不同環境（本機、CI、部署）使用不同的設定檔，而不必每次都手動編輯全域設定。

# 功能需求 (FR)
- FR-011-01：系統必須接受 `--settings` 參數並即時套用至當前執行環境。
- FR-011-02：系統必須接受 `--setting-sources`，載入檔案並依序合併設定，後載入的優先級較高。
- FR-011-03：設定層級的合併規則必須明確定義：全域 < 專案 < 指令列。

# 非功能需求 (NFR)
- NFR-011-01：載入設定檔的延遲不得超過 100ms。
- NFR-011-02：設定檔必須為有效的 JSON 或 YAML，錯誤時回傳機器可解析的 JSON 錯誤訊息。

# 驗收條件（可測試）
- AC-011-01：執行 `omd --settings max-budget-usd=5 --print "test"` 後，輸出中顯示 `max-budget-usd=5` 且退出碼為 0。
- AC-011-02：在 `config.yaml` 中設定 `max-budget-usd: 8`，執行 `omd --setting-sources ./config.yaml --print "test"`，系統使用該值並退出碼為 0。
- AC-011-03：全域設定 `max-budget-usd=10`，專案設定檔 `max-budget-usd: 7`，指令列 `--settings max-budget-usd=3`，最終生效值為 3。
