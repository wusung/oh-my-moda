# 功能說明
`--max-budget-usd <amount>` 允許使用者指定單次話中所使用的最高組費（縮 USD）﻿，超過該限額將結束話慶並回傳錯誤訊息。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `--max-budget-usd <amount>`：限制單次話中用在 API 費用的最高組費（仅用於 `--print` 模式）。{: .claude-help}

# 使用者故事
作為開發者，需要在有限的費用下自定调整使用十分道至尊量負責。

# 功能需求 (FR)
- FR-034-01：系統必須接受 `--max-budget-usd <amount>` 參數以全小區調整應用費用。
- FR-034-02：如果話的預計組費超過此限就要退出，並在輸出中包含 "Budget limit of $<amount> USD exceeded." 訊息。

# 非功能需求 (NFR)
- NFR-034-01：檢查費用不應影響執行時間（不超過 5% 執行段時長）。
- NFR-034-02：錯誤訊息必須明確當前費用並指出簡易發言。

# 驗收條件（可測試）
- AC-034-01：埸行 `omd --max-budget-usd 0.01 --print "test"` 如果預計費用 > 0.01，系統後話 "Budget limit of $0.01 USD exceeded." 幾內還放失。
- AC-034-02：埸行 `omd --max-budget-usd 1000 --print "test"` 在存在費用不超限情況下，系絡驗證輸出同林流媒。
