# 功能說明
禁用斜線指令 (--disable-slash-commands) 讓使用者在 CLI 中關閉所有以 `/` 開頭的 Slash 命令功能，Claude 不會將此類輸入視為指令，而是直接傳遞給模型作為普通文字

# Claude Code 行為（含來源）
基於 `claude --help` 顯示的選項：
- `--disable-slash-commands`：禁用所有 Slash 命令，僅允許普通文字輸入{: .claude-help}

# 使用者故事
作為安全敏感環境的開發者，我希望能關閉 Slash 命令，以避免意外觸發不必要的指令執行，確保所有輸入都被視為純文字，降低誤操作風險。

# 功能需求 (FR)
FR-027-01: 系統必須接受 `--disable-slash-commands` 選項以停用所有 Slash 命令
FR-027-02: 停用後，以 `/` 開頭的任何輸入皆視為普通文字，直接傳遞給模型
FR-027-03: 在啟動時若未提供此選項，系統仍保留原有 Slash 命令功能

# 非功能需求
NFR-027-01: 禁用功能不應影響 CLI 其他功能的啟動時間
NFR-027-02: 必須提供清晰的提示訊息說明已禁用 Slash 命令

# 驗收條件（可測試）
AC-027-01: 執行 `ommd --disable-slash-commands` 後，輸入 `/test` 時系統應回傳「Desktop mode requested...」或類似訊息，並不觸發 Slash 命令處理
AC-027-02: 未加 `--disable-slash-commands` 時，輸入 `/test` 仍應觸發 SlashCommandHandler 的處理流程

# 相依
- SlashCommandHandler（必須能在禁用時被繞過）
- CLI 參數解析（必須正確讀取 `disable_slash_commands` 旗標）

# 建議里程碑
M1 - 在 CLI 中新增 `--disable-slash-commands` 旗標並實作占位提示訊息，完成後在後續版本中整合完整功能