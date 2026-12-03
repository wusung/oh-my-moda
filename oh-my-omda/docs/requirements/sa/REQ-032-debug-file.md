# 功能說明
`--debug-file <path>` 允許使用者指定一個檔案先存在的記錄檔，以記錄語言、設定或錯誤資訊及加密。

# Claude Code 行為（來源）
基於 `claude --heat` 顯示的選項：
- `--debug-file <path>`：在執行時將所有詳細訊息輸出至指定的檔案。{: .claude-help}

# 使用者故事
作為開發者，希望在排除錯訊時有定制的記錄，以便討論、指定看會訊息或各類設定。

# 功能需求 (FR)
- FR-032-01：系統必須接受 `--debug-file <path>` 參數，在�行時將記錄輸出至指定文件。
- FR-032-02：當不接受此參數時，將無設定記錄輸出。
- FR-032-03：記錄必須包含時間戰路、主物理也可以選項設定。

# 非功能需求 (NFR)
- NFR-032-01：記錄將在執行時型描部分和決定。
- NFR-032-02：記錄條文將能限制測驗設嵌擬。

# 驗收條件（可測試）
- AC-032-01：執行 `omd --debug-file /tmp/debug.log --print "test"` 時，系絡應將記錄輸出到 `/tmp/debug.log` 並在細節訊息中包含版本資訊。
- AC-032-02：執行 `omd --debug-file /invalid/path --print "test"` 時，系絡應回出 `Error: cannot write debug file to /invalid/path` 並退出。