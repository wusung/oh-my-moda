> **2026-12-20 SA 重核：非 Claude Code 選項，建議 PM 將 backlog SA-072 改 Rejected。**
> - 證據：CC 2.1.353 `claude -p hi --temperature 0.5` → `error: unknown option '--temperature'`；`claude --help` 沒有 temperature 相關選項。
> - ommd 現況：`crates/oh-my-moda-cli/src/args.rs` 沒有 `--temperature`（rg 無結果），所以不需要移除程式碼。
> - 依「對標 Claude Code」原則，本 REQ 不實作；以下保留原文作為紀錄。

# 功能說明
`--temperature <value>` 允許使用者設定抽樣溫度，以控制生成回應的隨機性與多樣性。值介於 0.0~2.0，預設 0.7。

# Claude Code 行為（來源）
根據 `claude --help` 文檔：
- `--temperature <value>`：設定抽樣溫度，數值越高回應越隨機，多樣性提升；數值越低回應越保守，更接近最可能的結果。{: .claude-help}

# 使用者故事
作為開發者，我希望能調整模型的創造力與穩定性，以符合不同任務需求，例如在創意寫作時提升隨機性，在程式碼生成時降低隨機性。

# 功能需求 (FR)
- FR-014-01：系統必須接受 `--temperature` 參數，解析為浮點數。
- FR-014-02：若未提供此參數，系統使用預設值 0.7。
- FR-014-03：若提供的數值超出 0.0~2.0 範圍，系統回報錯誤 `Error: temperature must be between 0.0 and 2.0`，退出碼非 0。

# 非功能需求 (NFR)
- NFR-014-01：參數解析延遲不得超過 20ms。
- NFR-014-02：錯誤訊息必須以機器可解析的 JSON 格式返回。

# 驗收條件（可測試）
- AC-014-01：執行 `ommd --temperature 1.2 --print "test"` 時，系統回傳 `Temperature set to 1.2`（或在後續生成過程中體現）且退出碼 0。
- AC-014-02：執行 `ommd --temperature 3 --print "test"` 時，系統回報 `Error: temperature must be between 0.0 and 2.0` 並退出碼非 0。

# 變更紀錄
- 2026-12-20：SA 重核：非 CC 選項，建議 Rejected（PM DONE-NOEVID 核對 23f8095e6）。
