# 功能描述
設定檔層級功能允許用戶透過 --settings 和 --setting-sources 選項載入自訂設定檔或指定要載入的設定來源（用戶、專案、本地），提供彈性的配置管理和環境適應能力。

# Claude Code 行為（含來源）
基於 `claude --help` 顯示的選項：
- `--settings <file-or-json>`: 設定檔或 JSON 字串來載入更多設定
- `--setting-sources <sources>`: 逗號分隔的設定來源列表來載入（用戶、專案、本地）【來源: claude --help】{: .claude-help}

此外，幫助文件表明：Anthropic auth 是嚴格的 ANTHROPIC_API_KEY 或 apiKeyHelper 透過 --settings（OAuth 和 keychain 永不讀取）。第三方提供者（Bedrock/Vertex/Foundry）使用 --settings。系統也會忽略使用者、專案和本地設定檔案（管理設定和 --settings 仍然適用；加上 --strict-mcp-config 以跳過 MCP 伺服器；同時也不會載入插件語言。【來源: claude --help】{: .claude-help}

# 使用者故事
作為一個開發者或系統管理員，我想要能夠自訂 Claude Code 的行為以適應不同的專案需求和環境限制，這樣我就可以在不修改全局設定的情況下為特定專案啟用或禁用特定功能。此外，我想要能夠載入不同來源的設定（用戶級別、專案級別、本地級別）來實現設定的層疊和覆蓋，這將使我在團隊協作和多環境部署時更具靈活性和控制力。

# 功能需求 (FR)
FR-011-01: 系統必須接受 `--settings <file-or-json>` 選項來載入設定檔或 JSON 字串
FR-011-02: 系統必須接受 `--setting-sources <sources>` 選項來指定要載入的設定來源（用戶、專案、本地）
FR-011-03: 當同時指定 --settings 和 --setting-sources 時，系統必須適當合並設定，其中 --settings 有最高優先級
FR-011-04: 系統必須提供方式來查看當前載入的所有設定
FR-011-05: 系統必須適當處理 --settings 中的第三方提供者特定設定（如 Bedrock/Vertex/Foundry）
FR-011-06: 當使用 --strict-mcp-config 時，系統必須忽略使用者、專案和本地設定檔案，但仍應用管理設定和 --settings 設定

# 非功能需求
NFR-011-01: 設定載入處理不應該顯著增加啟動時間
NFR-011-02: 系統應該提供清晰的文檔說明設定檔的格式和支援的 JSON 結構
NFR-011-03: 系統應該適當處理無效的設定檔或 JSON 字串（應該提供警告但繼續使用預設行為）
NFR-011-04: 設定來源的解析應該一致地支援用戶、專案和本地三種標準來源

# 驗收條件（可測試）
AC-011-01: 執行 `claude --settings ./custom-settings.json --print "test"` 時，系統應該載入指定的設定檔
AC-011-02: 執行 `claude --setting-sources user,project --print "test"` 時，系統應該只載入用戶和專案設定來源
AC-011-03: 執行 `claude --settings '{"theme":"dark"}' --print "test"` 時，系統應該載入提供的 JSON 字串設定
AC-011-04: 執行 `claude --settings ./settings.json --setting-sources user --print "test"` 時，系統應該合並設定檔和用戶設定，其中設定檔優先
AC-011-05: 執行 `claude --strict-mcp-config --settings ./settings.json --print "test"` 時，系統應該套用 --settings 設定但忽略使用者、專案和本地設定檔

# 相依
- 設定管理系統（必須能夠載入、解析和合並不同來源的設定）
- 檔案系統存取（必須能夠讀取指定的設定檔路徑）
- JSON 解析系統（必須能夠解析 --settings 提供的 JSON 字串）
- 設定優先級系統（必須能夠正確處理不同設定來源間的優先級）
- 第三方提供者整合（必須能夠處理特定提供者的設定格式）

# 建議里程碑
M1 - 這是一個基礎的設定管理功能，應該在實作的最初階段就完成

# 開放問題
- 設定檔應該使用什麼格式（JSON、YAML、TOML 等）？
- 是否應該支援設定檔的繼承或覆蓋機制？
- 使用者、專案和本地設定的具體路徑應該如何決定？
- 是否應該提供方式來設定預設的設定檔位置？
- 設定變更應該在運行時生效还是需要重啟？