# 功能說明
`--permission-mode <mode>` 允許使用者設定 CLI 的權限模式，以限制或放寬可執行的指令與工具。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `--permission-mode <mode>`：設定執行模式，可為 `strict`、`default` 或 `unsafe`{: .claude-help}

# 使用者故事
作為安全導向的開發者，我需要在執行指令時限制可使用的工具，避免意外執行危險操作。

# 功能需求 (FR)
- FR-002-01：系統必須接受 `--permission-mode` 參數，並根據提供的模式調整允許的工具清單。
- FR-002-02：`strict` 模式僅允許白名單內的工具（如 `Read`、`Write`、`Edit`、`Bash`），其餘均被拒絕。
- FR-002-03：`default` 模式使用預設允許清單（包括 `WebFetch`、`Glob` 等）。
- FR-002-04：`unsafe` 模式允許全部工具，僅在高度信任環境下使用。

# 非功能需求 (NFR)
- NFR-002-01：切換模式的延遲不得超過 50ms。
- NFR-002-02：錯誤訊息必須以機器可解析的 JSON 格式返回。

# 驗收條件（可測試）
- AC-002-01：執行 `omd --permission-mode strict --bash "rm -rf /"` 時，系統回報 `Error: tool "bash" is disallowed in strict mode`，退出碼非 0。
- AC-002-02：執行 `omd --permission-mode default --webfetch https://example.com` 時，系統成功取得內容，退出碼 0。
- AC-002-03：執行 `omd --permission-mode unsafe --bash "echo hi"` 時，輸出 `hi` 且退出碼 0。
