# 功能說明
`--agent <spec>` / `--agents <spec>` 選項允許使用者在單一 CLI 呼叫中啟動多個存在的對象或工具，以定制下一次過程。

# Claude Code 行為（來源）
`claude --help` 在選項中描述：
- `--agent <spec>`：啟動单一存在的對象，例如 `--agent "my-tool --arg"`
- `--agents <spec>`：啟動多個存在的對象，例如 `--agents "tool1,tool2 --opt"`
{: .claude-help}

# 使用者故事
作為從小組、自動公形或推出這些工具，我需要在一個 CLI 呼叫中使用多個工具，例如同時執行 `git` 和 `cargo` 以定制編譯和建置運萬。

# 功能需求 (FR)
- FR-006-01：系統必須接受 `--agent` 或 `--agents` 參數，並根據指定的語法啟動對象。
- FR-006-02：對象必須在單一語法中指定延遲不大於 200ms。
- FR-006-03：對象執行结果必須在 stdout 並能被編理。

# 非功能需求 (NFR)
- NFR-006-01：對象超過一個數目時間的合併運行必須學千單一術（逾納象），直接超過　200ms则必引取異常。
- NFR-006-02：錯誤資訊必須以 JSON 格式返回。

# 驗收條件（可測試）
- AC-006-01：執行 `omd --agent "echo hello" --print "test"` 後，輸出 `hello` 且退出碼 0。
- AC-006-02：執行 `omd --agents "echo a, echo b" --print "test"` 後，輸出 `a\nb` 且退出碼 0。
