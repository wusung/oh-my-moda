# 功能說明
`--debug-file <path>` 允許使用者指定除錯日誌的輸出檔案路徑；指定後即隱式啟用除錯模式，所有除錯訊息寫入該檔案而非終端，便於事後分析。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `--debug-file <path>`：Write debug logs to a specific file path (implicitly enables debug mode)。{: .claude-help}

# 使用者故事
作為開發者，我希望在排查問題時把除錯訊息寫入指定檔案，以便事後檢查、附在 issue 中分享，或在背景執行時檢視，而不干擾正常終端輸出。

# 功能需求 (FR)
- FR-032-01：系統必須接受 `--debug-file <path>` 參數，並將除錯訊息寫入指定檔案。
- FR-032-02：指定 `--debug-file` 時必須隱式啟用除錯模式，即使未提供 `--debug`。
- FR-032-03：日誌必須包含時間戳、訊息等級與來源模組，格式為純文字且每行一筆。
- FR-032-04：當路徑不可寫入時，系統應回報明確錯誤並以非零退出碼結束。

# 非功能需求 (NFR)
- NFR-032-01：寫入除錯日誌不得顯著影響執行時間（增加不超過 5%）。
- NFR-032-02：日誌檔格式必須穩定，便於機器解析與 grep 過濾。

# 驗收條件（可測試）
- AC-032-01：執行 `ommd --debug-file /tmp/debug.log --print "test"` 後，`/tmp/debug.log` 存在且包含除錯訊息，終端輸出不包含除錯明細，退出碼為 0。
- AC-032-02：執行 `ommd --debug-file /invalid/path/debug.log --print "test"` 時，系統回報無法寫入該路徑的錯誤訊息並以非零退出碼結束。
