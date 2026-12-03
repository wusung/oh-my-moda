# 功能說明
`Read/Write/Edit/Bash/Glob/Grep/WebFetch` 等內建工具允許使用者在 CLI 中直接操作檔案、目錄與網路資源。

# Claude Code 行為（來源）
基於 `claude --help` 顯示 Tools 節與官方文件，支援以下指令：
- `Read <path>` 讀取檔案內容{: .claude-help}
- `Write <path> <content>` 寫入檔案{: .claude-help}
- `Edit <path> <old> <new>` 替換文字{: .claude-help}
- `Bash <command>` 執行 shell 指令{: .claude-help}
- `Glob <pattern>` 列出符合模式的檔案{: .claude-help}
- `Grep <pattern> <path>` 搜尋文字{: .claude-help}
- `WebFetch <url>` 取得遠端內容{: .claude-help}

# 使用者故事
作為開發者，我需要在指令列中直接讀寫檔案、搜尋內容與執行腳本，以免切換工具。

# 功能需求 (FR)
- FR-001-01：系統必須支援 `Read`、`Write`、`Edit`、`Bash`、`Glob`、`Grep`、`WebFetch` 指令。
- FR-001-02：所有指令必須在安全沙箱中執行，防止未授權的檔案存取。

# 非功能需求 (NFR)
- NFR-001-01：指令執行延遲不得超過 100ms。
- NFR-001-02：錯誤訊息須提供可機器解析的 JSON 格式。

# 驗收條件（可測試）
- AC-001-01：執行 `omd read README.md --print "test"` 時，輸出正確內容且退出碼為 0。
- AC-001-02：執行 `omd write new.txt "hello" --print "test"` 後，檔案 `new.txt` 內容為 `hello`。
- AC-001-03：執行 `omd bash "echo hi" --print "test"` 輸出 `hi`。
