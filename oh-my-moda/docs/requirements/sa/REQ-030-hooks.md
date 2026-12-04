# 功能說明
`--system-prompt <prompt>`、`--append-system-prompt <text>`、`--system-prompt-snapshot <id>` 等參數允許使用者在會話開始時自訂系統提示詞或載入預先儲存的提示快照。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `--system-prompt <prompt>`：在會話啟動時設定完整系統提示文字。{: .claude-help}
- `--append-system-prompt <text>`：在既有系統提示後附加額外文字。{: .claude-help}
- `--system-prompt-snapshot <id>`：載入先前儲存的系統提示快照。{: .claude-help}

# 使用者故事
作為開發者，我希望能在會話開始時自訂系統提示或載入已儲存的提示快照，以便針對不同應用情境提供適當的上下文指示。

# 功能需求 (FR)
- FR-030-01：系統必須接受 `--system-prompt <prompt>`，在會話開始時設定完整系統提示。
- FR-030-02：系統必須接受 `--append-system-prompt <text>`，將文字附加於既有提示之後。
- FR-030-03：系統必須接受 `--system-prompt-snapshot <id>`，從快照庫載入指定 ID 的提示內容。
- FR-030-04：當多個參數同時提供時，優先順序為 `--system-prompt` > `--append-system-prompt` > `--system-prompt-snapshot`。

# 非功能需求 (NFR)
- NFR-030-01：系統提示詞處理時間不可超過整體啟動時間的 5%。
- NFR-030-02：快照載入錯誤時必須回報清楚錯誤資訊（如快照不存在）。

# 驗收條件（可測試）
- AC-030-01：執行 `ommd --system-prompt "You are a helpful assistant." --print "test"` 時，系統應在 REPL 前顯示設定的系統提示且不產生錯誤。
- AC-030-02：執行 `ommd --append-system-prompt "Please be concise." --print "test"` 時，系統應在原有提示後加上附加文字。
- AC-030-03：執行 `ommd --system-prompt-snapshot snap123 --print "test"` 時，若快照 `snap123` 不存在，系統須輸出 `Error: system prompt snapshot "snap123" not found.` 並退出。
