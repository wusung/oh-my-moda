# 功能說明
`ommd setup-token` 子命令設定一個長效（long-lived）認證憑證，供無法走互動式登入的環境（CI、腳本、headless 主機）使用。ommd 版本的憑證**由 moda 平台簽發**，ommd 只負責接收、以 moda 端點驗證、安全儲存；ommd 不自行產生 token。

# Claude Code 行為（來源）
基於 `claude setup-token --help` 實際輸出：
- `claude setup-token`：設定長效認證 token；需要 Claude 訂閱。{: .claude-help}
- 無其他選項（僅 `-h, --help`）。
- Claude Code 的長效 token 由 Anthropic 以 OAuth 流程簽發，Claude Code 是該 OAuth 的 client。

# 與 Claude Code 的差異（moda 平台例外，PM 核准 2026-12-20）
依 AGENTS.md「對標 Claude Code」原則的例外條款（moda 平台本身的需要），本 REQ 不對標 Claude Code 的 OAuth 取 token 流程，理由：
1. ommd 實際呼叫的是 moda 端點（LiteLLM proxy），Anthropic OAuth 簽發的 token 無法用於該端點認證。
2. ommd 不是 Anthropic OAuth client，無法走 Claude Code 的 OAuth 取 token 流程。
3. moda 目前不提供簽發／撤銷 API（proxy 回 `No connected db`；LiteLLM 虛擬金鑰需 proxy DB 與 master key），因此 ommd 也無法向 moda 申請簽發。
4. 由 ommd 本地產生 token 對任何端點都無效（SA-090 重驗證實：本地亂數 token 送 moda 端點回 HTTP 400，見 docs/acceptance/SA-090.md 2026-12-20 重驗段與 PM 判定），故嚴禁本地產生。

結論：`setup-token` 改為「引導使用者提供 moda 簽發的長效憑證 → 以 moda 端點驗證 → 驗證成功才儲存」。

# 使用者故事
作為在 CI 或 headless 主機上執行自動化任務的開發者，我希望把 moda 簽發給我的長效憑證設定進 ommd，並在設定當下就確認它可用，之後非互動執行不必每次手動登入。

# 功能需求 (FR)
- FR-079-01：系統必須實作 `ommd setup-token`：引導使用者提供 moda 簽發的長效憑證，輸入方式限互動輸入（不回顯）或 stdin；憑證不得經由 argv 傳入，也不得出現在任何日誌。系統先以該憑證呼叫 moda 端點驗證可用，驗證成功才儲存並輸出確認訊息（確認訊息不含憑證本身）。系統嚴禁在本地產生 token。
- FR-079-02：長效憑證必須與互動式登入（`auth login`）的 session 分離儲存；移除長效憑證不影響互動登入，反之亦然。
- FR-079-03：憑證未通過 moda 端點驗證（HTTP 401／403，或其他表示憑證無效的回應）時，`setup-token` 必須明確報錯並以非零狀態退出，且不寫入任何檔案。系統不得以任何本地旗標判斷訂閱或憑證有效性（移除「Claude 訂閱」判斷與 `OMMD_CLAUDE_SUBSCRIPTION_ACTIVE` 環境變數）。
- FR-079-04：憑證的儲存位置與權限必須遵循憑證安全規範（見 NFR-079-01）；系統不得以明文寫入日誌或環境變數傾印。
- FR-079-05：憑證撤銷由 moda 伺服器端進行；ommd 的 `auth logout` 刪除本地憑證檔。使用已被撤銷的憑證時 moda 端點回 401，ommd 必須顯示明確訊息（憑證已失效，請重新執行 `ommd setup-token`）並以非零狀態退出。

# 非功能需求 (NFR)
- NFR-079-01：憑證儲存檔案權限必須為 0600，且僅屬於執行使用者；不得出現在任何日誌、錯誤訊息或遙測 payload 中。
- NFR-079-02：憑證由 moda 伺服器端簽發與撤銷；ommd 本地刪除憑證檔後不得留下可重放的殘留（暫存檔、備份檔、記憶體傾印）。
- NFR-079-03：`setup-token` 的網路交換必須使用 TLS；憑證驗證失敗時不得降級為不安全連線。

# 驗收條件（可測試）
- AC-079-01：以無效憑證（moda 端點或測試用假端點回 401／403）執行 `ommd setup-token`（憑證由 stdin 提供），輸出明確錯誤、非零退出，且隔離 HOME 內不產生任何憑證檔。
- AC-079-02：以有效憑證（端點驗證通過）執行 `ommd setup-token`，exit 0；憑證檔權限為 0600，檔內憑證與輸入一致；stdout／stderr 不含憑證本身。
- AC-079-03：設定後，移除其他認證來源（`OMMD_AUTH_TOKEN`、`OMMD_API_KEY` 等環境變數與 `auth login` session），只帶此憑證執行 `ommd -p "hi"`，認證成功並取得模型回覆。
- AC-079-04：以假端點對該憑證回 401 模擬伺服器端撤銷，執行 `ommd -p "hi"`，ommd 顯示「憑證已失效，請重新執行 setup-token」類明確訊息並非零退出。

# 相依
- REQ-064-auth-command（`auth` 子命令族；`setup-token` 是其長效憑證補充，兩者共用憑證儲存層；`auth logout` 刪除本地憑證檔）。
- REQ-011-config-layers（憑證儲存位置與設定層級模型）。

# 建議里程碑
M2 — 屬於自動化/CI 情境的認證能力，應與 auth 子命令同里程碑或緊接其後交付。

# 開放問題
- moda 若日後提供簽發／撤銷 API（需 LiteLLM proxy DB 與 master key 管理），再另開 REQ 支援由 ommd 直接向 moda 申請簽發與撤銷。
- 長效憑證的有效期限由 moda 決定，ommd 是否需在本地記錄設定時間／到期提醒？（目前不做，以端點 401 為準。）
- 是否需要支援多憑證（多機器）同時存在？（建議：與 `auth` 一致，單一當前憑證＋可重設。）

# 變更紀錄
- 2026-12-20：依 SA-090 驗收 FAIL（需求待釐清）與 PM 裁決修訂：新增「與 Claude Code 的差異（moda 平台例外）」；FR-079-01 改為由使用者提供 moda 簽發憑證並先經端點驗證、嚴禁本地產生；FR-079-03 改為端點驗證失敗即報錯不寫檔，移除訂閱判斷與 `OMMD_CLAUDE_SUBSCRIPTION_ACTIVE`；FR-079-05／NFR-079-02 改為 moda 伺服器端撤銷、本地 logout 刪檔、401 顯示失效訊息，刪除「本地亂數產生」；AC-079-01～04 改為可用假端點驗證；開放問題改記 moda 簽發 API 待日後另開 REQ。
