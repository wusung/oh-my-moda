# 功能說明
`--allowed-tools` / `--disallowed-tools` 選項允許使用者在 CLI 中指定待使用的工具名單，並在執行時分隔允許和禁用的工具。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `--allowed-tools <tools...>`：介入一列指定名單的工具，只允許這些工具能在 CLI 中使用。{: .claude-help}
- `--disallowed-tools <tools...>`：指定一列工具名單，將在 CLI 中被禁用。{: .claude-help}

# 使用者故事
作為開發者，需要在安全環境中限制使用的工具，選擇小名字符，選拨工具以選丸。

# 功能需求 (FR)
- FR-070-01：系統必須接受 `--allowed-tools` 參數，收讀工具名單並只允許名單中的工具運行。
- FR-070-02：系統必須接受 `--disallowed-tools` 參數，對名單中的工具禁止運行。
- FR-070-03：帶使用者指定的工具名單，將在記錄中展示選擇內容。

# 非功能需求 (NFR)
- NFR-070-01：工具名單分析操作不影品執行效率，每一個工具名單為最多 64 個字，處理時間不超過 10ms。
- NFR-070-02：記錄文件必須使用 JSON 格式，對工具名單對應記錄所有信息值含 "allowed" / "disallowed" 屬性。

# 驗收條件（可測試）
- AC-070-01：執行 `ommd --allowed-tools curl wget --print "test"` 時，系統應僅允許 `curl` 與 `wget` 執行，若使用其他工具則回傳錯誤訊息 `Error: tool "<name>" is disallowed`，且退出碼非 0。
- AC-070-02：執行 `ommd --disallowed-tools rm --print "test"` 時，系統應回報 `Error: tool "rm" is disallowed`，並以非零退出碼結束。
