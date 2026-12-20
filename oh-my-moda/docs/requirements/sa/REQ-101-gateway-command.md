> **狀態：不採用（PM 2026-12-20，見 backlog SA-302）** —— moda 不需要企業 gateway；與 REQ-284 一併不採用，不立任務。內容保留不改寫。

# 功能說明
`gateway` 啟動企業驗證/遙測網關，用於在企業環境中管理 Claude Code 的連線與資料上傳。

# Claude Code 行為（來源）
基於官方文件 commands（2026-12 擷取，原文摘錄）：
- `gateway [options]`：Run the enterprise auth/telemetry gateway. Options may include `--port`, `--host`, `--tls-cert`, `--tls-key`, etc.

# 使用者故事
作為企業管理員，我想要透過 `gateway` 指令啟動一個本地網關，以便在公司內網中統一管理 Claude Code 的連線、驗證和遙測上傳，確保符合公司的安全與合規政策。

# 功能需求 (FR)
- FR-101-01：系統必須實作 `gateway` 指令，接受常見的網路選項（如 `--port`, `--host`, `--tls-cert`, `--tls-key`）。
- FR-101-02：`gateway` 必須能夠啟動一個 HTTP/HTTPS 伺服器，代理 Claude Code 的請求至企業的認證與遙測服務。
- FR-101-03：`gateway` 必須在 Claude 回應進行中佇列執行（與其他指令相同的 queue 語義：Claude 回應完畢後執行）。

# 非功能需求 (NFR)
- NFR-101-01：網關必須支援 TLS 加密，以確保傳輸中的資料安全。
- NFR-101-02：網關必須記錄連線與請求的基本資訊（不記錄敏感內容），以便審計。

# 驗收條件（可測試）
- AC-101-01：`gateway --port 8080 --host 127.0.0.1` 應成功啟動伺服器，並能接受連線。
- AC-101-02：`gateway --tls-cert /path/to/cert.pem --tls-key /path/to/key.pem` 應啟動 HTTPS 伺服器。
- AC-101-03：在 Claude 回應進行中輸入 `gateway ...` → 於回合結束後執行，網關啟動成功。

# 相依
- REQ-011-config-layers（設定檔層級，用於持久化網關設定）
- REQ-003-slash-commands（指令佇列語義）

# 建議里程碑
M3 — 企業功能，與安全與遙測相關功能同批。

# 開放問題
- 網關應該支援哪些認證方式（例如 OAuth、SAML、企業 LDAP）？
- 網關是否應該提供網頁介面來設定和監控？
- 網關的資源使用上限如何控制（例如最大連線數、記憶體使用）？