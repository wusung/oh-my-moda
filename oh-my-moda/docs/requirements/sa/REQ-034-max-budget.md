# 功能說明
`--max-budget-usd <amount>` 允許使用者指定單次會話中使用的最高 API 花費（美元），超過此上限時會結束會話並回傳錯誤訊息。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `--max-budget-usd <amount>`：限制在 `--print` 模式下單次會話的 API 花費上限。{: .claude-help}

# 使用者故事
作為開發者，我希望在受限的預算下使用 Claude Code，避免意外的費用超支。

# 功能需求 (FR)
- FR-034-01：系統必須接受 `--max-budget-usd <amount>` 參數，並在執行前設定預算上限。
- FR-034-02：如果預估的 API 花費超過此上限，系統必須立即退出，並在輸出中包含訊息 `"Budget limit of $<amount> USD exceeded."`。
- FR-034-03：未提供 `--max-budget-usd` 時，系統不應限制花費。

# 非功能需求 (NFR)
- NFR-034-01：預算檢查不應顯著影響執行時間（不超過 5% 的總執行時長）。
- NFR-034-02：錯誤訊息必須清晰指出超出預算的金額。

# 驗收條件（可測試）
- AC-034-01：執行 `ommd --max-budget-usd 0.01 --print "test"`，若預估花費 > 0.01，系統應輸出 `Budget limit of $0.01 USD exceeded.` 並退出。
- AC-034-02：執行 `ommd --max-budget-usd 1000 --print "test"`，在花費未超過上限時，系統應正常輸出並返回。