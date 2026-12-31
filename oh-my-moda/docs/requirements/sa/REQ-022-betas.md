# 功能描述
Beta 功能選項 (--betas) 允許用戶在 API 請求中包含 Beta 標頭，以啟用 Claude Code 尚未正式發布的實驗性功能，僅限於使用 API 金鑰的用戶。

# Claude Code 行為（含來源）
基於 `claude --help` 顯示的選項：
- `--betas <betas...>`: Beta 標頭以包含在 API 請求中（僅限 API 金鑰用戶）【來源: claude --help】{: .claude-help}

# 使用者故事
作為一個想要提前體驗和測試 Claude Code 新功能的開發者或早期採用者，我想要能啟用 Beta 標頭來測試尚未穩定 release 的功能，這樣我就可以提供回饋並協助改進產品。同時，我了解這些功能可能不穩定且僅在特定環境下可用。

# 功能需求 (FR)
FR-022-01: `--betas <betas...>` 指定要加入的 beta 名稱，只在 `-p` 生效；沒有 `-p` 時印一行警告後忽略、照常啟動。環境變數 `OMMD_BETAS`（舊名 `ANTHROPIC_BETAS` 為後備）在 `-p` 與互動模式都生效。兩者都設時合併（旗標在前）並去重。
FR-022-02: 只加在 Anthropic Messages 協定的請求（含子代理與壓縮摘要），合併成一個 `anthropic-beta` 標頭；模型清單、OpenAI 相容協定、檔案下載、MCP 不送。`OMMD_CUSTOM_HEADERS` 也設 `anthropic-beta` 時以自訂標頭為準。
FR-022-03: CC 限 API 金鑰使用者。ommd 送往 Messages 端點的憑證都是 API 金鑰，不另做判斷。
FR-022-04: 啟用中的清單寫入 debug log；`/status` 的顯示在 `/status` 完成後加上。
FR-022-05: 值以逗號或空白切分，合法字元為英數、`-`、`_`、`.`；不合法的值警告後略過，其餘照送，不影響結束碼。不檢查名稱是否真實存在。

# 非功能需求
NFR-022-01: Beta 標頭的處理不應該顯著增加啟動時間或 API 請求延遲
NFR-022-02: 系統應該提供清晰的文檔說明可用的 Beta 標頭及其對應功能
NFR-022-03: 系統應該適當處理 Beta 功能的不穩定性（例如：提供降級機制或明確的錯誤訊息）
NFR-022-04: Beta 功能應該與其他控制選項（如 --model、--effort）正常互動

# 驗收條件（可測試）
AC-022-01: `ommd -p test --betas "example-beta"` → Messages 請求的 `anthropic-beta` 含 `example-beta`。對照：拿掉旗標 → 不含。
AC-022-02: `--betas "beta1,beta2"` 加 `OMMD_BETAS=beta2,beta3` → 標頭依序含 `beta1`、`beta2`、`beta3` 各一次。
AC-022-03: 沒有 `-p` 帶 `--betas` → 一行警告，互動照常啟動，請求不含該值。對照：改用 `OMMD_BETAS` → 含該值、沒有警告。
AC-022-04: 開啟 debug log → 有啟用中的 beta 清單。
AC-022-05: `-p --betas "ok-beta,bad!!"` → 一行警告、標頭只含 `ok-beta`、結束碼與合法值時相同。

# 相依
- API 請求系統（必須能夠自訂請求標頭）
- 驗證系統（必須能夠區分 API 金鑰用戶與其他驗證方式）
- 標頭管理系統（必須能夠解析和合併多個 Beta 標頭）
- 警告系統（必須能夠在檢測到問題時提供適當的使用者警告）

# 建議里程碑
M1 - 這是一個進階的功能測試選項，但因其對早期反饋的價值，建議在實作的最初階段就完成基礎框架

# 開放問題
- 有哪些具體的 Beta 標頭可用，以及它們對應什麼實驗性功能？
- 是否應該提供方式來列出所有可用的 Beta 標頭？
- 系統應該如何處理與 Beta 功能相關的錯誤或異常行為？
- 是否應該在配置文件中提供持久化設置 Beta 標頭的選項？

# 變更紀錄

- 2026-12-31：依 lead 裁決回寫（`docs/notes/swe/SA-022.md`「裁決」）：FR-022-01～05、AC-022-01～05。
