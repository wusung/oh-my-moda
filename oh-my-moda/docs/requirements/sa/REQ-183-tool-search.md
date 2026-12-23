# 功能說明

Claude Code 的 **tool search（工具搜尋）**：MCP 工具預設不全部放進 context，只載入 tool 名稱與 server instructions；模型需要時以 `ToolSearch` 工具搜尋並動態載入完整定義，降低 context 占用。本 REQ 規格化 ommd 對齊此機制。

現況：ommd **完全沒有**此機制，且缺少其前提——MCP 傳輸層（`crates/oh-my-moda-agent/src/tool/mcp.rs` 僅為 allow-list 閘門，`--mcp-config` 驗證後在 transport 步驟即失敗；無 stdio／HTTP JSON-RPC、無 tools/list、無動態註冊）。因此本 REQ 的相依鏈是 REQ-005（MCP 本體）→ 本 REQ。相關既有項：`permission_rules.rs` 已將 `toolsearch` 列為合法工具名 token；REQ-169（PreToolUse `defer`／`tool_deferred`）處理的是「單次工具呼叫的延遲恢復」，與 MCP 工具的「發現式載入」不同機制，本 REQ 不涵蓋 `defer` 語意。

# Claude Code 行為（來源）

來源：https://code.claude.com/docs/en/mcp.md（2026-12-05 讀取，`Scale with MCP tool search` 各節）；工具總表 https://code.claude.com/docs/en/tools-reference.md（`ToolSearch`：搜尋並載入 deferred tools，需 tool search 啟用）。要點（逐字語意）：

**預設行為與降級**
- tool search **預設啟用**：MCP 工具延遲載入，僅 tool 名稱與 server instructions 啟動時進 context。
- 模型要求：Claude Opus 4／Sonnet 4／Haiku 4.5 及之後（含 Google Cloud Agent Platform 上同代模型）。更早模型：全部 MCP 工具啟動即載入，`ENABLE_TOOL_SEARCH=true` 也無法覆寫。
- Microsoft Foundry（Azure 託管部署）：server 端拒絕所需 beta（GA 前歷史行為），Claude Code 偵測到拒絕後改為啟動即載入；`ENABLE_TOOL_SEARCH` 無法覆寫。現行為 GA，無 beta 字串（見 FR-183-09）。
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
- Gateway 必須轉發 `defer_loading` tool 欄位與 `tool_reference` 區塊（tool search 為 GA，無 beta header 可轉發）。tool search 在 gateway 後預設啟用（v2.1.304 前：僅 `ENABLE_TOOL_SEARCH=true|auto|auto:N` 才啟用）。
- v2.1.305+：`400`／`422` 時可自動重試一次「無 tool search」請求；重試成功無提示，MCP 工具改為啟動即載入；稍後會再試 tool search（代價是再收到一次拒絕）。

**請求格式（wire）**
- deferred 工具以 `defer_loading` 標記出現在 tools 陣列；模型回應以 `tool_reference` 區塊引用；tool search 為 GA，請求不帶 `anthropic-beta` header。

# 使用者故事

作為接入大量 MCP server 的開發者，我希望會話啟動時不必把數十上百個 MCP 工具定義全部塞進 context，而是由模型按需 `ToolSearch` 搜尋並載入需要的工具——否則 context 被工具定義吃掉、成本上升、模型注意力分散。

# 功能需求 (FR)

