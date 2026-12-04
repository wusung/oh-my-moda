# 功能說明
`claude auth` 子命令族提供帳號認證管理：登入（login）、登出（logout）、查詢狀態（status）。oh-my-moda 需要等效的認證機制，讓使用者管理 moda 端點的憑證（API key / 訂閱登入），而不必手動編輯設定檔。

# Claude Code 行為（來源）
基於 `claude auth --help` 與子命令 `claude auth login --help`、`logout --help`、`status --help` 顯示（原文）：
- `claude auth`：Manage authentication。
- `claude auth login`：Sign in to your Anthropic account。選項：`--claudeai`（Use Claude subscription, default）、`--console`（Use Anthropic Console (API usage billing) instead of Claude subscription）、`--email <email>`（Fill in the email address on the login page）、`--sso`（Log in with SSO）。
- `claude auth logout`：Log out from your Anthropic account。
- `claude auth status`：Show authentication status。選項：`--json`（Output as JSON, default）、`--text`（Output as plain text）。

以上輸出即為本需求之行為來源{: .claude-help}。

# 使用者故事
作為開發者，我希望用一個命令完成登入、登出與狀態查詢，讓 CLI 知道目前以哪個帳號／憑證呼叫模型端點，且不需要手動編輯 `~/.claude/settings.json` 或環境變數。

# 功能需求 (FR)
- FR-064-01：`ommd auth login` 必須啟動登入流程（瀏覽器 OAuth 或裝置碼流程），成功後將憑證安全儲存於使用者層級設定（如 `~/.moda/auth.json` 或 OS keychain）。
- FR-064-02：`ommd auth login --email <email>` 必須支援帶入 email 預填登入頁；`--sso` 必須走 SSO 流程。
- FR-064-03：`ommd auth login --console` 必須以 API 用量計費（Anthropic Console 類）憑證登入；未指定時使用訂閱（claudeai 類）模式。
- FR-064-04：`ommd auth logout` 必須清除已儲存的憑證；重複執行為冪等（已登出時回報已是登出狀態，不報錯）。
- FR-064-05：`ommd auth status` 必須顯示目前認證狀態（已登入/未登入、帳號識別、憑證來源、端點），預設輸出 JSON（`--text` 輸出純文字）。
- FR-064-06：憑證不得寫入專案目錄或任何會進版控的位置；檔案權限必須為僅擁有者可讀寫（如 0600）。

# 非功能需求 (NFR)
- NFR-064-01：`auth status` 不得發出網路請求（僅讀本地狀態），延遲不超過 100ms。
- NFR-064-02：`auth login` 全流程必須有逾時（預設 5 分鐘）與明確錯誤訊息（逾時、使用者取消、網路失敗）。
- NFR-064-03：任何錯誤輸出不得包含完整憑證或 token；日誌中一律遮罩（前 4 碼可見）。
- NFR-064-04：憑證儲存必須優先使用 OS keychain；fallback 為權限 0600 的檔案。

# 驗收條件（可測試）
- AC-064-01：執行 `ommd auth status` 於未登入狀態時，輸出 JSON 含 `"loggedIn": false` 類似欄位，退出碼 0。
- AC-064-02：完成一次 login 後，`ommd auth status --json` 顯示已登入及帳號識別；`ommd auth logout` 後再次 `status` 顯示未登入。
- AC-064-03：`ommd auth logout` 在未登入狀態執行，不報錯（冪等），退出碼 0。
- AC-064-04：寫入的憑證檔權限為 0600（`stat -c %a` 驗證）；`grep` 該檔案不得在任何日誌中完整出現。
- AC-064-05：`ommd auth login` 逾時或使用者取消時，輸出明確錯誤訊息且不殘留半完成憑證檔。

# 相依
- 設定檔層級機制（見 REQ-011-config-layers）
- 端點與 API key 設定（`~/.claude/settings.json` 相容層）

# 建議里程碑
M1 — 認證為所有 API 呼叫的前置條件，建議隨核心 CLI 一併實作

# 開放問題
- moda 端點的正式認證協定為何（OAuth、API key、或兩者並存）？
- 是否支援多帳號切換（profile）？
- `--sso` 對應到 moda 身分提供者的哪種設定？
