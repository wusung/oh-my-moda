# 功能說明

Claude Code 提供兩個 web 工具（本 REQ 一併規格化，實作可分批）：

**WebFetch** — 抓取網頁並針對頁面回答問題。模型不直接看整頁：它傳入 `url`＋`prompt`（問題），由（a）內建 `web-fetch` subagent（CC v2.1.287+，預設以 `haiku` alias 對應的模型執行；被 `availableModels` 排除時改與對話同模型；由 `deny: ["Agent(web-fetch)"]` 關閉；LLM gateway（CC v2.1.330+）與 Bedrock／telemetry 停用環境下退回主模型直接 fetch），或（b）主模型自己讀頁（subagent 關閉時），回傳**答案**（非整頁）。

**WebSearch** — 伺服器端搜尋工具：對 Anthropic web search 後端發查詢，回傳標題＋URL（**不抓取內容**）；每次呼叫最多 8 次後端搜尋；可 `allowed_domains` 或 `blocked_domains` 過濾（兩者不可並用）；API 過載時退避重試、持續失敗回錯誤。搜尋後要讀頁面須再呼叫 WebFetch。

【來源: https://code.claude.com/docs/en/tools-reference（2026-12-05 讀取，WebFetch tool behavior／web-fetch subagent／WebSearch tool behavior 諸節）】

CC 行為要點（WebFetch）：

- **權限**：`WebFetch(domain:example.com)` allow/ask/deny；`WebFetch` 或 `WebFetch(domain:*)` 全開；`domain:*.example.com` 含子網域。auto mode 下由 classifier 審查（except ask-rule 命中者仍提示）；Manual／acceptEdits 模式提示。`/permissions` 可檢視。`CLAUDE_CODE_DISABLE_WEB_FETCH=1` 或 deny `WebFetch` 即停用。allow 的 domain 規則同時放行 sandbox 內 Bash 對該網域的連線（sandbox 無 lock 時）。
- **請求標頭**：`User-Agent` 以 `Claude-User` 開頭；`Accept` 偏好 Markdown（支援內容協商的伺服器可直接回傳 Markdown）。
- **hooks**：`PreToolUse`/`PostToolUse` 匹配 `WebFetch`；經 subagent 時 `SubagentStart`/`SubagentStop` 僅 managed settings 的 hooks 會跑；`PostToolUse` 收到的結果——主模型直接 fetch 時為頁面文字，經 subagent 時為答案。
- **可觀測性**：`-p`／Agent SDK 的 `system/init` 事件：`agents` 列出 `web-fetch`、`tools` 不含 `WebFetch`。

CC 行為要點（WebSearch）：

- 每 session 上限 **200 次**（互動、主對話＋subagent 共用）；超限後呼叫為無作用 + 提示模型蒐集現有資訊作答；`CLAUDE_CODE_MAX_WEB_SEARCHES_PER_SESSION` 可調高（不可關閉）；v2.1.290+ 每小時補充約 100 次，`CLAUDE_CODE_WEB_SEARCH_REFILLS_PER_HOUR` 可調；`/clear` 重置（存活中的 workflow 例外）。`-p`／SDK 為**每回合**上限（每則訊息重置）。
- 權限規則：僅裸 `WebSearch`（allow/deny），不接受 specifier。
- 後端不可設定；換供應商需自建 MCP search server。可用性：Claude API、AWS、Microsoft Foundry、GCP（Anthropic 託管）；**Bedrock 不提供**；GCP Agent Platform 限 Opus 4／Sonnet 4／Haiku 4.5 起。

omd 現況：`crates/oh-my-moda-agent/src/tool/webfetch.rs` 為**陽春版**——僅 `url` 參數、直接 reqwest GET、回傳**原始 body**（非問答式、無 domain 權限、無 DISABLE 開關、無 User-Agent/Accept 協商、無權限閘門、無 30 秒以外的錯誤處理）。`permission_rules.rs` 保留 `websearch` token 與 `WebSearch(rust)` 測試樣本，**無 WebSearch 工具實作**、無搜尋後端（moda 是否代理 Anthropic server-side web search 未知，見 OQ-1）。`reqwest` 已是工作區依賴。

# 使用者故事

作為 ommd 使用者，我希望 ommd 讀網頁時能帶著問題去讀（而不是把整頁倒進 context）、搜尋網路取得最新資訊，並且我能以 domain 規則控制它能碰哪些網站；在 moda 不支援搜尋後端時明確知道不支援，而不是靜默失敗。

# 功能需求 (FR)

WebFetch：