- FR-183-01：**前置條件**：本 REQ 僅在 REQ-005（MCP 傳輸：stdio＋HTTP JSON-RPC）、D-036（stdio transport）與 REQ-287（tools/list 接線與 `mcp__<server>__<tool>` 個別工具註冊，SA-305）落地後可實作；本 REQ 不含 MCP 傳輸本體，也不含 tools/list 接線（2026-12-20 起改由 SA-305／REQ-287 負責），只負責 deferred 載入與 `ToolSearch`。
- FR-183-02：**啟用條件**：tool search 僅在下列條件全部成立時啟用：(a) 會話模型支援（Opus 4／Sonnet 4／Haiku 4.5 或更新；moda 端點上無法判別世代時，以 moda 平台書面確認為準，未確認前不啟用）；(b) `ENABLE_TOOL_SEARCH` ≠ `false` 且 `CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS` 未設；(c) 非 HIPAA-config session（若 ommd 未來支援）；(d) 目標端點（直連 moda 或 gateway）接受 `defer_loading`／`tool_reference`（以首次請求的 4xx/422 為探測訊號，見 FR-183-08）。不滿足 → 全部 MCP 工具啟動即載入（現行行為）。
- FR-183-03：**環境變數語意**：`ENABLE_TOOL_SEARCH` ∈ {（未設）, `true`, `auto`, `auto:N`, `false`}。`auto`／`auto:N`（N∈[0,100] 整數，非法則 fallback 為 `auto`）＝門檻模式：session 啟動時計算 deferred 工具定義總 token 數占 model context window 的比例，< 門檻（預設 10%）→ 啟動即載入；≥ 門檻 → tool search 啟用；一旦於該會話啟用，後續即使降回門檻下仍維持 deferred（sticky）。`false` → 全部 upfront，不可被 `--tools` 或其他設定重新開啟。
- FR-183-04：**ToolSearch 工具**：註冊內建工具 `ToolSearch`（權限預設允許、不提示；可被 `permissions.deny`／`--disallowedTools` 以 `ToolSearch` 名拒絕，拒絕後 MCP 工具改為啟動即載入但請求仍可能帶 `defer_loading` placeholder）。查詢分雙模式（OQ-1 Lead 裁決 2026-12-05；CC 為金標準、best-effort 相容，見「相容性聲明」）：
  - `select:<name>[,<name>...]`：精確選擇。大小寫不敏感比對工具名；命中者原樣回傳完整定義；未命中之名稱於結果中逐一標示 `not found`（不視為錯誤、不中斷其他名稱）。不做模糊／前綴匹配。
  - 其餘查詢字串＝關鍵字模式：對「工具名＋description 前 16,384 字元」比對；查詢以空白切 token，**AND 語意**（全部 token 須同時出現）；token 以子字串比對（非詞幹、非 regex）；排序＝命中 token 數多者優先、其次工具名字典序（決定性、可測試）；結果上限 10 筆（餘者截斷並註記）。
  - 計分截斷：description 僅前 16,384 字元參與比對（與 FR-183-05 一致）；`select:` 模式不受此限於查詢階段，但回傳定義仍受 16,384 字元總量截斷（FR-183-05）。
  - 無匹配時回傳「無匹配」結果（含相關 server 連線失敗原因，若有），不噴錯。
  - 空查詢（或純空白）→ 回無匹配結果，不噴錯。
- FR-183-05：**Deferred 描述上限**：upfront 工具與 server instructions 上限 4,096 字元；經 ToolSearch 載入的工具描述上限 16,384 字元；`CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH=<n>`（正整數字元數）同時覆寫兩上限。截斷在上限處硬切，不加省略號註記（對齊 CC）。**server instructions 除外：** 截斷時加上 `… [truncated]`，由 REQ-314 FR-314-02 取代（CC 2.1.357 實測；PM 2026-12-23 同意）。
- FR-183-06：**alwaysLoad（v1 不實作，PM 裁決 2026-12-05）**：server 配置 `alwaysLoad` 與工具 `_meta["anthropic/alwaysLoad"]` 於 v1 一律忽略，不影響 defer／upfront 判定；debug 記錄一行 `alwaysload-ignored (v1)`。以下為後續版本規格：(a) server 配置 `alwaysLoad: true`（`.mcp.json`／`--mcp-config`／plugin 提供）→ 該 server 工具啟動即載入且啟動等待其就緒（上限 5s 連線逾時；有快取則不等）；(b) server 配置 `alwaysLoad: false`（v2.1.287+ 語意）→ 全部 deferred，含標記 upfront 的工具；(c) 工具 `_meta["anthropic/alwaysLoad"]=true` → 該工具啟動即載入；`false` 僅在 (a) 配置下生效。
- FR-183-07：**連線中／失敗行為**：tool search 啟用時，server 未連線完成即允許模型呼叫 ToolSearch，等待在 ToolSearch 內完成（上限 5s，同 alwaysLoad 語意）；server 連線失敗 → 下一次請求告知模型該 server 失敗及原因；ToolSearch 無匹配結果中附帶失敗原因；本會話內 server 中途連線成功 → 同一 turn 的下一請求列出其工具名。
- FR-183-08：**Gateway／回退**：請求預設帶 `defer_loading`／`tool_reference`（GA，無 `anthropic-beta` header；經 `ANTHROPIC_BASE_URL` 時亦然）。收到 `400`／`422` 且錯誤含 `defer_loading`／`tool_reference` 字樣（或等價可辨識的欄位拒絕）→ 進入 fallback 判定。**重送前置（OQ-5 Lead 裁決 2026-12-05）——全部成立才可重送一次**：(a) 觸發點為 FR-183-08 fallback（400/422 且錯誤含欄位指紋）或連線層失敗；(b) **尚未收到回應的任何 byte**（串流＝首個 SSE event 之前；非串流＝body 任何 byte 之前；連線層於首 byte 前 reset／timeout 視同未收到任何 byte）；(c) 無任何 tool 開始執行；(d) 非主動取消中。四者全部成立 → 重送一份不含 tool search 的請求（工具全數 upfront），捨棄原請求，本會話後續請求維持 upfront。任一不成立（已收到任一 SSE event／非串流已收到狀態碼後 body／任一工具已開始執行／主動取消中）→ 絕不重送，直接報錯（錯誤內容不含請求 body）。連線層首 byte 前失敗可重送一次（同一次 FR-183-08 fallback 鏈），第 2 次失敗即放棄並報錯。實作以「response bytes received」布林旗標判定，不解析 body。每次 fallback 於 stderr／debug log 記錄一次（不含請求內容）。
- FR-183-09：**Wire 格式**（與 REQ-029／moda 轉接層協調）：tool search 為 **GA 功能**（Anthropic 官方確認），**無 beta 字串、請求不得帶 `anthropic-beta` header**；tools 陣列中 deferred 工具以 `defer_loading: true` 標記；模型以 `tool_reference` 區塊引用。若 moda 不轉發上述欄位，FR-183-02(d) 的探測機制觸發，永久 fallback 至 upfront。
- FR-183-10：**Context 計量**：`/context`（REQ-080）輸出中，deferred 工具標示 `(deferred)`／`(loaded on-demand)`；`ommd --debug` 記錄啟用決策（enabled／disabled＋原因：model/env/gateway-fallback/HIPAA）。
- FR-183-11：**權限**：`ToolSearch` 出現在工具名單與 permission 規則中（`permission_rules.rs` 已含 token）；`deny: ["ToolSearch"]` 生效時工具不註冊，MCP 工具 upfront 載入（見 FR-183-04）。

