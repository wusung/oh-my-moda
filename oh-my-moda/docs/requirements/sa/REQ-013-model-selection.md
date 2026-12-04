# 功能說明
`--model <model_id>` 允許使用者指定 Claude Code 運行時使用的模型 ID，例如 `claude-opus-5-5`、`claude-sonnet-5-5` 等。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `--model <model_id>`：設定執行的模型，預設為 `claude-opus-5-5`。{: .claude-help}

# 使用者故事
作為開發者，我希望在執行 CLI 時能選擇適合的模型，以平衡成本與效能，或測試新模型的行為。

# 功能需求 (FR)
- FR-013-01：系統必須接受 `--model` 參數並將其傳遞給底層的 Claude API 呼叫。
- FR-013-02：若未指定模型，系統使用預設模型 `claude-opus-5-5`。
- FR-013-03：若指定的模型 ID 不存在或未授權，系統回報錯誤訊息 `Error: unknown model "<id>"` 並以非零退出碼結束。

# 非功能需求 (NFR)
- NFR-013-01：切換模型的延遲不得超過 100ms。
- NFR-013-02：錯誤訊息必須以機器可解析的 JSON 格式返回。

# 驗收條件（可測試）
- AC-013-01：執行 `ommd --model claude-sonnet-5-5 --print "test"` 時，系統回傳 `Model: claude-sonnet-5-5` 並輸出 `test`，退出碼 0。
- AC-013-02：執行 `ommd --model unknown --print "test"` 時，系統回報 `Error: unknown model "unknown"`，退出碼非 0。
