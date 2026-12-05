# 功能說明

Claude Code 的 **tool search（工具搜尋）**：MCP 工具預設不全部放進 context，只載入 tool 名稱與 server instructions；模型需要時以 `ToolSearch` 工具搜尋並動態載入完整定義，降低 context 占用。本 REQ 規格化 ommd 對齊此機制。

現況：ommd **完全沒有**此機制，且缺少其前提——MCP 傳輸層（`crates/oh-my-moda-agent/src/tool/mcp.rs` 僅為 allow-list 閘門，`--mcp-config` 驗證後在 transport 步驟即失敗；無 stdio／HTTP JSON-RPC、無 tools/list、無動態註冊）。因此本 REQ 的相依鏈是 REQ-005（MCP 本體）→ 本 REQ。相關既有項：`permission_rules.rs` 已將 `toolsearch` 列為合法工具名 token；REQ-169（PreToolUse `defer`／`tool_deferred`）處理的是「單次工具呼叫的延遲恢復」，與 MCP 工具的「發現式載入」不同機制，本 REQ 不涵蓋 `defer` 語意。

# Claude Code 行為（來源）

來源：https://code.claude.com/docs/en/mcp.md（2026-12-05 讀取，`Scale with MCP tool search` 各節）；工具總表 https://code.claude.com/docs/en/tools-reference.md（`ToolSearch`：搜尋並載入 deferred tools，需 tool search 啟用）。要點（逐字語意）：

**預設行為與降級**
- tool search **預設啟用**：MCP 工具延遲載入，僅 tool 名稱與 server instructions 啟動時進 context。
- 模型要求：Claude Opus 4／Sonnet 4／Haiku 4.5 及之後（含 Google Cloud Agent Platform 上同代模型）。更早模型：全部 MCP 工具啟動即載入，`ENABLE_TOOL_SEARCH=true` 也無法覆寫。
- Microsoft Foundry（Azure 託管部署）：server 端拒絕所需 beta，Claude Code 偵測到拒絕後改為啟動即載入；`ENABLE_TOOL_SEARCH` 無法覆寫。
- `CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS` 設置 → tool search 保持關閉；事後設 `ENABLE_TOOL_SEARCH` 也無法覆寫（v2.1.227+ 起可經 managed settings 在此變數下保持開啟）；HIPAA 設定 session tool search 關閉且無法開啟。
- MCP server 連線失敗時：tool search 啟用 → Claude Code 告知 Claude 哪個 server 失敗及原因（Claude 回應中說明），且 `ToolSearch` 找不到工具時結果中也帶連線錯誤資訊；未啟用 tool search → 不告知 Claude。
- 會話中 server 連線完成：tool search 啟用時，Claude Code 在同一 turn 的下一次請求列出該 server 的工具名，Claude 可直接搜尋並呼叫，不必等下一個使用者訊息。
- server 對 auth 有需求（`-p`／Agent SDK）：tool search 啟用時告知 Claude 該 server 工具在授權前不可用。
- `ToolSearch` 被 `deny` 或省略於 `--tools` → MCP 工具啟動即載入；但請求仍可能帶 `defer_loading` 佔位欄位；gateway 拒絕該欄位時見 gateway 節。

**`ENABLE_TOOL_SEARCH` 環境變數**（可設於 settings `env`）：

| 值 | 行為 |
|---|---|
| （未設） | 全部 MCP 工具 deferred、按需載入；Opus 4／Sonnet 4 之前模型、較早 Agent Platform 模型、Azure Foundry 部署除外（啟動即載入） |
| `true` | 同未設 |
| `auto` | 門檻模式：deferred 定義總量 < context window 的 10% 時啟動即載入；≥10% 時 tool search 啟用 |
| `auto:N` | 自訂百分比，N∈[0,100]，如 `auto:5` |
| `false` | 全部啟動即載入，不 defer |

- `auto` 模式下一旦同一會話內啟用過 tool search，之後即使總量降回門檻以下，已 deferred 的工具仍維持載入需搜尋（`/context` 顯示 `(deferred)`／`(loaded on-demand)`）。

**ToolSearch 工具**
- 啟用時取代 `WaitForMcpServers`（後者僅在 tool search 關閉時出現）；server 仍在連線時，等待發生在 `ToolSearch` 呼叫內部。
- 搜尋比對對象：tool 的 description（searchable 部分為前 16,384 字元，見下）；無匹配時結果含連線失敗原因。

