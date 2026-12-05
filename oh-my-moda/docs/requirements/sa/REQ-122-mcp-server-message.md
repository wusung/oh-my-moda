# 功能描述
在 `/mcp` 的單一伺服器頁面新增一列「Server message」，顯示拒絕連線的遠端 HTTP MCP 伺服器回傳的 JSON-RPC 錯誤訊息，讓使用者能直接看到伺服器端的拒絕原因，而不必只看到「連線失敗」。

# Claude Code 行為（含來源）
- Claude Code 2.1.329（2026-11-19）changelog（Added 節），原文：
  - "Added a \"Server message\" row to a server's page in `/mcp` that shows the JSON-RPC error message of a remote HTTP MCP server that refuses the connection"
- 來源：`https://code.claude.com/docs/en/changelog`（2026-12-05 取得）。
- 適用對象為「遠端 HTTP MCP 伺服器在 JSON-RPC 層拒絕連線／初始化」的情形；本機 stdio 伺服器的啟動失敗不適用（見開放問題）。
- 相關既有需求：REQ-066-mcp-subcommand（`/mcp` 管理面）、REQ-005-mcp（MCP 連線基礎）、REQ-011-config-layers（設定層）、REQ-052-strict-mcp-config。本 REQ 僅擴充伺服器頁面的顯示內容，不改變連線行為與核准流程。

# 使用者故事
作為使用遠端 HTTP MCP 伺服器的使用者，當伺服器拒絕連線時，我希望 `/mcp` 的伺服器頁面直接顯示對方回傳的 JSON-RPC 錯誤訊息（例如「此 token 無權限存取此資源」），以便立即判斷是憑證、權限還是伺服器端設定問題，而不必翻 log 或猜測。

# 功能需求 (FR)
- FR-122-01：對每個設定為遠端 HTTP（含 streamable HTTP）傳輸的 MCP 伺服器，其 `/mcp` 伺服器頁面必須提供「Server message」列。
- FR-122-02：當該伺服器在 JSON-RPC 交握（initialize 或後續請求）階段回傳 JSON-RPC error 回應並拒絕連線時，「Server message」列必須顯示該 JSON-RPC error 的 `message` 欄位原文。
- FR-122-03：若錯誤回應同時含 `data` 欄位，顯示內容至少包含 `message`；是否併列 `data` 屬實作細節（見開放問題），但不得靜默丟棄錯誤碼（`code`）。
- FR-122-04：伺服器未曾拒絕連線（正常連線中、從未連線、或最後一次為非 JSON-RPC 層失敗，例如 TCP／TLS／HTTP 狀態碼錯誤）時，「Server message」列必須呈現明確的空狀態（例如「無」或不顯示該列），不得殘留上一次工作階段的舊訊息。
- FR-122-05：「Server message」的內容僅為展示用途，不得據以自動重試、自動停用伺服器或改變核准狀態。
- FR-122-06：訊息顯示前必須經過終端機安全處理：去除或逸出控制字元，避免惡意或被入侵的伺服器藉錯誤訊息注入終端機控制序列。
- FR-122-07：錯誤訊息屬於伺服器提供的資料，UI 必須標示其來源為該伺服器（不可呈現為 oh-my-moda 自身的錯誤訊息）。

# 非功能需求
- NFR-122-01：顯示內容長度上限（超過截斷並提示已截斷），避免超長訊息破壞版面；具體上限為實作細節。
- NFR-122-02：僅在 `/mcp` 頁面按需讀取，不得因此對所有伺服器發起額外連線或輪詢。
- NFR-122-03：連線失敗時錯誤訊息可本地快取供顯示，但不得寫入任何會外傳的 log 或遙測（錯誤內容可能含機敏資料）。

# 驗收條件（可測試）
- AC-122-01：以測試用 HTTP MCP 伺服器在 initialize 回應 `{"jsonrpc":"2.0","id":1,"error":{"code":-32000,"message":"forbidden: bad token"}}`，`/mcp` 該伺服器頁面顯示含 "forbidden: bad token" 的「Server message」列。
- AC-122-02：伺服器正常回應 initialize 後，「Server message」列為空狀態（或不顯示）。
- AC-122-03：伺服器以 HTTP 401（非 JSON-RPC 錯誤體）拒絕時，「Server message」列不顯示偽造的 JSON-RPC 訊息，呈現明確的非 JSON-RPC 失敗描述或空狀態。
- AC-122-04：伺服器回傳含 ESC／CR 等控制字元的 `message` 時，終端機輸出不執行該控制序列。
- AC-122-05：顯示「Server message」前後，伺服器連線狀態與核准狀態皆不變（不觸發重連、不改變 `.mcp.json` 核准記錄）。

# 相依
- REQ-005-mcp（遠端 HTTP MCP 連線與 JSON-RPC 交握）
- REQ-066-mcp-subcommand（`/mcp` 伺服器頁面與互動）

# 建議里程碑
M2 — MCP 管理面診斷性強化；改動面小，不動連線本體。

# 開放問題
- changelog 僅述「shows the JSON-RPC error message」，未明示 `data` 欄位是否顯示、顯示上限、以及空狀態的具體文案；實作前需對照官方文件或實測確認。
- 「refuses the connection」是否涵蓋 initialize 之後的請求階段 JSON-RPC error，或僅限交握階段，未述明。
- 非 JSON-RPC 失敗（HTTP 4xx/5xx、TLS 錯誤、逾時）要不要共用同一列顯示、還是另列，未述明。
- 本機 stdio 伺服器的啟動失敗（stderr 輸出）是否也應納入同一列，未述明；本 REQ 預設僅涵蓋遠端 HTTP。
- 錯誤訊息是否需要在 session 重啟後保留（持久化）未述明；本 REQ 預設為工作階段內有效。
