# 功能說明
`claude setup-token` 子命令設定一個長效（long-lived）認證 token，供無法走互動式瀏覽器登入的環境（CI、腳本、headless 主機）使用。需要 Claude 訂閱。

# Claude Code 行為（來源）
基於 `claude setup-token --help` 實際輸出：
- `claude setup-token`：設定長效認證 token；需要 Claude 訂閱。{: .claude-help}
- 無其他選項（僅 `-h, --help`）。

# 使用者故事
作為在 CI 或 headless 主機上執行自動化任務的開發者，我希望取得一個長效 token 供非互動環境認證，而不必每次手動登入。

# 功能需求 (FR)
- FR-079-01：系統必須實作 `claude setup-token`：執行後引導使用者完成長效 token 的產生／設定流程，並輸出可供後續設定使用的 token（或憑證寫入方式）。
- FR-079-02：長效 token 必須與互動式 OAuth 登入（`auth login`）的短效 session 分離儲存；撤銷長效 token 不影響互動登入，反之亦然。
- FR-079-03：未持有有效 Claude 訂閱時，`setup-token` 必須明確報錯並說明需要訂閱，不得產生無效 token。
- FR-079-04：token 的儲存位置與權限必須遵循憑證安全規範（見 NFR-079-01）；系統不得以明文寫入日誌或環境變數傾印。
- FR-079-05：系統必須提供撤銷/失效長效 token 的途徑（至少文件化於 `auth logout` 或對應子命令）。

# 非功能需求 (NFR)
- NFR-079-01：token 儲存檔案權限必須為 0600，且僅屬於執行使用者；不得出現在任何日誌、錯誤訊息或遙測 payload 中。
- NFR-079-02：token 必須以安全亂數產生，且可被伺服器端撤銷；本地刪除 token 不應留下可重放的殘留。
- NFR-079-03：`setup-token` 的網路交換必須使用 TLS；憑證驗證失敗時不得降級為不安全連線。

# 驗收條件（可測試）
- AC-079-01：在無訂閱的帳號下執行 `ommd setup-token`，輸出明確錯誤（需訂閱）且不產生任何 token 檔案。
- AC-079-02：在有效訂閱帳號下執行 `ommd setup-token`，成功輸出/儲存長效 token；token 檔案權限為 0600。
- AC-079-03：設定長效 token 後，以該 token 於非互動環境呼叫 API（如 `ommd --print "hi"` 且無互動登入）可成功認證。
- AC-079-04：撤銷該 token 後，使用同一 token 的請求以 401/未授權失敗。

# 相依
- REQ-064-auth-command（`auth` 子命令族；`setup-token` 是其長效憑證補充，兩者共用憑證儲存層）。
- REQ-011-config-layers（token 儲存位置與設定層級模型）。

# 建議里程碑
M2 — 屬於自動化/CI 情境的認證能力，應與 auth 子命令同里程碑或緊接其後交付。

# 開放問題
- 長效 token 的具體格式與有效期限由服務端決定，ommd 需否在本地記錄簽發時間/到期提醒？
- 是否需要支援多 token（多機器）同時存在？（建議：與 `auth` 一致，單一當前 token＋可重設。）
- ommd 走自有後端時，長效 token 的簽發方是誰（Anthropic API 直連 vs ommd 代理層）？