- FR-193-01（問答式讀頁）：`WebFetch` 輸入改為 `{url, prompt}`；實作（a）預設：以內建 `web-fetch` subagent（或等效背景模型呼叫）讀頁並回答 prompt；結果僅回傳答案；（b）subagent 不可用時（旗標關閉、模型不可用、gateway 限制）退回主模型直接讀頁。
- FR-193-02（輸入驗證）：僅 `http`/`https`；URL 合法；拒絕 `file://`、`data:`、`gopher:` 等；redirect 上限 5 次；body 上限（預設 10 MB）截斷並標註。
- FR-193-03（內容協商）：送出 `User-Agent: Claude-User/<ommd-version>`、`Accept: text/markdown, html...`；若 `Content-Type: text/markdown` 直接採用，否則 HTML→文字（沿用現有依賴，如 `html2text` 或以 readability 簡化）；二進位內容回錯誤而非亂碼。
- FR-193-04（domain 權限）：`WebFetch(domain:<d>)` 規則（allow/ask/deny；`*.` 子網域語法；裸 `WebFetch` 與 `domain:*` 全域）；deny 優先；auto mode 下無 ask 規則命中時由 classifier 審查；`CLAUDE_CODE_DISABLE_WEB_FETCH=1` 完全停用；規則檢查在發出請求**之前**。
- FR-193-05（逾時與錯誤）：預設 30 秒逾時（保留現行）；非 2xx → 結構化錯誤（status、final URL）；逾時／DNS／TLS 錯誤 → 可重試標記。
- FR-193-06（subagent 語義）：`web-fetch` subagent 以 `haiku` alias 對應模型執行（ommd 對應：moda 供應的同族快速模型，見 OQ-2）；`availableModels` allowlist 排除時退回對話模型；`deny: ["Agent(web-fetch)"]` 關閉；hooks：`PostToolUse` 收到答案（subagent 路徑）vs 頁面文字（直接路徑）——文件化差異。
- FR-193-07（可觀測）：結果附 `{url, final_url, status, bytes, via: "subagent"|"direct", content_type}`；debug log 記錄實際請求標頭（不含敏感 query）。

WebSearch：

- FR-193-08（工具定義）：新增 `WebSearch` 工具；輸入 `{query, allowed_domains?, blocked_domains?}`（兩者互斥）；回傳 `{results: [{title, url}], query, via}`；不抓取內容。
- FR-193-09（後端）：預設經 moda 代理的 Anthropic server-side web search（`web_search` server tool 語意）；不可用時（moda 未開放）→ 工具回明確錯誤（非靜默空結果），並在啟動時 capability 檢查可標記不可用。後端不可換（對齊 CC）；自訂搜尋走 MCP（不在本 REQ）。
- FR-193-10（上限）：互動 session 每 session 200 次（主對話＋subagent 共用）；`CLAUDE_CODE_MAX_WEB_SEARCHES_PER_SESSION` 調高（僅正整數、僅能調高）；v2.1.290 起每小時補充 100 次（`CLAUDE_CODE_WEB_SEARCH_REFILLS_PER_HOUR` 可調）；`/clear` 重置（running workflow 除外）；`-p`／SDK 為每回合上限。超限 → 回「無作用」結果＋提示訊息，模型可續作。
- FR-193-11（權限）：僅裸 `WebSearch` allow/deny（無 specifier）；deny → 工具不註冊；`auto` mode 依 classifier。
- FR-193-12（重試）：搜尋請求過載（429/529/overloaded）→ 指數退避重試（上限 3 次）；持續失敗 → 錯誤結果（非 panic）。
- FR-193-13（可用性閘門）：依 provider 能力旗標註冊此工具（moda 支援與否待 OQ-1；Bedrock 類環境不提供）；不支援時不註冊且文件註明。

# 非功能需求

- NFR-193-01：WebFetch 總延遲（含 subagent 一跳）P95 < 15 秒（一般頁面 < 2 MB）；直接模式 < 5 秒。
- NFR-193-02：WebSearch 單次呼叫（含退避重試）P95 < 10 秒。
- NFR-193-03：不新增重依賴——HTML→文字沿用既有或輕量 crate（如 `html2text`），需 Lead 核准新依賴。
- NFR-193-04：所有出站請求走既有 proxy 環境變數（`HTTP(S)_PROXY`），不繞過企業 proxy。

# 非目標（本 REQ 不做）

- 瀏覽器自動化／JS 渲染（屬 REQ-024 Chrome 範疇）、登入態頁面、cookie 管理。
- 自建搜尋索引或爬蟲；MCP 搜尋 server。
- WebFetch 快取層；WebSearch 結果自動去重跨 session。
- PushNotification／桌面通知。

