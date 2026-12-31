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
- FR-081-08（D-240）：`modelPricing` 必須接受 Claude Code 的格式，只讀 managed 層。適用 `/usage`、狀態列、`-p` 的 `total_cost_usd` 與 `--max-budget-usd`。【來源: https://code.claude.com/docs/en/settings-reference 「modelPricing」，2026-12-23 存檔；未實測】

  ```json
  {"modelPricing": {"multiplier": 0.85, "overrides": {"claude-sonnet-4-6": {
    "input": 2.4, "output": 12, "cacheRead": 0.24, "cacheWrite5m": 3, "cacheWrite1h": 4.8}}}}
  ```

  - **判斷格式：** 物件含 `multiplier` 或 `overrides` 時，整個物件以 CC 格式解析；否則以 ommd 既有格式解析（FR-081-09）。
  - **`multiplier`：** 大於 0、不超過 10。套用在有單價的模型所算出的費用，不論有沒有 `overrides`，在 `overrides` 之後套用。沒有單價的模型（無 `overrides` 列、不在內建價格表）不套用。自訂供應商的模型只有在有完全相同鍵的 `overrides` 列時套用。
  - **`overrides`：** 鍵為模型 ID，值須有 `input`、`output`、`cacheRead`、`cacheWrite5m`、`cacheWrite1h` 五項，單位為每 1M tokens 美元，範圍 0～10000。舊鍵 `cacheWrite` 填入沒有寫的那一個快取寫入欄位。
  - **`longPrompt`：** 只限 Haiku 5.5（`claude-haiku-5-5`）的列，內容為 `abovePromptTokens: 100000` 與上述五項。以單次請求的提示 token 數判斷，不以會話累計判斷；分級規則與 D-238 相同。內容無效（費率缺少或無效、`abovePromptTokens` 不是 100000）時只捨棄 `longPrompt`，該列其餘費率照用。
  - **列的適用範圍：** 鍵是內建模型的 ID（不含日期與供應商前後綴）時，也適用該模型帶日期的 ID 與雲端供應商的 ID。帶日期的鍵與其他鍵只比對完全相同的 ID。兩者都符合時以完全相同者為準。REQ-323 的 `provider/model` 只比對完全相同的鍵。
  - **單價照寫的值使用：** `overrides` 的單價不乘 `/usage` 的 1.1；沒有 `overrides` 的內建模型維持現行計算，再乘 `multiplier`。
  - **無效內容：** 無效的列或 `multiplier` 單獨捨棄，其餘照用。任一寫入單價（`cacheWrite5m`、`cacheWrite1h`、`cacheWrite`）寫了但無效 → 整列捨棄，不以另一個鍵代替。
- FR-081-09（D-240）：ommd 既有格式照舊可用：單一數字、`{"<模型>": 倍率或費率, "*": …}`，以及 `…PerMillion` 別名。費率物件同時接受 `cacheWrite5m`、`cacheWrite1h`；只寫 `cacheWrite` 時兩種寫入都用它。
- FR-081-10（D-240）：下列情況必須警告一次，內容含鍵的路徑與原因：無效的值、無法辨識的鍵、CC 格式缺少必要費率（該列捨棄）、既有格式缺少費率（照舊以 0 計，但要說明）、CC 格式中混入既有格式的模型鍵（忽略該鍵）。警告寫到 stderr，`-p` 的 stdout 不受影響；狀態列不顯示警告。
- FR-081-03：系統必須實作 Prompt cache 行：requests、命中率、misses（含最後 miss 時間與 recache tokens）、expected rebuilds、warm/cold 與 TTL；無 API cache 回報時顯示 `no prompt caching reported by the API`。
- FR-081-04：訂閱方案下必須顯示 plan usage bars（5 小時/7 天視窗），rate limit 時顯示最後已知數據＋`Showing last-known usage`（限 60 分鐘內）並支援 `r` 重試。
- FR-081-05：plan usage breakdown：按資源（skill/subagent/plugin/MCP server）歸因近期用量，列出 share ≥10% 者，並給出對應建議；`d`/`w` 切換 24h/7d；數字標明為本機近似。
- FR-081-06：`/cost`、`/stats` 必須為 `/usage` 別名；`/usage-credits` 於非互動模式（`-p`）不可用，印 `/usage-credits isn't available in this environment.`，不送出請求（照 CC，依 REQ-296 FR-296-03；PM 2026-12-22 裁決 OQ-1）。
- FR-081-07：`/clear` 後 Session 區塊歸零；statusline 的 `cost.*` 欄位與本指令一致。
- FR-081-11（D-279，PM 2026-12-24）：輸入 token 以端點回報為準。
  - 助手回覆有端點用量時，該次請求的輸入 token 只採端點數字，不再加上使用者輸入、注入內容或工具結果的估算。
  - 沒有端點用量時才用估算，並標示「部分為本地估算」。逐次請求判斷，不以整個會話判斷。會話結尾沒有後續回覆的內容（例如請求中斷）也用估算並標示。
  - Session 區塊累加每次請求的數字；breakdown 的總量採同一規則。各資源的 token 可以估算，但 share 不得超過 100%。
  - 狀態列的 `cost.total_cost_usd` 採同一規則；`context_window` 依 REQ-076 FR-076-08 取最近一次請求，不適用本條。

