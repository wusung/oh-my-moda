> **2026-12-20 SA 重核：`--config` 非 Claude Code 選項。**
> - 證據：CC 2.1.353 `claude -p hi --config x.toml` → `error: unknown option '--config'`。
> - CC 對應功能是 `--settings <file-or-json>`（「Settings file or JSON string to load more settings from」），ommd 已有 `--settings`（`crates/oh-my-moda-cli/src/args.rs:134`）。
> - ommd 現況：已實作 `--config <PATH>`（`args.rs:309-311`，SA-079 Done，rc.11 驗收 PASS），只支援 `model`／`max_tokens` 兩鍵，且 `max_tokens` 寫成 JSON 數字時靜默不套用（backlog SA-079 記載）。
> - **SA 建議（待 PM 裁決，OQ-A）**：比照 REQ-043／REQ-289 的過渡做法——`--config` 保留一個版本，使用時 stderr 印 deprecation，指向 `--settings`；下一個 minor 移除。不再對 `--config` 增修功能（max_tokens 數字問題不另修）。
>   - 替代選項 B：立即移除。
>   - 替代選項 C：作為 moda 例外保留。不建議，因為沒有平台需求，而且與 `--settings` 重複。
> - **PM 裁決（2026-12-20，OQ-A）：採 SA 建議（A）。** `--config` 保留一個 minor，使用時 stderr 印一次 deprecation（指向 `--settings <file-or-json>`），下一個 minor 移除；不再對 `--config` 增修功能（max_tokens 數字不套用問題不修）；`--help` 標示 deprecated。實作由 backlog SA-308 承接（v0.9.0 加 deprecation，v0.10.0 移除）。
> - 以下保留原文作為紀錄。

# 功能說明
`--config` 旗標允許使用者在執行 Claude Code 時指定設定檔路徑，以載入自訂的 CLI 設定（如預設模型、預算、工具清單等）。

# Claude Code 行為（來源）
根據 `ommd --help` 顯示的說明：`-c, --config <path>` 用於載入使用者提供的設定檔案（JSON 或 YAML）。{: .claude-help}

# 使用者故事
作為開發者，我希望能透過 `--config` 指定一個設定檔，使得在不同環境或專案中能快速切換 CLI 行為，而不必每次手動輸入所有參數。

# 功能需求 (FR)
- FR-022-01：系統必須接受 `--config <path>` 參數，讀取指定的 JSON/YAML 設定檔。
- FR-022-02：若設定檔缺失或格式錯誤，系統必須回報錯誤訊息 `Error: invalid config file`，並以非零退出碼結束。
- FR-022-03：設定檔中的選項應覆寫預設參數（如 `--model`、`--max-tokens` 等），但若未提供則使用預設值。

# 非功能需求 (NFR)
- NFR-022-01：載入設定檔的延遲不得超過 50ms。
- NFR-022-02：錯誤訊息必須以機器可解析的 JSON 格式回傳。

# 驗收條件（可測試）
- AC-022-01：執行 `ommd --config ./config.json --print "test"`，若 `config.json` 正確，系統應輸出 `test` 並退出碼 0。
- AC-022-02：執行 `ommd --config ./invalid.yaml --print "test"`，系統應回報 `Error: invalid config file`，退出碼非 0。

# 變更紀錄
- 2026-12-20：SA 重核：`--config` 非 CC 選項（CC 用 `--settings`，ommd 已有），建議 deprecation 一版後移除，待 PM 裁決（PM DONE-NOEVID 核對 23f8095e6）。
- 2026-12-20：PM 裁決 OQ-A＝A（deprecation 一版後移除），由 backlog SA-308 實作。
