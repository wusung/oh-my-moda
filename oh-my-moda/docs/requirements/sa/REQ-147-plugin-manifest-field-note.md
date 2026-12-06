# 功能描述
plugin manifest 壞欄位忽略提示功能在 `plugin.json` 包含 malformed 欄位（如 `author`、`homepage`）被忽略時，在 `/plugin` 與 `claude plugin list` 輸出中顯示提示訊息。

# Claude Code 行為（來源）
Claude Code 2.1.326 changelog：
> `plugin.json` 有 malformed 欄位（如 `author`、`homepage`）被忽略時，`/plugin` 與 `claude plugin list` 顯示提示。

# 使用者故事
作為插件開發者，我希望當我錯誤地在 plugin.json 中加入了一些不被支援的欄位時，能夠得到明確的提示告訴我這些欄位被忽略了，這樣我就能及時修正我的插件 manifest，避免因為錯誤的欄位名稱而造成混淆。

# 功能需求 (FR)
- FR-147-01：ommd 必须能够识别 plugin.json 中的 malformed 欄位（不符合官方 schema 的欄位）。
- FR-147-02：当检测到 malformed 欄位被忽略时，ommd 必须在 `/plugin` 介面中顯示適當的提示訊息。
- FR-147-03：当检测到 malformed 欄位被忽略时，ommd 必须在 `claude plugin list` 命令列輸出中顯示適當的提示訊息。
- FR-147-04：提示訊息必須明確指出哪些具體的欄位被忽略了。
- FR-147-05：提示訊息應該建議使用者檢查並修正他們的 plugin.json 檔案。

# 非功能需求
- NFR-147-01：提示訊息不應該干擾正常的 plugin 資訊顯示，應該以清楚但不突兀的方式呈現。
- NFR-147-02：提訊的實現不應該顯著影響 plugin 載入或列表顯示的效能。
- NFR-147-03：提訊應該具備本地化能力，能夠根據使用者的語言設定顯示適當的語言。

# 驗收條件（可測試）
- AC-147-01：當 plugin.json 包含 `author` 欄位（不在官方 schema 中）時，執� ommd 並進入 `/plugin` 介面，應該能看到提示訊息指出 `author` 欄位被忽略。
- AC-147-02：當 plugin.json 包含 `homepage` 欄位（不在官方 schema 中）時，執行 `claude plugin list` 命令，應該在輸出中看到提示訊息指出 `homepage` 欄位被忽略。
- AC-147-03：提示訊息應該明確列出所有被忽略的欄位名稱。
- AC-147-04：當 plugin.json 中沒有 malformed 欄位時，不應該顯示任何關於忽略欄位的提示訊息。
- AC-147-05：提示訊息應該包含建議性語句，如「請檢查您的 plugin.json 並移除不被支援的欄位」。

# 開放問題（待確認，不自行決定）
- 提示訊息應該使用什麼樣的格式或樣式來達到最佳的可觀測性而又不過於刺眼？
- 是否應該區分不同級別的問題（例如，僅警告 vs 強烈建議修正）？
- 提示訊息是否應該只顯示一次，還是每次顯示 plugin 資訊時都顯示？
- 是否應該提供選項來禁用這些提示訊息（對於確實想要保留自訂欄位的進階用戶）？

# 依賴
- REQ-044-plugin.md（plugin manifest 基礎功能）

# 建議里程碑
M2 — 範圍聚焦於提示訊息功能的實作，依賴現有 plugin 系統；實際排程由PM依backlog決定。

# 變更紀錄
- 2026-12-06：初始版本，根據Claude Code changelog撰寫。