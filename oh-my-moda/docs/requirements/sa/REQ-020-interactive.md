# 功能說明
`--interactive` 選項啟動 Claude Code 的交互模式，CLI 會進入持續對話狀態以接受使用者的後續指令或查詢。

# Claude Code 行為（來源）
根據 `ommd --help` 顯示的說明：`--interactive` 會以互動模式執行。{: .claude-help}

# 使用者故事
作為開發者，我希望在執行 `ommd` 時能保持一個持續的互動式 shell，以便於逐步輸入指令、測試不同參數，而不必每次都重新啟動 CLI。

# 功能需求 (FR)
- FR-020-01: 系統必須接受 `--interactive` 參數，啟動持續互動模式。
- FR-020-02: 在互動模式下，CLI 必須顯示提示符，等待使用者輸入後執行指令。
- FR-020-03: 使用者可透過 `Ctrl+C` 結束互動模式，系統應正常退出並回傳狀態碼 0。

# 非功能需求 (NFR)
- NFR-020-01: 進入互動模式的延遲不超過 100ms。
- NFR-020-02: 互動模式的 CPU 使用率不超過 10%。

# 驗收條件（可測試）
- AC-020-01: 執行 `ommd --interactive`（不帶 `-p`），系統進入互動提示符，輸入 `exit` 後以 0 結束。`--interactive` 與 `-p` 併用時，以 `-p` 為準，不進入互動提示符（例如 `ommd --interactive --print "test"` 會將 `test` 送給模型並輸出模型的回覆，不顯示提示符）。
- AC-020-02: 未提供 `--interactive` 也沒有 `-p`、且 stdin／stdout 是終端時，`ommd` 與 `ommd "<提示詞>"` 進入互動模式（預設行為）；`ommd -p "<提示詞>"` 只輸出回覆、以 0 結束，不顯示互動提示符。對照：兩者只差 `-p`。（`claude --help`：「starts an interactive session by default, use -p/--print for non-interactive output」。非終端且沒有 `-p` 的情形不由本條規定。）

# 變更紀錄
- 2026-12-30：AC-020-01 依 Claude Code `-p` 語意修訂。`-p` 是非互動模式且優先於已棄用的 `--interactive`，所以 `--interactive --print` 不會進入互動提示符；改為 `ommd --interactive`（不帶 `-p`）進入提示符、輸入 `exit` 以 0 結束，並說明兩者併用時以 `-p` 為準。
- 2026-12-31：AC-020-02 原文與預設互動衝突，改為照 CC 的預設行為（sa，PM 指示）。