# 非功能需求 (NFR)
- NFR-081-01：`/usage` 不得送出新的計費 API 請求（僅讀本機統計與 rate-limit 端點）；開啟時間 < 300ms（快取命中時）。
- NFR-081-02：花費數字必須明確標示為估算（非帳單依據），避免誤導。
- NFR-081-03：歸因/推薦計算失敗（如本地歷史缺失）不得阻塞 Session 區塊顯示，該區塊降級為「資料不足」提示。

# 驗收條件（可測試）
- AC-081-01：執行若干輪對話後 `/usage` 顯示非零花費、對應模型名稱與 token 分解；`/clear` 後再跑顯示歸零。
- AC-081-02：`modelPricing` 設 0.5 折後，同一會話的 Estimated cost 顯示為 list-price 的 50% 且標註 `configured rates`。
- AC-081-06（FR-08）：managed 設定為上例，`claude-sonnet-4-6` 用量為 input、output、快取讀取、5 分鐘寫入、1 小時寫入各 1M → 費用依序為 2.04、10.20、0.204、2.55、4.08；標註 `configured rates`。
- AC-081-07（FR-08）：只有 `multiplier: 0.5` → 所有有單價的模型為原費用的一半。`multiplier` 為 0、-1、11、`"x"` → 警告並忽略，`overrides` 照常生效。
- AC-081-08（FR-08）：只寫 `cacheWrite: 3` → 兩種寫入都是 3；另寫 `cacheWrite1h: 5` → 5 分鐘為 3、1 小時為 5。缺少 `output` → 該列捨棄並警告，其他列照用。
- AC-081-09（FR-08）：以 `claude-sonnet-4-6` 為鍵 → 帶日期的 ID 也適用。以 `my-alias` 為鍵 → `my-alias-2` 不適用。
- AC-081-10（FR-08）：Haiku 5.5 含 `longPrompt`，兩次請求的提示各為 60,000 tokens → 都用一般單價；一次請求 100,001 tokens → 用 `longPrompt` 單價。
- AC-081-18（FR-08）：鍵為帶日期的 ID → 只有該 ID 適用，不帶日期的 ID 用原價。
- AC-081-19（FR-08）：Haiku 5.5 列的 `longPrompt.abovePromptTokens` 寫 200000 → 警告，100,001 tokens 的請求用該列一般單價；寫 100000 → 用 `longPrompt` 單價。
- AC-081-20（FR-08）：`cacheWrite: 3` 另寫 `cacheWrite5m: -1` → 整列捨棄、用原價；拿掉 `cacheWrite5m` → 該列生效。
- AC-081-21（FR-08）：`multiplier: 0.5`、模型沒有單價 → `-p` 的預設價估算與未設定時相同；有單價的模型為一半。
- AC-081-11（FR-09）：`0.5`、`{"m": 0.5, "*": 0.8}`、只有 `cacheWrite` 的費率物件、`inputPerMillion` 等別名 → 結果與修改前相同。
- AC-081-12（FR-10）：`{"multiplier": 0.5, "m": 0.8, "overides": {}}` → `multiplier` 生效，`m` 與 `overides` 各警告一次。使用者層、專案層、`--settings` 的 `modelPricing` → 不生效。
- AC-081-03：模擬 usage 端點 429 且本機有 30 分鐘內快照 → 顯示 Last-known 區塊與快照年齡；無快照 → 顯示明確錯誤而非空白。
- AC-081-04：設定一個已知高用量 MCP server 後，breakdown 列含該 server 且 share ≥10% 的行被列出；按 `d`/`w` 可切換視窗。
- AC-081-05：`/cost` 輸出與 `/usage` 相同內容；非互動 `ommd -p "/usage-credits"` 不送出任何網路請求（以 mock 驗證），輸出為 FR-081-06 的不可用訊息，結束碼 0（輸出文字於 SA-318 驗收）。
- AC-081-13（FR-11）：模型 `claude-sonnet-4.5`，未設 `modelPricing`，端點每次請求回報 input 1,500、output 300。純文字兩輪 → 顯示 input 3,000、output 600、花費 $0.0198。含一次 MCP 呼叫、工具結果約 9,000 字元，共兩次請求 → 結果相同。
- AC-081-14（FR-11）：端點都不回報用量 → 顯示估算值並標示。同一會話先有回報、後沒有回報 → 前段採端點數字，後段採估算，並標示。
- AC-081-15（FR-11）：請求中斷，最後一則使用者輸入沒有回覆 → 該則計入估算並標示，之前的數字不變。
- AC-081-16（FR-11）：以 AC-081-13 的 MCP 會話查看 breakdown → share 以端點回報的總量為分母；工具結果的估算大於總量時顯示 100%，不超過。`/usage`、`/cost`、`/stats` 與同名子命令結果一致。
- AC-081-17（FR-11）：AC-081-13 的 MCP 會話，以及同時有、無端點用量的會話，各取一次狀態列 JSON → `cost.total_cost_usd` 與 `/usage` 的花費採用相同的 token 數；比對時以同一套費率換算（含是否乘 1.1）。AC-076-07～09 仍通過。

