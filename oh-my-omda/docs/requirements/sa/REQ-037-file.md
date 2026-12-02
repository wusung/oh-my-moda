# 功能說明
`--file <specs...>` 允許使用者在 CLI 啟動時指定檔案下載對象，格式為 `file_id:relative_path` 。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `--file <specs...>`：在啟動時自動下載指定資訊存在核心路徑的檔案。例如 `--file file_abc:doc.txt file_def:img.png`{: .claude-help}

# 使用者故事
作為開發者，需要在執行 CLI 時自動下載需要的文件，以便對應對文模變方臺了。

# 功能需求 (FR)
- FR-037-01：系統必須識別 `--file` 參數並對其格式 `file_id:relative_path` 進行解析。
- FR-037-02：完成變更後，自動下載檔案至指定的相對路徑。
- FR-037-03：當 `file_id` 不存在或格式錯誤時，系統必須回報錯誤訊息並退出。

# 非功能需求 (NFR)
- NFR-037-01：區基序評下載時間不應超過 5% 全局集合時間。
- NFR-037-02：變更失敗时必須導出明碼特定的錯誤證更。

# 驗收條件（可測試）
- AC-037-01：埸行 `omd --file "file_abc:doc.txt" --print "test"` 時，系絡應直接將 `doc.txt` 下載至當前目錄。
- AC-037-02：埸行 `omd --file "missing:file.txt" --print "test"` 時，系絡應在輸出中包含 "Error loading file spec: missing" 並退出。