# 非功能需求

- NFR-183-01：tool search 啟用時，會話啟動注入的 tool 定義 token 數應 ≤ 未啟用時的 20%（以 10 個以上 MCP server、200+ 工具的 fixture 量測）。
- NFR-183-02：ToolSearch 呼叫 P95 < 200ms（本地搜尋，不含網路）。
- NFR-183-03：fallback（FR-183-08）不得造成重複執行副作用：重送僅在「尚未收到回應任何 byte（串流首個 SSE event 前／非串流 body 首 byte 前／連線層首 byte 前失敗）且無任何 tool 開始執行且非主動取消」時成立，且至多重送一次；第 2 次失敗即報錯。實作以 response-bytes-received 布林旗標判定，不解析 body。已收到任一 byte 或任一工具已開始執行 → 絕不重送（回報錯誤）。
- NFR-183-04：搜尋索引不得洩漏 tool 描述到 log；debug 僅記錄查詢字串與命中數。

# 驗收條件（可測試）

- AC-183-01：fixture MCP server（stdio，10 工具）＋ moda 測試端點支援 `defer_loading`：啟動 `ommd -p` → 首請求 tools 陣列中 10 個 MCP 工具帶 `defer_loading: true`；system／tools 中無完整 MCP 工具 schema。
- AC-183-02：模型要求使用某 MCP 工具 → 模型先呼叫 `ToolSearch`；`ToolSearch` 回傳該工具完整 schema 後，模型的下一請求可直接呼叫該工具（工具名在 tools 陣列中以完整形式出現）。
- AC-183-03：`ENABLE_TOOL_SEARCH=false` → 啟動即載入：tools 陣列含完整 MCP 工具定義、無 `defer_loading`；模型不呼叫 ToolSearch。
- AC-183-04：`ENABLE_TOOL_SEARCH=auto` 且 deferred 定義 < 10% context → 啟動即載入；≥ 10% → deferred；`auto:5` 以 5% 為門檻；同會話門檻觸發後再降回門檻以下仍維持 deferred。
- AC-183-05：moda 端點對 `defer_loading` 回 400 → ommd 自動重送不含該欄位的請求成功、會話繼續；debug log 含 fallback 一行；後續請求不再帶 `defer_loading`。
- AC-183-06：v1（PM 裁決 2026-12-05）：server 配置 `alwaysLoad: true` 或 `false`、工具 `_meta["anthropic/alwaysLoad"]` → 皆不影響 defer／upfront 判定（行為同未設）；debug 記錄一行 `alwaysload-ignored (v1)`。alwaysLoad 之完整行為驗收（啟動等待 ≤5s、upfront 載入、`false` 全 deferred）延至後續版本實作時。
- AC-183-07：`deny: ["ToolSearch"]` → ToolSearch 不註冊、MCP 工具 upfront 載入。
- AC-183-08：ToolSearch 查詢無匹配 → 結果含「無匹配」；server 連線中 → 等待 ≤5s 後回傳或逾時附原因；server 連線失敗 → 結果含 server 名稱與錯誤。
- AC-183-09：`/context` 輸出含 `(deferred)` 標示；`--debug` 含啟用決策一行。
- AC-183-10：某 deferred 工具 description 超過 4,096（upfront）／16,384（deferred）字元 → 截斷至上限；設 `CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH=8192` → 兩上限皆為 8,192。
- AC-183-11：`ToolSearch` 查詢 `select:foo,missing`（`foo` 存在）→ 回 `foo` 完整定義＋`missing` 標示 `not found`；不中斷、不噴錯。
- AC-183-12：`select:` 名稱大小寫變體（如 `select:FOO`／`select:Foo`）→ 命中同一工具（大小寫不敏感）；`select:` 不做前綴／模糊匹配（`select:fo` 不命中 `foo`）。
- AC-183-13：關鍵字模式 AND 語意：fixture 工具 A 的「名稱＋description 前 16,384 字元」含 token X 與 Y、工具 B 僅含 X → 查詢 `X Y` 只回 A；查詢 `X` 同時回 A、B。
- AC-183-14：排序決定性：命中 token 數多者優先；同數時工具名字典序（決定性、可重複）；結果上限 10 筆，其餘截斷並註記。
- AC-183-15：16,384 計分截斷邊界：description 第 16,384 字元之後出現的 token 不參與計分（不命中）；第 16,384 字元以內的 token 正常命中。
- AC-183-16：空查詢／純空白查詢 → 回「無匹配」結果，不噴錯。