**大小上限**
- server instructions 與「啟動即載入」tool description：預設 **4,096 字元**；經 tool search 載入的 tool description：**16,384 字元**。超限在上限處截斷（Claude 只看見前段）。
- `CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH`（v2.1.280+）：設為一個數字字元數，同時覆寫兩個上限（例 `8192`）。
- v2.1.296 前短上限為 2,048；v2.1.295 前對所有 description 皆適用短上限。
- 工具 `_meta` 設 `anthropic/alwaysLoad: true` → 該工具啟動即載入；server 作者可設 `false`（v2.1.285+，僅當配置端設 `alwaysLoad: true` 時生效；`--mcp-config`／Agent SDK／plugin 來源的 server 適用）。`alwaysLoad: true`（server 配置）使啟動等待該 server（上限 5 秒連線逾時）；有 `cached` 條目的遠端 server 用快取、不擋啟動。
- server 配置 `alwaysLoad: false`（v2.1.287+）→ 該 server 全部工具 deferred，含標記 `alwaysLoad: true` 的工具；未設 `alwaysLoad` 時，標記 `true` 的工具啟動即載入。

**Gateway（`ANTHROPIC_BASE_URL` 指向 gateway）**
- Gateway 必須轉發 `defer_loading` tool 欄位、`tool_reference` 區塊與 `anthropic-beta` header。tool search 在 gateway 後預設啟用（v2.1.304 前：僅 `ENABLE_TOOL_SEARCH=true|auto|auto:N` 才啟用）。
- v2.1.305+：`400`／`422` 時可自動重試一次「無 tool search」請求；重試成功無提示，MCP 工具改為啟動即載入；稍後會再試 tool search（代價是再收到一次拒絕）。

**請求格式（wire）**
- deferred 工具以 `defer_loading` 標記出現在 tools 陣列；模型回應以 `tool_reference` 區塊引用；請求需帶對應 `anthropic-beta` header。

# 使用者故事

作為接入大量 MCP server 的開發者，我希望會話啟動時不必把數十上百個 MCP 工具定義全部塞進 context，而是由模型按需 `ToolSearch` 搜尋並載入需要的工具——否則 context 被工具定義吃掉、成本上升、模型注意力分散。

# 功能需求 (FR)

