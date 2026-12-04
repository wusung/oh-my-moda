# 功能說明
`--disable-slash-commands` 選項允許使用者在執行 CLI 時關閉所有 slash 命令功能，以避免在受限環境或自動化腳本中誤觸發交互式指令。

# Claude Code 行為（來源）
根據 `ommd --help` 顯示的選項說明：
- `--disable-slash-commands`：停用 slash 命令 ({: .claude-help})

# 使用者故事
作為安全敏感的自動化腳本開發者，我希望能在非交互式環境中關閉 slash 命令，以防止腳本因意外輸入而執行未授權的操作。

# 功能需求 (FR)
- FR-018-01：系統必須接受 `--disable-slash-commands` 參數，並在啟動時禁用所有 slash 命令。
- FR-018-02：若未提供此參數，系統預設保留 slash 命令功能。
- FR-018-03：在禁用模式下，任何嘗試使用 `/` 開頭的指令必須回報錯誤 `Error: slash commands are disabled`，退出碼非 0。

# 非功能需求 (NFR)
- NFR-018-01：禁用機制的解析延遲不得超過 20ms。
- NFR-018-02：錯誤訊息必須以機器可解析的 JSON 形式回傳。

# 驗收條件（可測試）
- AC-018-01：執行 `ommd --disable-slash-commands --print "test"` 時，系統不接受任何 `/skill`、`/config` 等指令，若嘗試使用回報錯誤訊息並退出碼非 0。
- AC-018-02：執行 `ommd --print "test"`（未加 `--disable-slash-commands`）時，仍能正常使用 slash 命令。
