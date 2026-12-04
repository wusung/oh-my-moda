# 功能說明
Desktop 模式 (--desktop) 讓使用者於圖形化桌面環境中開啟 Claude Code UI，取代終端機介面，提供更直觀的互動式操作。

# Claude Code 行為（含來源）
基於 `claude --help` 顯示的選項：
- `--desktop`：在桌面環境中開啟 Claude UI（與 `--continue` 或 `--resume <id>` 搭配使用以選擇會話）{: .claude-help}

# 使用者故事
作為一名開發者，我希望在本機桌面環境直接使用圖形化介面操作 Claude Code，以免於在純文字終端中使用，提升可視化與操作便利性，尤其在編輯長訊息或檢視多媒體輸出時。

# 功能需求 (FR)
FR-026-01: 系統必須接受 `--desktop` 選項以啟動桌面 UI。
FR-026-02: 當啟用 `--desktop` 時，若未指定會話，系統應提示使用者選擇會話或建立新會話。
FR-026-03: 若提供 `--continue` 或 `--resume <id>`，系統應在桌面 UI 中載入對應會話。
FR-026-04: 系統必須在啟動後顯示佔位訊息，指出尚未實作桌面 UI（Placeholder），並退出程式。

# 非功能需求
NFR-026-01: 桌面模式的啟動不應顯著增加啟動時間。
NFR-026-02: 必須提供清晰的錯誤訊息說明未實作的功能。

# 驗收條件（可測試）
AC-026-01: 執行 `ommd --desktop` 時，程式應輸出 `Desktop mode requested (--desktop). Launching Desktop UI not yet implemented.` 並結束。
AC-026-02: 執行 `ommd --desktop --continue` 時，應同樣輸出占位訊息並結束。
AC-026-03: 執行 `ommd --desktop --resume <id>` 時，應同樣輸出占位訊息並結束。

# 依賴
- 桌面環境必須支援圖形介面（X11/Wayland）
- 若未偵測到圖形環境，應回報錯誤。

# 建議里程碑
M1 - 完成 CLI 旗標與占位訊息，為後續實作桌面 UI 奠定基礎。