# 驗收條件（可測試）

- AC-193-01：`WebFetch(url="https://example.com/", prompt="此頁標題?")` → 回傳含標題的答案字串（非整頁 HTML）；`via=subagent`（或旗標關閉時 `direct`）。
- AC-193-02：`deny: ["WebFetch(domain:example.com)"]` → 呼叫被拒且**未發出請求**（以 mock 伺服器斷言零連線）。
- AC-193-03：`CLAUDE_CODE_DISABLE_WEB_FETCH=1` → 工具不註冊／呼叫即拒。
- AC-193-04：`file:///etc/passwd` → 拒絕；`https://user:pass@host/` → 拒絕或剝離 userinfo（擇一並文件化）。
- AC-193-05：回應 `Content-Type: text/markdown` 的伺服器 → 工具直接使用 Markdown（不跑 HTML 轉換）。
- AC-193-06：WebSearch（mock backend）回傳 5 筆 → 模型收到含 `title`/`url` 的清單；`allowed_domains` 過濾生效；`allowed_domains`＋`blocked_domains` 同時給 → 參數錯誤。
- AC-193-07：連續 201 次 WebSearch → 第 201 次回無作用結果且不發出請求；`/clear` 後計數歸零。
- AC-193-08：mock 後端連續回 429 → 退避重試後仍失敗 → 錯誤結果（非 panic），exit 不影響。
- AC-193-09：deny `WebSearch` → 工具不註冊；auto mode 下 classifier 拒絕 → 提示而非執行。
- AC-193-10：moda 無 search 能力（mock 旗標）→ 啟動時 WebSearch 不出現於工具清單。

# 開放問題

- OQ-1【PM】：moda 是否開放 Anthropic server-side web search（及內建 web-fetch subagent 的模型）？未開放時：WebFetch 退回直接模式、WebSearch 整體不出貨——請 PM 確認 moda 能力清單或詢問 moda 窗口。
- OQ-2【Lead】：`web-fetch` 預設模型——ommd 無 `haiku` alias 概念時，對應 moda 的哪個模型（建議最便宜的可用檔）？
- OQ-3【Lead】：HTML→Markdown 轉換依賴選擇（`html2text` vs 自寫可讀性格式化）；是否引入新依賴。
- OQ-4【PM】：WebFetch 的 auto mode classifier 規則（哪些 domain 預設放行）是否需要 org 層 managed 清單？
- OQ-5【Lead】：`-p` 每回合 vs 每 session 的搜尋上限語義——ommd 的回合定義是否與 CC 一致（REQ-012/021）？

# 相依

- REQ-001（工具框架）、REQ-116（permission 規則）、REQ-153（auto mode classifier）、REQ-153 系、REQ-005（MCP；搜尋後端替代路徑）、REQ-012／REQ-021（-p 語義）、REQ-006（subagent，web-fetch 依附）、REQ-173（auto mode）。
- 程式碼：`crates/oh-my-moda-agent/src/tool/webfetch.rs`（重寫）、`websearch.rs`（新）、`crates/oh-my-moda-model`（server-side tool 支援）、`crates/oh-my-moda-config`（domain 規則沿用既有 permission_rules）。

# 建議里程碑

待 PM 裁決（建議 M3；WebFetch 強化可獨立先行，WebSearch 待 OQ-1）。本 REQ 為規格，不構成實作授權；派工由 Lead 決定。

# 變更紀錄

- 2026-12-05：初版。來源：使用者指示巡檢並挑選未有 REQ 的功能區。CC 行為依 code.claude.com/docs/en/tools-reference（WebFetch tool behavior 全節：domain 規則、disable 旗標、User-Agent/Accept 協商、web-fetch subagent（v2.1.287+、haiku alias、deny Agent(web-fetch) 關閉、gateway/Bedrock/telemetry 例外、hooks 行為）；WebSearch tool behavior 節：server-side 後端、8 次 backend 上限、domain 過濾二擇一、200/session 上限＋每小時約 100 次補充機制（v2.1.290+、可調）、CLAUDE_CODE_MAX_WEB_SEARCHES_PER_SESSION／CLAUDE_CODE_WEB_SEARCH_REFILLS_PER_HOUR、裸 WebSearch 權限規則、-p 每回合上限、可用性清單（無 Bedrock），2026-12-05 讀取）。ommd 現況：陽春 WebFetchTool（raw GET、無權限／無問答語義）；`websearch` 僅留 token、無實作。