- FR-183-01：**前置條件**：本 REQ 僅在 REQ-005（MCP 傳輸：stdio＋HTTP JSON-RPC、tools/list、動態工具註冊）落地後可實作；本 REQ 不含 MCP 傳輸本體。
- FR-183-02：**啟用條件**：tool search 僅在下列條件全部成立時啟用：(a) 會話模型支援（Opus 4／Sonnet 4／Haiku 4.5 或更新；moda 端點上無法判別世代時，以 moda 平台書面確認為準，未確認前不啟用）；(b) `ENABLE_TOOL_SEARCH` ≠ `false` 且 `CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS` 未設；(c) 非 HIPAA-config session（若 ommd 未來支援）；(d) 目標端點（直連 moda 或 gateway）接受 `defer_loading`／`tool_reference`／`anthropic-beta`（以首次請求的 4xx/422 為探測訊號，見 FR-183-08）。不滿足 → 全部 MCP 工具啟動即載入（現行行為）。
- FR-183-03：**環境變數語意**：`ENABLE_TOOL_SEARCH` ∈ {（未設）, `true`, `auto`, `auto:N`, `false`}。`auto`／`auto:N`（N∈[0,100] 整數，非法則 fallback 為 `auto`）＝門檻模式：session 啟動時計算 deferred 工具定義總 token 數占 model context window 的比例，< 門檻（預設 10%）→ 啟動即載入；≥ 門檻 → tool search 啟用；一旦於該會話啟用，後續即使降回門檻下仍維持 deferred（sticky）。`false` → 全部 upfront，不可被 `--tools` 或其他設定重新開啟。
- FR-183-04：**ToolSearch 工具**：註冊內建工具 `ToolSearch`（權限預設允許、不提示；可被 `permissions.deny`／`--disallowedTools` 以 `ToolSearch` 名拒絕，拒絕後 MCP 工具改為啟動即載入但請求仍可能帶 `defer_loading` placeholder）。ToolSearch 對 deferred 工具執行關鍵字搜尋，回傳匹配工具的完整定義（≤16,384 字元截斷）；無匹配時回傳含「無匹配＋相關 server 連線失敗原因（若有）」的結果。查詢語法（關鍵字 vs `select:<name>`）依 Anthropic 官方 schema 實作，ommd 不自訂語法（見 OQ-1）。
- FR-183-05：**Deferred 描述上限**：upfront 工具與 server instructions 上限 4,096 字元；經 ToolSearch 載入的工具描述上限 16,384 字元；`CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH=<n>`（正整數字元數）同時覆寫兩上限。截斷在上限處硬切，不加省略號註記（對齊 CC）。
- FR-183-06：**alwaysLoad**：(a) server 配置 `alwaysLoad: true`（`.mcp.json`／`--mcp-config`／plugin 提供）→ 該 server 工具啟動即載入且啟動等待其就緒（上限 5s 連線逾時；有快取則不等）；(b) server 配置 `alwaysLoad: false`（v2.1.287+ 語意）→ 全部 deferred，含標記 upfront 的工具；(c) 工具 `_meta["anthropic/alwaysLoad"]=true` → 該工具啟動即載入；`false` 僅在 (a) 配置下生效。
- FR-183-07：**連線中／失敗行為**：tool search 啟用時，server 未連線完成即允許模型呼叫 ToolSearch，等待在 ToolSearch 內完成（上限 5s，同 alwaysLoad 語意）；server 連線失敗 → 下一次請求告知模型該 server 失敗及原因；ToolSearch 無匹配結果中附帶失敗原因；本會話內 server 中途連線成功 → 同一 turn 的下一請求列出其工具名。
- FR-183-08：**Gateway／回退**：請求預設帶 `defer_loading`／`tool_reference` 與 `anthropic-beta` header（經 `ANTHROPIC_BASE_URL` 時亦然）。收到 `400`／`422` 且錯誤含 `defer_loading`／`tool_reference` 字樣（或等價可辨識的欄位拒絕）→ 自動重送一份不含 tool search 的請求（工具全數 upfront），本會話後續請求維持 upfront；每次 fallback 於 stderr／debug log 記錄一次（不含請求內容）。
- FR-183-09：**Wire 格式**（與 REQ-029／moda 轉接層協調）：tools 陣列中 deferred 工具以 `defer_loading: true` 標記；模型以 `tool_reference` 區塊引用；beta header 依 moda 平台支援度送出（見 OQ-2）。若 moda 不轉發上述欄位，FR-183-02(d) 的探測機制觸發，永久 fallback 至 upfront。
- FR-183-10：**Context 計量**：`/context`（REQ-080）輸出中，deferred 工具標示 `(deferred)`／`(loaded on-demand)`；`ommd --debug` 記錄啟用決策（enabled／disabled＋原因：model/env/gateway-fallback/HIPAA）。
- FR-183-11：**權限**：`ToolSearch` 出現在工具名單與 permission 規則中（`permission_rules.rs` 已含 token）；`deny: ["ToolSearch"]` 生效時工具不註冊，MCP 工具 upfront 載入（見 FR-183-04）。

# 非功能需求

- NFR-183-01：tool search 啟用時，會話啟動注入的 tool 定義 token 數應 ≤ 未啟用時的 20%（以 10 個以上 MCP server、200+ 工具的 fixture 量測）。
- NFR-183-02：ToolSearch 呼叫 P95 < 200ms（本地搜尋，不含網路）。
- NFR-183-03：fallback（FR-183-08）不得造成重複執行副作用：fallback 重送僅在「原請求於任何工具執行前被拒」時成立；若原請求已開始串流則不重送（回報錯誤）。
- NFR-183-04：搜尋索引不得洩漏 tool 描述到 log；debug 僅記錄查詢字串與命中數。

# 驗收條件（可測試）

