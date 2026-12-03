# 功能說明
`--settings` 並自動偵測 `CLAUDE.md` 文件，允許用戶在 CLI 運行期間定制自己的配置、接收訂單及框架。

# Claude Code 行為（來源）
根據 `claude --help` 文档：
- `--settings <key>=<value>`：更新 Claude Code 的系統設定，如 `max-budget-usd=10`
- `--setting-sources <path>`：指定一個 JSON/YAML 設定檔，以將多個設定源同時載入{: .claude-help}

# 使用者故事
作為開發者，需要在小組中对 CLI 行為多次進行設定，將小的處理觀測，並在不同環境重用。

# 功能需求 (FR)
- FR-008-01：系統必須接取 `--settings` 參數，並將其存儲為用戶自己的配置。
- FR-008-02：必須接取 `--setting-sources` 以立除 YAML/JSON 設定檔。
- FR-008-03：CLI 在執行設定時，必須將概述設定自動識別 並在 CLI 自己的上導設定中表現。

# 非功需求 (NFR)
- NFR-008-01：環境變更快速必須不超過 30ms。
- NFR-008-02：設定檔必須使用 JSON 格式，並支持具黴式排列。

# 驗收條件（可測試）
- AC-008-01：執行 `omd --settings max-budget-usd=5 --print "test"` 後，系統在輸出中會標示 `max-budget-usd=5` 且退出碼 0。
- AC-008-02：執行 `omd --setting-sources ./config.yaml --print "test"` 後，配置識別成功。
