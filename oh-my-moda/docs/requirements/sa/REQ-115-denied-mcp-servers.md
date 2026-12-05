# 功能描述
`deniedMcpServers` 設定項的語義修正：以「名稱」列出的拒絕項目，現在只隱藏該名稱對應的 claude.ai connector，而不再波及同一 URL 下的其他 connector；若要封鎖同一 URL 底下的所有 connector，必須改為拒絕該 URL 本身。

# Claude Code 行為（含來源）
- Claude Code 2.1.330（2026-11-20）changelog，原文：
  - "Changed `deniedMcpServers` name entries to hide only the named claude.ai connector, not others at its URL; to block them all, deny its exact URL"
- 來源：`https://code.claude.com/docs/en/changelog`（2026-12-05 取得）。本行為針對 claude.ai connector（Claude.ai 內建連接器）與自訂 MCP server 的 URL 匹配。
- 既有 MCP 設定層級見 REQ-005-mcp、REQ-011-config-layers、REQ-052-strict-mcp-config。

# 使用者故事
作為組織管理員，我想以 managed settings 精準封鎖某個 claude.ai connector（例如某個外部服務），而不誤傷掛在同一個 URL 端點上的其他 connector；若我要整個端點封鎖，我希望寫一條 URL 規則就能做到，而不是逐一列舉名稱。

# 功能需求 (FR)
- FR-115-01：`deniedMcpServers` 中的「名稱」型項目，只能隱藏名稱與之完全相符的 claude.ai connector；不得因同一 URL 相同而隱藏其他 connector。
- FR-115-02：`deniedMcpServers` 中的「URL」型項目，必須封鎖該 URL 對應的所有 connector（不論名稱），含未來新增至該 URL 的項目。
- FR-115-03：被隱藏的 connector 不得出現在 `/mcp` 清單、工具搜尋、`claude mcp list` 輸出與除錯 log 的可用伺服器清單中（與「從未設定」不可區分，除非 debug log 明示被政策隱藏）。
- FR-115-04：隱藏僅影響「可用性」，不授予任何權限；未被隱藏的 connector 仍依既有權限/信任模型運作。
- FR-115-05：managed settings 的 `deniedMcpServers` 優先序不變（managed > user > project），且本語義變更不得放寬任何既有拒絕清單的效果（安全方向：名稱型項目僅縮小範圍，URL 型項目範圍不變）。
- FR-115-06：啟動時若 `deniedMcpServers` 同時含名稱與 URL 項目，兩者都須生效；衝突（某項目同時被兩者命中）以「拒絕」為準。
- FR-115-07：`/status` 或 `/mcp` 的診斷輸出應能區分「被政策隱藏」與「不存在」，至少在 debug log 中提供。

# 非功能需求
- NFR-115-01：隱藏動作不得發起對 connector 端點的額外網路請求（純本地過濾）。
- NFR-115-02：規則比對為精確字串比對（名稱比對名稱、URL 比對正規化後的 URL）；不做模糊或子網域推斷。
- NFR-115-03：變更 `deniedMcpServers` 後無需重啟即依一般 settings 熱重載行為生效（或明示需重啟）。

# 驗收條件（可測試）
- AC-115-01：設定 `deniedMcpServers: ["name:example"]`（名稱型）時，名稱為 `example` 的 connector 不出現；同 URL 下名稱為 `example2` 的 connector 仍然出現。
- AC-115-02：設定 `deniedMcpServers` 為 `https://<host>/mcp`（URL 型）時，該 URL 下所有名稱的 connector 均不出現。
- AC-115-03：同時設定 name 與 URL 兩種項目時，兩者皆生效。
- AC-115-04：移除名稱型項目後，對應 connector 重新出現（熱重載或重啟後）。
- AC-115-05：project settings 的 `deniedMcpServers` 不得覆寫 managed settings 的同名設定。

# 相依
- REQ-005-mcp（MCP 連線與管理）
- REQ-011-config-layers（settings 層級與優先序）
- REQ-052-strict-mcp-config（strict-mcp-config 旗標互動）
- REQ-066-mcp-subcommand（`claude mcp list` 輸出）

# 建議里程碑
M2 — 安全政策面設定；隨 MCP 設定系統一併交付。

# 開放問題
- changelog 未說明「名稱型」的確切鍵格式（是否為 `"name:xxx"` 前綴、或裸名稱、或與 URL 同陣列的字串型別區分規則）；實作前需對照官方 settings 文件或實測確認。
- URL 正規化規則（尾斜線、預設埠、大小寫）未述明。
- 被隱藏項目在 telemetry 中是否計數，未述明。
