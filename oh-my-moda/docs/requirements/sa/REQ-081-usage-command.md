# 功能說明
`/usage` 指令顯示目前會話的 token 用量與預估花費、訂閱方案的用量上限與剩餘額度、以及各項資源的用量歸因與優化建議。`/cost` 與 `/stats` 為其別名；`/usage-credits` 用於管理超額用量額度（usage credits）。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/costs 與 commands 頁（2026-12 擷取）：
- Session 區塊：API 計價以 list price 本地估算（除非 managed settings 設了 `modelPricing`，此時標註 `at your organization's configured rates`）；1.1× data residency 費率會計入；`/clear` 後歸零重算。顯示 estimated cost、API 時間、牆鐘時間、增/刪行數、各模型用量（input/output/cache read/cache write）。{: .doc}
- **Prompt cache（main）** 行：請求數、cache 命中率（input tokens 佔比）、misses 次數與最近 miss 時間、預期 rebuild 次數、warm/cold 狀態（含 TTL）。需 v2.1.251+。{: .doc}
- **Plan usage breakdown**（Pro/Max/Ultra/Team/Enterprise）：按 skills、subagents、plugins、各 MCP server 歸因近期用量（各 ≥10% 才列出，含 share；可按 `d`/`w` 切換 24h/7d；數字為本機近似，不含其他裝置/claude.ai）。Recommendations 逐列給出建議（如「25% Trim CLAUDE.md · 49k tokens per request」）；按下 `f` 可讓 Claude 代為執行可執行的建議（v2.1.305+，Remote Control 連線中不可用）。{: .doc}
- **Loops** 列：列出近期最重的 `/loop`/session 排程任務（觸發次數、token、上次執行時間），v2.1.242+。{: .doc}
- **Usage credits**：顯示當月超額額度支出；Pro/Max/Ultra 看本機限額、Team/Enterprise 需有對你適用的限額；`/usage-credits` 指令開啟對應設定頁或向管理員請求（Enterprise 無帳務權限者）。非互動模式（`-p`）下不送出請求。{: .doc}
- 用量端點失敗（rate limit）時顯示最近 60 分鐘內的最後已知數據並標註 `Showing last-known usage`，按 `r` 重試；無歷史快照則明確報錯。{: .doc}
- `/cost` 與 `/stats` 為 `/usage` 別名。{: .doc}
- 組織層面用量/限額（Console workspaces、Spend limits、OTel 匯出、Claude apps gateway）不在 CLI 範圍，本 REQ 不含。{: .doc}

# 使用者故事
作為開發者，我希望在會話中隨時看到花了多少錢、離方案上限多遠、錢花在哪（哪個 MCP/subagent/skill），並獲得可直接執行的降載建議，避免 session 中途撞限額。

# 功能需求 (FR)
- FR-081-01：系統必須實作 `/usage`：顯示 Session 區塊——預估花費（USD）、API/牆鐘時長、行數增刪、分模型用量（含 cache 讀寫）。
- FR-081-02：系統必須在有可用 pricing 時以 list price 計價；若 managed settings 含 `modelPricing`，必須改用其費率並於輸出標註。
- FR-081-03：系統必須實作 Prompt cache 行：requests、命中率、misses（含最後 miss 時間與 recache tokens）、expected rebuilds、warm/cold 與 TTL；無 API cache 回報時顯示 `no prompt caching reported by the API`。
- FR-081-04：訂閱方案下必須顯示 plan usage bars（5 小時/7 天視窗），rate limit 時顯示最後已知數據＋`Showing last-known usage`（限 60 分鐘內）並支援 `r` 重試。
- FR-081-05：plan usage breakdown：按資源（skill/subagent/plugin/MCP server）歸因近期用量，列出 share ≥10% 者，並給出對應建議；`d`/`w` 切換 24h/7d；數字標明為本機近似。
- FR-081-06：`/cost`、`/stats` 必須為 `/usage` 別名；`/usage-credits` 於非互動模式（`-p`）不可用，印 `/usage-credits isn't available in this environment.`，不送出請求（照 CC，依 REQ-296 FR-296-03；PM 2026-12-22 裁決 OQ-1）。
- FR-081-07：`/clear` 後 Session 區塊歸零；statusline 的 `cost.*` 欄位與本指令一致。

# 非功能需求 (NFR)
- NFR-081-01：`/usage` 不得送出新的計費 API 請求（僅讀本機統計與 rate-limit 端點）；開啟時間 < 300ms（快取命中時）。
- NFR-081-02：花費數字必須明確標示為估算（非帳單依據），避免誤導。
- NFR-081-03：歸因/推薦計算失敗（如本地歷史缺失）不得阻塞 Session 區塊顯示，該區塊降級為「資料不足」提示。

# 驗收條件（可測試）
- AC-081-01：執行若干輪對話後 `/usage` 顯示非零花費、對應模型名稱與 token 分解；`/clear` 後再跑顯示歸零。
- AC-081-02：`modelPricing` 設 0.5 折後，同一會話的 Estimated cost 顯示為 list-price 的 50% 且標註 `configured rates`。
- AC-081-03：模擬 usage 端點 429 且本機有 30 分鐘內快照 → 顯示 Last-known 區塊與快照年齡；無快照 → 顯示明確錯誤而非空白。
- AC-081-04：設定一個已知高用量 MCP server 後，breakdown 列含該 server 且 share ≥10% 的行被列出；按 `d`/`w` 可切換視窗。
- AC-081-05：`/cost` 輸出與 `/usage` 相同內容；非互動 `ommd -p "/usage-credits"` 不送出任何網路請求（以 mock 驗證），輸出為 FR-081-06 的不可用訊息，結束碼 0（輸出文字於 SA-318 驗收）。

# 相依
- REQ-070-setup-token-command / REQ-064-auth-command（方案與認證狀態來源）。
- REQ-076-statusline（`cost.*`、`rate_limits.*`、`prompt_cache.*` 欄位同源）。
- REQ-034-max-budget-usd（預算上限為硬約束，與本顯示互補）。
- REQ-013-model-selection（modelPricing 依模型）。

# 建議里程碑
M2 — 與計費/用量相關的可見性功能；與 statusline、max-budget 同批。

# 開放問題
- ommd 是否實作 rate-limit 端點查詢（依賴後端支援），或退化為僅本地計數？
- `modelPricing` 的 managed-settings 傳遞方式（ommd 是否有組織管理平面）？
- `f` 快捷鍵（auto-fix 建議）是否同步實作，或先僅顯示建議？
- 本地歷史存放位置與保留期（預設 30 天？）是否對齊 `cleanupPeriodDays`？
