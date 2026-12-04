# 功能說明
`--input-format <format>`、`--output-format <format>`、`--json-schema <schema>`、`--prompt-suggestions <value>` 提供輸入/輸出格式化與提示建議功能。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `--input-format <format>`：指定輸入格式，支援 `json`、`yaml`、`plain` 等。{: .claude-help}
- `--output-format <format>`：指定輸出格式，支援 `json`、`yaml`、`plain`、`markdown`。{: .claude-help}
- `--json-schema <schema>`：使用 JSON Schema 驗證輸入資料的結構。{: .claude-help}
- `--prompt-suggestions <value>`：在 print/SDK 模式下提供下一個輸入提名的建議。

# 使用者故事
作為開發者，需要在自已識別的工作流程中接入/輸出完全輸出並自定格式，以存收數據並自動準備記錄。

# 功能需求 (FR)
- FR-031-01：系統必須支援 `--input-format` 指定輸入格式並正確解析輸入。
- FR-031-02：系統必須支援 `--output-format` 指定輸出格式。
- FR-031-03：在 `--json-schema` 提供時必須在輸入數據上進行 JSON Schema 驗證。
- FR-031-04：`--prompt-suggestions` 在 print 模式下提供對下一次輸入提名。

# 非功能需求 (NFR)
- NFR-031-01：格式輸出不應顯著影響執行時間（不超過總執行時間的 10%）。
- NFR-031-02：下載格式變更不能導致變形輸出。

# 驗收條件（可測試）
- AC-031-01：執行 `ommd --input-format json --print "test"` 時，系統應以 JSON 格式解析輸入並正常執行。
- AC-031-02：執行 `ommd --output-format yaml --print "test"` 時，系統應以 YAML 格式輸出。
- AC-031-03：執行 `ommd --json-schema '{"type":"object","properties":{"msg":{"type":"string"}}}' --print "{\"msg\":\"hi\"}"` 應對 JSON Schema 驗證。
- AC-031-04：執行 `ommd --prompt-suggestions "auto" --print "test"` 時，系統應在輸出中包含 "Prompt suggestions set to auto" 對話。