- AC-183-01：fixture MCP server（stdio，10 工具）＋ moda 測試端點支援 `defer_loading`：啟動 `ommd -p` → 首請求 tools 陣列中 10 個 MCP 工具帶 `defer_loading: true`；system／tools 中無完整 MCP 工具 schema。
- AC-183-02：模型要求使用某 MCP 工具 → 模型先呼叫 `ToolSearch`；`ToolSearch` 回傳該工具完整 schema 後，模型的下一請求可直接呼叫該工具（工具名在 tools 陣列中以完整形式出現）。
- AC-183-03：`ENABLE_TOOL_SEARCH=false` → 啟動即載入：tools 陣列含完整 MCP 工具定義、無 `defer_loading`；模型不呼叫 ToolSearch。
- AC-183-04：`ENABLE_TOOL_SEARCH=auto` 且 deferred 定義 < 10% context → 啟動即載入；≥ 10% → deferred；`auto:5` 以 5% 為門檻；同會話門檻觸發後再降回門檻以下仍維持 deferred。
- AC-183-05：moda 端點對 `defer_loading` 回 400 → ommd 自動重送不含該欄位的請求成功、會話繼續；debug log 含 fallback 一行；後續請求不再帶 `defer_loading`。
- AC-183-06：server `alwaysLoad: true` → 啟動等待（≤5s）、工具 upfront、不進 deferred 集；server 配置 `alwaysLoad: false` → 全部 deferred（含 `_meta` 標 true 者）。
- AC-183-07：`deny: ["ToolSearch"]` → ToolSearch 不註冊、MCP 工具 upfront 載入。
- AC-183-08：ToolSearch 查詢無匹配 → 結果含「無匹配」；server 連線中 → 等待 ≤5s 後回傳或逾時附原因；server 連線失敗 → 結果含 server 名稱與錯誤。
- AC-183-09：`/context` 輸出含 `(deferred)` 標示；`--debug` 含啟用決策一行。
- AC-183-10：某 deferred 工具 description 超過 4,096（upfront）／16,384（deferred）字元 → 截斷至上限；設 `CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH=8192` → 兩上限皆為 8,192。

# 開放問題（待裁決）

- OQ-1【Lead/PM】：ToolSearch 的查詢語法與匹配演算法（關鍵字 vs 結構化 `select:`）ommd 無法從文件確認細節；建議：以「工具名＋description 前 16,384 字元的大小寫不敏感子字串／詞袋比對」實作，並以 CC 實測行為為金標準（若可取得）；或標為「盡力相容」並在文件聲明。需裁決相容深度。
- OQ-2【PM／Lead】：moda 平台是否支援 `defer_loading`／`tool_reference`／`anthropic-beta`？未確認前 FR-183-02(d) 探測機制是唯一保證不壞的路徑；若 moda 明確不支援，本 REQ 只能落在「gateway fallback 永遠生效」＝實質無效，應否延後？
- OQ-3【PM】：`anthropic/alwaysLoad` `_meta` 與 `alwaysLoad` server 配置是否為 moda 生態必須？還是 v1 僅做 `ENABLE_TOOL_SEARCH` 三態＋預設 defer？
- OQ-4【PM】：`WaitForMcpServers`（tool search 關閉時的等待工具）是否一併實作，或明確宣告不實作（ommd 現無 MCP 連線等待機制）？
- OQ-5【Lead】：fallback 請求重送的副作用風險（NFR-183-03）在串流模式如何判定「已開始執行副作用」？建議：僅非串流首包前可重送；串流中收到 4xx → 直接報錯不重送。

# 相依

- REQ-005-mcp.md（MCP 傳輸與 tools/list；本 REQ 的硬前置）
- REQ-052-strict-mcp-config.md（allow-list 閘門，已實作）
- REQ-169-deferred-tool-resume.md（`tool_deferred` 語意相近但不同；命名需在實作時避免混淆）
- REQ-029-model.md／REQ-013-model-selection.md（wire 層 `defer_loading` 欄位、beta header 出口）
- REQ-080-context-command.md（`/context` 的 deferred 標示）
- REQ-116-permissions-rule-validation.md（`ToolSearch` 權限 token 已存在）
- REQ-130-mcp-task-background.md（MCP 背景化，同屬 MCP 擴充）

# 建議里程碑

待 PM 裁決；建議 M4 且**排在 REQ-005 實作之後**（M2）。未經 Lead 排程不得派工；本 REQ 僅為規格，不構成實作授權。

# 變更紀錄

- 2026-12-05：初版（SA 巡檢新增；來源：https://code.claude.com/docs/en/mcp.md `Scale with MCP tool search` 節與 https://code.claude.com/docs/en/tools-reference.md（皆 2026-12-05 讀取）；ommd 現況：無 MCP 傳輸、無 ToolSearch、無 defer_loading 支援；`permission_rules.rs` 已含 `toolsearch` token；與 REQ-169 分工見本文「功能說明」）。
