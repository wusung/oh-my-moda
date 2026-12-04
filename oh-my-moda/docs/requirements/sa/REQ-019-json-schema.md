# 功能說明
`--json-schema <path>` 允許使用者提供一個 JSON Schema 檔案，用於驗證 CLI 輸入/輸出資料的結構與型別。

# Claude Code 行為（來源）
根據 `claude --help` 文件說明：
- `--json-schema <json-schema>`: 指定 JSON Schema 以驗證指令的參數與回應。{: .claude-help}

# 使用者故事
作為開發者，我希望在執行 CLI 時能以 JSON Schema 來驗證傳入的參數，以保證資料完整性並防止錯誤的輸入。

# 功能需求 (FR)
- FR-019-01: 系統必須接受 `--json-schema` 參數，並在執行指令前載入指定的 JSON Schema 檔案。
- FR-019-02: 若提供的資料不符合 schema，系統必須回報錯誤訊息 `Error: input does not match JSON schema`，並以非零退出碼結束。
- FR-019-03: 若未提供 `--json-schema`，系統應使用預設的寬鬆驗證或不做驗證。

# 非功能需求 (NFR)
- NFR-019-01: 讀取與驗證 schema 的延遲不得超過 30ms。
- NFR-019-02: 錯誤訊息必須以可機器解析的 JSON 格式回傳。

# 驗收條件（可測試）
- AC-019-01: 執行 `ommd --json-schema schema.json --print "test"`，若 `schema.json` 定義正確，系統正常輸出 `test`，退出碼 0。
- AC-019-02: 若 `schema.json` 定義的欄位缺失或類型錯誤，系統回報 `Error: input does not match JSON schema`，退出碼非 0。
