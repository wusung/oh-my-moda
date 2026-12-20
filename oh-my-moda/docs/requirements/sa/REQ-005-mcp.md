# 功能描述
MCP (Model Context Protocol) 是一種標準化的介面，允許 Claude Code 與外部服務或資料源進行交互。透過 `--mcp-config` 選項，使用者可以指定 MCP 伺服器配置檔案，以啟用工具呼叫、資源讀取等功能。

# Claude Code 行為（含來源）
`claude --help` 顯示 `--mcp-config` 選項，官方文件有 MCP 整合【來源: claude --help】。當指定 `--mcp-config` 時，Claude Code 會載入指定的 MCP 配置檔案，並允許透過內建的 mcp 工具與配置的 MCP 伺服器進行通訊。

# 使用者故事
作為一個開發者，我想要使用 MCP 標準與各種外部服務（如資料庫、API 服務等）進行互動，以擴充 Claude Code 的功能範疇，使其能夠存取和操作更多種類的資料和服務。

# 功能需求 (FR)
FR-005-01: 系統必須接受 `--mcp-config` 選項作為啟動參數
FR-005-02: 系統必須能夠載入和解析 MCP 配置檔案（JSON 格式）
FR-005-03: 系統必須提供內建的 `mcp` 工具，支援列出伺服器、讀取資源和呼叫工具操作（2026-12-20 註：工具暴露方式改以 REQ-287 為準——每個 server 的工具以 `mcp__<server>__<tool>` 個別工具提供給模型，SA-305）
FR-005-04: 內建的 `mcp` 工具必須能夠根據配置連接到指定的 MCP 伺服器
FR-005-05: 系統必須正確處理 MCP 伺服器的回應並將結果返回給使用者

# 非功能需求
NFR-005-01: MCP 配置載入不應該顯著增加啟動時間
NFR-005-02: MCP 工具呼應該具有良好的錯誤處理和回報機制
NFR-005-03: MCP 連接應該具有適當的逾時機制
NFR-005-04: 功能應該與現有的工具系統和權限系統正確互動

# 驗收條件（可測試）
AC-005-01: 執行 `claude --mcp-config <valid_config> --print "list configured mcp servers"` 時，應該返回配置中的 MCP 伺服器列表
AC-005-02: 執行 `claude --mcp-config <valid_config> --print "read resource from server X uri Y"` 時，應該返回指定伺服器的指定資源內容
AC-005-03: 執行 `claude --mcp-config <valid_config> --print "call tool on server X tool Z with args W"` 時，應該返回指定伺服器的指定工具執行結果
AC-005-04: 未提供 `--mcp-config` 時，mcp 工具應該不嘗試連接任何伺服器並返回適當錯誤訊息
AC-005-05: 提供不存在的 `--mcp-config` 檔案路徑時，系統應該返回適當的錯誤訊息
AC-005-06: 提供無效格式的 `--mcp-config` 檔案時，系統應該返回適當的錯誤訊息

# 相依
- MCP 管理系統（必須能夠載入、驗證和管理 MCP 伺服器）
- 配置管理系統（必須能夠處理 --mcp-config 選項）
- 工具系統（必須能夠註冊和執行 mcp 工具）

# 建議里程碑
M2 - 這是一個核心功能增強，應該在基礎工具和權限模式實作後添加

# 開放問題
- 是否應該支援 MCP 伺服器的動態增刪？
- 是否應該提供 MCP 連接的快取機制以提升效能？
- 是否應該支援不同的 MCP 傳輸方式（如 WebSocket 而非僅 HTTP）？

# 變更紀錄
- 2026-12-20：FR-005-03 加註，MCP 工具暴露方式與權限比對以 REQ-287（SA-305）為準。
