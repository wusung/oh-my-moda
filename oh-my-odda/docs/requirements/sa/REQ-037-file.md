# 功能說明
`--file <specs...>` 允許使用者在 CLI 啟動時指定文件下載，格式為 `file_id:relative_path`。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `--file <specs...>`：在啟動時自動下載指定的檔案，`file_id` 為集會文件標識，`relative_path` 為本機路徑。{: .claude-help}

# 使用者故事
作為開發者，我需要在執行 CLI 時自動下載必要文件，以便在本地環境使用。

# 功能需求 (FR)
- FR-037-01：系統必須識別 `--file` 參數，並對 `file_id:relative_path` 格式進行解析。
- FR-037-02：解析成功後，系統自動下載檔案至指定的相對路徑。
- FR-037-03：如果 `file_id` 不存在或格式錯誤，系統必須回報錯誤訊息並退出。

# 非功能需求 (NFR)
- NFR-037-01：下載時間不應超過完整執行時間的 5% 。
- NFR-037-02：錯誤訊息必須明確指出原因，以辬尌用者語言。

# 驗收條件（可測試）
- AC-037-01：執行 `omd --file "file_abc:doc.txt" --print "test"` 時，`doc.txt` 應下載至當前目錄，系絡應正常輸出。
- AC-037-02：執行 `omd --file "missing:file.txt" --print "test"` 時，系絡應在輸出中包含 `Error loading file spec: missing` 並退出。