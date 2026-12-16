# 功能說明
`--max-tokens <num>` 允許使用者限制回應生成的最大 token 數，以控制輸出長度與成本。

# Claude Code 行為（來源）
根據 `claude --help` 文件：
- `--max-tokens <num>`：設定生成回應的上限 token 數量，預設值視模型而定。{: .claude-help}

# 使用者故事
作為開發者，我希望能限制回應的長度，避免產生過長的輸出導致成本暴增或超出 CI 輸出限制。

# 功能需求 (FR)
- FR-015-01：系統必須接受 `--max-tokens` 參數，並將其傳遞給底層 Claude API。
- FR-015-02：若未提供此參數，使用模型預設的 token 限制。
- FR-015-03：若提供的值小於 1 或非整數，系統必須回報錯誤 `Error: invalid max-tokens value`，退出碼非 0。

# 非功能需求 (NFR)
- NFR-015-01：參數解析延遲不得超過 10ms。
- NFR-015-02：錯誤訊息必須以機器可解析的 JSON 格式返回；`--max-tokens` 值驗證失敗時的 `Error: invalid max-tokens value` 為純文字例外（符合 AC-015-02），不在 JSON 強制範圍內。

# 驗收條件（可測試）
- AC-015-01：執行 `ommd --max-tokens 50 --print "test"` 時，回應的 token 數量不超過 50，退出碼 0。
- AC-015-02：執行 `ommd --max-tokens -5 --print "test"` 時，系統回報 `Error: invalid max-tokens value`，退出碼非 0。
