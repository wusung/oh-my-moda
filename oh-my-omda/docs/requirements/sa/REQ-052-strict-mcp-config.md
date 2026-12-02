# 功能描述
--strict-mcp-config 選項要求只使用來自 --mcp-config 的 MCP 伺服器，禁止自定義的 MCP 伺服器，以增強安全性和可預測性。

# Claude Code 行為（含來源）
當指定 `--strict-mcp-config` 時，Claude Code 會只允許使用通過 --mcp-config 選項明確配置的 MCP (Model Context Protocol) 伺服器，並禁止任何自定義或動態載入的 MCP 伺服器。這確保了所有 MCP 伺服器都是預先批准和明確指定的。【來源: claude --help】{: .claude-help}

# 使用者故事
作為一個關注安全性的系統管理員或開發者，我想要確保 Claude Code 只使用預先批准的 MCP 伺服器，防止潜在的惡意或未經授權的 MCP 伺服器被載入和使用。

# 功能需求 (FR)
FR-052-01: 系統必須接受 `--strict-mcp-config` 選項作為啟動參數
FR-052-02: 當指定 `--strict-mcp-config` 時，系統必須只允許使用來自 --mcp-config 的 MCP 伺服器
FR-052-03: 當指定 `--strict-mcp-config` 時，系統必須禁止任何自定義或動態載入的 MCP 伺服器
FR-052-04: 系統必須提供明確的錯誤訊息當嘗試使用未經批准的 MCP 伺服器時

# 非功能需求
NFR-052-01: 此選項的檢查不應該顯著增加啟動時間 ถ้ามีการใช้งาน MCP
NFR-052-02: 功能應該與 MCP 配置系統正確互動
NFR-052-03: 在未指定此選項時，系統應該允許標準的 MCP 伺服器載入行為（包括自定義伺服器）

# 驗收條件（可測試）
AC-052-01: 執行 `claude --strict-mcp-config --mcp-config <valid_config> --print "test"` 時，只有指定配置中的 MCP 伺服器應該被載入和可用
AC-052-02: 執行 `claude --strict-mcp-config --print "test"` 時（未提供 --mcp-config），系統應該不載入任何 MCP 伺服器
AC-052-03: 嘗試載入未在 --mcp-config 中指定的 MCP 伺服器時，系統應該返回適當的錯誤訊息

# 相依
- MCP 管理系統（必須能夠載入、驗證和管理 MCP 伺服器）
- 配置管理系統（必須能夠處理 --mcp-config 選項）

# 建議里程碑
M2 - 這是一個安全特性，建議在 MCP 功能穩定後添加

# 開放問題
- 具體怎麼樣的 MCP 伺服器會被視為「自定義」？
- 是否應該提供日誌或審計功能來追蹤哪些 MCP 伺服器被嘗試載入？
- 這個選項應該如何與其他 MCP 相關選項互動？