# 相容性聲明

ommd 實作為 **Claude Code 相容子集（best-effort compatibility）**，不承諾與 Claude Code 位元級一致（CC 內部排名未公開）。任何 CC 行為差異一律以本 REQ 明文為準，不得以「與 CC 不一致」為由反向修改已驗收的 REQ-183。v1 明確不實作：`WaitForMcpServers`（tool search 啟用時等待發生於 `ToolSearch` 呼叫內，見 FR-183-07）；`alwaysLoad`（FR-183-06）。

# 開放問題（2026-12-05 全數裁決）

- OQ-1【Lead／PM，已裁決 2026-12-05】：查詢語法與匹配 → 雙模式（`select:` 精確選擇／關鍵字 AND 子字串比對），見 FR-183-04 與「相容性聲明」。
- OQ-2【PM／Lead，已裁決（PM 2026-12-05）：Deferred，待 moda 上游恢復＋probe 200 或 moda/litellm 書面確認】：probe 已於 BATCH-20261205-2123 後執行完畢（3 請求額度已用盡，結果見 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-183-oq2-probe-result.md`）：主上游 503（hosted vLLM 連線失敗）、fallback（Inkling-2-Small，OpenAI 相容 sglang）對 tool_search server tool 回 400（`tools[0]` 缺 `function` 欄位，litellm 未轉譯）、`tool_reference`／`defer_loading` 是否被轉發無法確認（分類 (iv)）。PM 裁決：REQ-183 改列 Deferred，不實作降級版（FR-183-02(d) 探測設計保留，待前置解除後再評估）；解除封鎖條件（任一）：(a) moda 上游恢復後重跑同一 probe（3 請求上限）取得 200 且回應含預期結構；(b) moda／litellm 官方書面確認 server tool 轉發行為（或原生 `/v1/messages` 轉發）。不重跑 probe；REQ-005 前置關係不變（即使解除，仍排 REQ-005 之後）。本 REQ 維持封鎖、不得派工，直至上述條件其一成立且 PM 重新排程。
- OQ-3【PM，已裁決 2026-12-05】：v1 不做 `alwaysLoad`／`_meta["anthropic/alwaysLoad"]`，一律忽略（見 FR-183-06）。
- OQ-4【PM，已裁決 2026-12-05】：v1 不實作 `WaitForMcpServers`；tool search 啟用時等待在 `ToolSearch` 呼叫內完成（FR-183-07），明確宣告不實作。
- OQ-5【Lead，已裁決 2026-12-05】：fallback 重送判定 → 見 FR-183-08／NFR-183-03（首 byte 前可重送一次；串流開始後絕不重送；response-bytes-received 布林旗標判定，不解析 body）。

# 相依

- REQ-005-mcp.md（MCP 傳輸；本 REQ 的硬前置）
- REQ-287-mcp-tools-list-wiring.md（tools/list 接線與個別工具註冊，SA-305；本 REQ 的硬前置，PM 2026-12-20）
- REQ-052-strict-mcp-config.md（allow-list 閘門，已實作）
- REQ-169-deferred-tool-resume.md（`tool_deferred` 語意相近但不同；命名需在實作時避免混淆）
- REQ-029-model.md／REQ-013-model-selection.md（wire 層 `defer_loading` 欄位出口；GA，無 beta header）
- REQ-080-context-command.md（`/context` 的 deferred 標示）
- REQ-116-permissions-rule-validation.md（`ToolSearch` 權限 token 已存在）
- REQ-130-mcp-task-background.md（MCP 背景化，同屬 MCP 擴充）

# 建議里程碑

PM 已裁決（2026-12-05）：**Deferred**（不排程、不實作降級版；原 M4 排程取消）。解除封鎖前（OQ-2：moda 上游恢復＋probe 200 或 moda/litellm 書面確認）不得派工；解除後仍排 REQ-005（M2）之後，由 PM 重新裁決佇列。本 REQ 僅為規格，不構成實作授權。

# 變更紀錄

- 2026-12-05：初版（SA 巡檢新增；來源：https://code.claude.com/docs/en/mcp.md `Scale with MCP tool search` 節與 https://code.claude.com/docs/en/tools-reference.md（皆 2026-12-05 讀取）；ommd 現況：無 MCP 傳輸、無 ToolSearch、無 defer_loading 支援；`permission_rules.rs` 已含 `toolsearch` token；與 REQ-169 分工見本文「功能說明」）。
- 2026-12-05（修訂，依 handoff/SA-183-ruling-lead.md＋PM 裁決）：OQ-1 定案 → FR-183-04 改寫為雙模式（select／關鍵字 AND 子字串）、新增 AC-183-11～16、新增「相容性聲明」節；OQ-5 定案 → FR-183-08／NFR-183-03 改寫（首 byte 前可重送一次；串流開始後絕不重送；response-bytes-received 布林判定，不解析 body）；OQ-3／OQ-4 定案 → v1 不做 alwaysLoad（FR-183-06 改標 v1 不實作、debug `alwaysload-ignored (v1)`）、v1 不實作 WaitForMcpServers（見 FR-183-07／相容性聲明）；OQ-2 維持封鎖，待 moda probe（platform 於 BATCH-20261205-2123 完成後執行）；開放問題全數標已裁決；里程碑依 PM 裁決定為 M4（排 REQ-005 之後）。
- 2026-12-05（再修訂，依 PM 2026-12-05 Deferred 裁決，probe 結果見 handoff/SA-183-oq2-probe-result.md）：OQ-2 改列「已裁決：Deferred」——probe 3/3 額度已用盡，主上游 503（hosted vLLM 連線失敗）、fallback（OpenAI 相容 sglang）對 tool_search server tool 回 400（`tools[0]` 缺 `function` 欄位）、`tool_reference`／`defer_loading` 是否被轉發無法確認（分類 (iv)）；解除封鎖條件：(a) moda 上游恢復後重跑同一 probe（3 請求上限）取得 200 且回應含預期結構，或 (b) moda／litellm 官方書面確認 server tool 轉發行為（或原生 `/v1/messages` 轉發）；不重跑 probe；不實作降級版（FR-183-02(d) 探測設計保留）；REQ-005 前置不變。FR-183-09 改 GA 語意：tool search 為 GA 功能，無 beta 字串、不帶 `anthropic-beta` header（FR-183-08／FR-183-02(d)／Gateway／Wire／相依同步移除 beta header 依賴；Foundry 相關敘述標明 GA 前歷史行為）。里程碑改為 Deferred（不排程、不得派工）。moda 上游故障屬外部平台事件，非 ommd 缺陷（Lead 記入 incidents，非本 REQ 範圍）。
- 2026-12-20：tools/list 接線改由 SA-305（REQ-287）負責（PM backlog 87e8638a5）；FR-183-01 與相依段同步。
- 2026-12-23：FR-183-05 加註，server instructions 的截斷規定由 REQ-314 FR-314-02 取代，並由 SA-351 先行實作。