# 現況（2026-12-31，main `30f701c36`）
- FR-081-08～10 的上列行為在 `crates/oh-my-moda-config/src/model_pricing.rs`、`model_pricing/parse.rs`、`price_table.rs`、`run_cost.rs`。
- 沒有單價的模型在 `-p` 以預設價估算（`run_cost.rs` 的 `default_price`），不乘 `multiplier`。CC 對未知模型是否套用 `multiplier`：未查到。

# 相依
- REQ-070-setup-token-command / REQ-064-auth-command（方案與認證狀態來源）。
- REQ-076-statusline（`cost.*`、`rate_limits.*`、`prompt_cache.*` 欄位同源）。
- REQ-034-max-budget-usd（預算上限為硬約束，與本顯示互補）。
- REQ-013-model-selection（modelPricing 依模型）。

# 建議里程碑
M2 — 與計費/用量相關的可見性功能；與 statusline、max-budget 同批。

# 開放問題
- ommd 是否實作 rate-limit 端點查詢（依賴後端支援），或退化為僅本地計數？
- （D-240，2026-12-24）`longPrompt` 只支援 Haiku 5.5，與 CC 文件相同；其他模型寫了就警告並忽略該物件，其餘費率照用。
- `modelPricing` 的 managed-settings 傳遞方式（ommd 是否有組織管理平面）？
- `f` 快捷鍵（auto-fix 建議）是否同步實作，或先僅顯示建議？
- 本地歷史存放位置與保留期（預設 30 天？）是否對齊 `cleanupPeriodDays`？

# 變更紀錄
- 2026-12-31：回填 D-240 裁決並核對 main：FR-081-08 寫明 `longPrompt` 的限制、帶日期鍵、寫入單價無效、無單價模型不套 `multiplier`、`overrides` 不乘 1.1；新增 AC-081-18～21 與「現況」節。
