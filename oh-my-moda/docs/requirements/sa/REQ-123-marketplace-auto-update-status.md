# 功能描述
`/status` 新增「Marketplace auto-update」列：列出受 managed settings 管理、不會自動更新的 marketplace，並說明原因，讓組織成員一眼看出自己的 marketplace 為何停留在舊版本。

# Claude Code 行為（含來源）
- Claude Code 2.1.329（2026-11-19）changelog（Added 節），原文：
  - "Added a \"Marketplace auto-update\" row to `/status` that names managed marketplaces that get no automatic updates, and why"
- 來源：`https://code.claude.com/docs/en/changelog`（2026-12-05 取得）。
- 「managed marketplaces」指由組織的 managed settings 宣告／鎖定的 marketplace（例如經由 managed settings 指定預設 marketplace 來源或禁止自動更新）；「why」即說明其不自動更新的原因（例如政策設定為停用自動更新）。
- 相關既有需求：REQ-097-status-command（`/status` 介面）、REQ-063-plugin-command（marketplace 管理）、REQ-117-trust-prompt-settings-provenance（managed settings 來源呈現）、REQ-118-managed-hooks-load-failure-warning（managed settings 生效的警示模式）。

# 使用者故事
作為受組織 managed settings 管理的使用者，我希望 `/status` 直接列出哪些 marketplace 因組織政策不會自動更新、以及原因，以便我知道版本落後是政策使然而非故障，並知道該向管理員反映而不是自行處理。

# 功能需求 (FR)
- FR-123-01：當 managed settings 使任一 marketplace 不會自動更新時，`/status` Status 分頁必須顯示「Marketplace auto-update」列。
- FR-123-02：該列必須列出每個不自動更新的 managed marketplace 的名稱（識別方式沿用 marketplace 既有識別，如 `name@source`）。
- FR-123-03：該列必須為每個列出的 marketplace 附上不自動更新的原因（原因字串來自 managed settings 的對應宣告或其推導結果，如「組織政策停用自動更新」）。
- FR-123-04：無任何 managed marketplace 被停用自動更新時，該列必須不顯示或顯示明確的「無」狀態，不得留白或顯示誤導文字。
- FR-123-05：該列為唯讀展示，不得提供就地改寫 managed settings 的入口（managed settings 僅組織管理員可變更）。
- FR-123-06：該列資訊必須反映目前實際生效的 managed settings（含重載後的狀態），不得只顯示啟動時的快取而無法反映變更。

# 非功能需求
- NFR-123-01：該列渲染不得阻塞 `/status` 開啟；managed settings 讀取逾時（沿用 REQ-097-NFR-02 的 5 秒上限）時顯示「未知」而非卡住或假裝正常。
- NFR-123-02：原因字串不得洩漏 managed settings 的內部路徑或機敏內容，僅呈現對使用者有意義的說明。

# 驗收條件（可測試）
- AC-123-01：以測試 managed settings 宣告一個停用自動更新的 marketplace，`/status` 顯示該 marketplace 名稱與原因字串。
- AC-123-02：managed settings 未宣告任何停用自動更新的 marketplace 時，`/status` 不顯示該列（或顯示明確「無」）。
- AC-123-03：重載 managed settings（啟用一個原本停用的 marketplace 自動更新）後，`/status` 立即不再列出該 marketplace。
- AC-123-04：列出的原因文字來自 managed settings 宣告（或其推導），內容與宣告一致。

# 相依
- REQ-097-status-command（Status 分頁列位框架）
- REQ-063-plugin-command（marketplace 識別與管理）
- managed settings 機制（既有組織政策載入路徑）

# 建議里程碑
M2 — `/status` 的小型資訊列擴充；依賴 managed settings 已存在。

# 開放問題
- changelog 僅述「names managed marketplaces that get no automatic updates, and why」，未明示：原因字串的具體格式、列舉上限、是否含 marketplace 的來源 URL、是否涵蓋「因離線／逾時而本次未更新」等非政策性原因。
- 「managed marketplace」的確切判定條件（哪些 managed settings 鍵值觸發此列）未述明；實作前需對照官方文件或實測確認。
- 該列是否同時影響 `plugin marketplace list` 等其他介面的呈現，未述明。
