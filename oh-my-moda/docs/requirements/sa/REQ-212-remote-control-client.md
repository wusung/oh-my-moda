# 功能說明
`--remote-control-client <ADDR>` 選項讓 ommd 連線至既有的 remote control server（透過 TCP），以接收遠端指令或傳遞狀態，依賴環境變數 `OMMD_REMOTE_KEY` 進行身份驗證。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/tools-reference（2026-12-05 讀取）：
- `--remote-control-client`：連線至遠端控制伺服器，允許遠端會話與指令傳遞。
- 需要設定 `OMMD_REMOTE_KEY` 環境變數作為共享密鑰以驗證連線。
- 預設連接埠為 15001，可透過 `<ADDR>` 指定 host:port。

# 使用者故事
作為 DevOps 或遠端除錯人員，我希望能透過 `--remote-control-client` 將 ommd 連線至中央控制伺服器，以統一管理多個終端機會話或接收遠端觸發的命令。

# 功能需求 (FR)
- FR-212-01：當指定 `--remote-control-client <ADDR>` 時，ommd 必須嘗試透過 TCP 連線至 `<ADDR>`（host[:port]，port 預設 15001）。
- FR-212-02：連線過程必須讀取環境變數 `OMMD_REMOTE_KEY` 作為驗證憑證；若未設定，連線應失敗並回報錯誤。
- FR-212-03：成功連線後，ommd 應能接收遠端發送的指令（依遠端控制伺服器協議）並作為本地 tool call 或系統事件處理。
- FR-212-04：ommd 應能向遠端伺服器發送狀態更新或事件通知（如會話開始/結束、tool call 結果），依遠端控制伺服器所定義的雙向通訊。
- FR-212-05：連線失敗時（如網路不可達、驗證失敗），ommd 必須在 stderr 輸出明確錯誤訊息，並依使用者選擇的互動模式決定是否繼續啟動（預設應繼續但不啟用遠端控制功能）。

# 非功能需求 (NFR)
- NFR-212-01：遠端控制連線的建立必須在啟動序列中完成，增加開銷不超過 100ms（含 TCP 三次握手與驗證）。
- NFR-212-02：所有經遠端控制傳遞的資料必須以 UTF-8 編碼，且不得超過單訊息 64KB（以免造成阻塞）。
- NFR-212-03：遠端控制功能不得干擾 ommd 的標準輸入/輸出（stdin/stdout），除非使用者顯式透過遠端指令要求。

# 驗收條件（可測試）
- AC-212-01：在本機啟動一個遠端控制伺服器（聆聽 15001），設定 `OMMD_REMOTE_KEY=secret`，執行 `ommd --remote-control-client 127.0.0.1:15001 --print "test"` → 應成功連線並能正常執行 print 指令。
- AC-212-02：未設定 `OMMD_REMOTE_KEY` 時，同命令應失敗並顯示驗證錯誤訊息。
- AC-212-03：指定錯誤的 address（如不可達的 IP）應導致連線失敗錯誤，ommd 仍應啟動但不具遠端控制功能。
- AC-212-04：透過遠端伺服器發送一個簡單的 `echo` 指令，ommd 應能執行並將結果回傳給遠端伺服器（依伺服器實作而定）。

# 相依
- REQ-047-remote-control.md（遠端控制伺服器端）
- REQ-048-remote-control-prefix.md（遠端控制 session 名稱前綴）

# 建議里程碑
M3 — 遠端控制功能屬於進階運維需求。

# 開放問題
- 是否應該支援 TLS 加密的遠端控制連線？需 security 小組評估。
- 遠端控制指令的格式與語義應該參考哪種標準（例如 LSP、自訂 JSON）？需 lead 與 PM 定義。

# 變更紀錄
- 2026-12-06：初版。依據 ommd --help 中 `--remote-control-client` 說明撰寫。