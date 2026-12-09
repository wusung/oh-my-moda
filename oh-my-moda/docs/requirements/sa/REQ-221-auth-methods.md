# 功能描述
定義 ommd 的登入功能，包括支援的認證方法、設定入口、優先順序以及 auth status 的顯示方式。基於 opencode（Claude Code）與 omp（oh-my-pi）的交集，並納入 moda API key 作為預設支援的登入方式。

# Claude Code 行為（含來源）
參考現有 REQ 檔案：
- REQ-064-auth-command.md：基於 `claude auth --help` 與子命令 `claude auth login --help`、`logout --help`、`status --help`
- REQ-079-setup-token-command.md：基於 `claude setup-token --help` 
- REQ-101-device-code-flow.md：基於 `claude --help` 顯得的 `--device-code-flow` 選項

opencode（Claude Code）支援的登入方式：
1. 互動式登入（瀏覽器 OAuth／裝置碼流程）：
   - `--claudeai`（使用 Claude 訂閱，預設）
   - `--console`（使用 Anthropic Console/API usage 計費）
   - `--email <email>`（預填登入頁Email）
   - `--sso`（使用 SSO 登入）
2. 長效 token 設定：`setup-token`（需要 Claude 訂閱）
3. 裝置碼流程：`--device-code-flow`

# 使用者故事
作為開發者，我希望 ommd 能夠支援多種標準認證方法，讓我可以根據我的環境和需求選擇適當的登入方式，同時確保 moda API key 作為預設登入方式始終可用，不需要複雜的設定即可開始使用 ommd。

# 功能需求 (FR)
FR-221-01: 系統必須支援 opencode 與 omp 兩者都支援的登入方式（交集）作為標準認證方法。
FR-221-02: 系統必須將 moda API key 設定為預設登入方式，未做任何顯式登入設定時自動使用此方式。
FR-221-03: 系統必須提供命令介面來設定、更新和清除 moda API key，同時保留現有的設定檔與環境變數設定方式。
FR-221-04: 當 moda API key 與交集內其他登入方式並存時，系統必須遵守明確的優先順序規則。
FR-221-05: `ommd auth status` 必須顯示目前生效的登入方法來源。
FR-221-06: 系統必須提供完整的登入／登出／狀態查詢子命令族，行為與 Claude Code 的 `auth` 子命令族等效。

# 非功能需求 (NFR)
NFR-221-01: 憑證不得出現在日誌、錯誤訊息或環境傾印中；日誌中_token_只能顯示前 4 碼。
NFR-221-02: 憑證儲存檔案權限必須為 0600，且僅屬於執行使用者。
NFR-221-03: 所有認證流程必須有明確的逾時機制和錯誤處理。
NFR-221-04: 認證狀態查詢（auth status）不得發出網路請求，僅讀取本地狀態。

# 驗收條件（可測試）
AC-221-01: 未設定任何登入方式時，執行 `ommd auth status` 應該顯示目前使用 moda API key 作為登入方式。
AC-221-02: 設定 moda API key 後，`ommd auth status` 應該顯示目前使用 moda API key 作為登入方式。
AC-221-03: 設定其他登入方式（來自 opencode∩omp 交集）後，系統應該依據優先順序規則決定哪一方法生效。
AC-221-04: 執行 `ommd auth login` 應該啟動適當的登入流程。
AC-221-05: 執行 `ommd auth logout` 應該清除目前的登入狀態。
AC-221-06: moda API key 的設定、更新和清除命令應該正常運作。

# 相依
- REQ-011-config-layers（設定檔層級機制）
- REQ-064-auth-command（auth 子命令族基礎）
- REQ-079-setup-token-command（長效 token 支援）
- REQ-101-device-code-flow（裝置碼流程支援）
- 配置層機制（必須能夠處理 moda API key 的輸入／更新／清除）

# 與現有 REQ 的關係

- REQ-064-auth-command：本 REQ 擴充並具體化 REQ-064，未取代；兩者可並存
- REQ-079-setup-token-command：本 REQ 與 REQ-079 互補，REQ-079 焦點在 setup-token 指令，本 REQ 覆蓋完整登入流程；未取代
- REQ-101-device-code-flow：本 REQ 與 REQ-101 互補，REQ-101 焦點在 device-code-flow，本 REQ 覆蓋完整登入流程；未取代

# Backlog 處置建議

- SA-064、SA-084（疑似重複）：建議併入本 REQ 實作範圍，由 PM 決定是否保留為別任務
- SA-090、SA-181：與本 REQ 範圍相關，建議評估是否需調整優先序或併入考量
- SA-205：已另請 PM 從 v0.2.0 排除並標 Redo（見 handoff/SA-205-exclude-pm.md），與本 REQ 無衝突

# 建議里程碑
M1 — 認證為所有 API 呼叫的前置條件，建議隨核心 CLI 一併實作

# 開放問題
- OQ-1: opencode 與 omp 確切的交集是什麼？需要進一步查證 omp（oh-my-pi）實際支援的登入方式。
- OQ-2: moda API key 的優先順序應該設定為最高（在所有其他方法之上），還是應該有特定的規則？
- OQ-3: 當多種認證方法同時可用時，auth status 應該顯示所有可用方法還是只顯示目前生效的方法？
- OQ-4: 是否需要提供命令來顯示所有可用的認證方法及其狀態？
