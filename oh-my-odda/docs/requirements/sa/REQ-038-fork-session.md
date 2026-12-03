# 功能說明
`fork-session` 參數搭配 `--fork-id <id>` 允許使用者在 CLI 中建立一個分支工作環境（fork / sub‑session），將目前的作業分離到新的子程序中執行，並以指定的 ID 追蹤該分支。

# Claude Code 行為（來源）
基於 `claude --help`，雖未直接列出此選項，但內部設計支援 `--fork-id` 作為子會話識別字串。{: .claude-help}

# 使用者故事
作為開發者，我需要在同一條 CLI 指令序列中，同時執行多個相互獨立的工作流程，避免相互干擾，並能以 `fork-id` 追蹤與管理每個子會話的執行結果。

# 功能需求 (FR)
- FR-038-01：系統必須支援 `fork-session` 子命令，允許 `omd fork-session` 或 `omd fork` 啟動分支執行。
- FR-038-02：必須接受 `--fork-id <id>` 參數，使用者可自行定義唯一的分支識別碼。
- FR-038-03：在分支模式下，原始指令的輸出仍須正確傳回，且不會與其他分支的輸出混合。
- FR-038-04：若未提供 `--fork-id`，系統應自動產生唯一的 ID 並在日誌中顯示。

# 非功能需求 (NFR)
- NFR-038-01：建立與切換分支的延遲不得超過 2 秒。
- NFR-038-02：分支執行的資源開銷不得超過正常模式的 5%。
- NFR-038-03：錯誤訊息必須具備機器可解析的格式，例如 `Error: fork-id "<id>" not found`。

# 驗收條件（可測試）
- AC-038-01：執行 `omd fork-session --fork-id test123 --print "test"` 時，系統應先輸出 `Fork session 'test123' started`，然後正常輸出 `test` 的結果，退出碼為 0。
- AC-038-02：完成分支後，執行 `omd --fork-id test123 --print "test"`，系統應回傳與未分支時相同的輸出，且退出碼為 0。
- AC-038-03：在分支模式下執行失敗指令（如 `omd --fork-id test123 --invalid`），系統應回傳相同的錯誤訊息，退出碼非 0，且不影響其他分支。