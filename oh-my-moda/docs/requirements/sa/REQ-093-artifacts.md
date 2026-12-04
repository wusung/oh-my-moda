# 功能說明
Artifacts 把 Claude Code 會話的產出發佈為 claude.ai 上的即時互動網頁（預設私有，可分享給組織成員或公開連結）。適用於終端機純文字不便呈現的成果：PR 導覽、儀表板、並排比較、隨任務進行持續更新的狀態頁。單頁、無後端；連線器資料可於每次開啟時即時拉取。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/artifacts（2026-12 擷取；Artifacts 在 Pro/Max/Ultra/Team/Enterprise 且 claude.ai 登入可用）：
- 建立：Claude 認為輸出適合網頁時可能自行發佈，或使用者以自然語言要求（如「Make an artifact that walks through this PR」）；首次發佈後印出 URL 並開瀏覽器；`Ctrl+]` 重開最近 artifact；`⧉` 狀態列膠囊顯示數量；`CLAUDE_CODE_ARTIFACT_AUTO_OPEN=0` 可關自動開瀏覽器。{: .doc}
- 更新：同 URL 重發佈；跨 session 更新需提供 URL 或以 `/artifacts` attach；`CLAUDE_CODE_ARTIFACT_PUBLISH_EDITS=0` 關閉 one-step update。{: .doc}
- 發佈權限：new artifact 在多數情況免逐次同意；**plan mode、宣告 runtime capability（連接器呼叫／檔案下載）、已公開分享的 artifact、session-scoped scheduled task 觸發的回合、讀取需核准的檔案、Manual/acceptEdits 下修改 artifact 檔案**時，發佈前須詢問（或 auto mode 交由 classifier）。`Artifact` tool 的 allow rule 不取代編輯該檔案的編輯核准。{: .doc}
- `/artifacts`：列出自己與被分享的 artifact；Enter 開啟/attach、`o` 開瀏覽器、`c` 複製連結、`d` 永久刪除（僅限本人擁有、需確認；雲端 session 不可用 `d`）。{: .doc}
- 分享：Owner 於 claude.ai 分享對話框控制；Team/Enterprise 可授權組織內特定人/全組織、或移入共享資料夾、或公開連結（Team/Enterprise 需 Owner 開 External sharing）；公開後作者名顯示於頁首，未登入/組織外訪客看到「Content is user-generated and unverified.」。{: .doc}
- 觀看者即取其帳號呼叫 connector（每位觀看者各自的帳號與權限）；觀看者需先同意；未連接者看到空區塊（應要求 Claude 在 live 區塊放 fallback 訊息指明所需 connector）；公開連結未登入訪客無 connector 呼叫。{: .doc}
- 檔案下載：page 不能自行觸發下載；需由 Claude 宣告 downloads capability；觀看者經頁面控制鈕存檔。頁面 CSP 封鎖一切外部請求（僅允許 Google Fonts 與五個 CDN：cdnjs、unpkg、Tailwind/jQuery CDN、jsDelivr 的 `/npm/` 路徑）；禁止其他外部 script/style/image；`fetch/XHR/WebSocket` 只連自己的 origin 與 Google Fonts host；連線器經 claude.ai 代理呼叫。{: .doc}
- 檔案限制：`.html`/`.htm`/`.md`；UTF-8 或 BOM 的 little-endian UTF-16；含 U+FFFD 或解碼失敗拒絕發佈；網路路徑檔案不讀取；渲染後 ≤16 MiB；Markdown 以文件頁渲染（含語法突顯碼）。{: .doc}
- 設計系統：Claude 優先採用專案既有 design tokens（CLAUDE.md 或主題檔），其次自選；Google Fonts 為唯一可外部載入字型來源；其他字體需內嵌 data URI + fallback。{: .doc}
- 模板：claude.ai 上的 artifact templates（如 Claude Design、Claude Docs）可於 CLI 使用（`/design`、`/design-sync`、Claude Docs 走 connector）；需對應版本（v2.1.265+/`/design-sync` 需 v2.1.334+ 或 v2.1.329+ 且開 feature-flag fetching）。{: .doc}
- 評論協作（v2.1.221+；讀寫評論需 v2.1.228+/v2.1.326+）：Comments 可由 session 讀取並回覆；`Send to Claude` 或 `@claude` 啟用 thread；只有 edit 權限者可讓 Claude 回覆；60 則/小時上限；`/tasks` 可見並可停止 artifact 的回覆監看；Ctrl+C（閒置空提示）暫停全部回覆；Ctrl+X Ctrl+K 兩次停止全部。{: .doc}
- 可用性需全部成立：Pro/Max/Ultra/Team/Enterprise 計畫；claude.ai 登入；模型供應商為 Anthropic API（Bedrock/Agent Platform/Foundry 不行）；組織未啟用 CMEK/HIPAA/ZDR；CLI 或桌面版 1.13576.0+；遠端控制 session 可發佈（需 v2.1.281+ 且由使用者本人啟動）；Agent SDK/GitHub Action/`-p` 預設關閉；`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` 關閉時不可用。{: .doc}
- 組織管理：Owner 於 admin settings 開關 Artifacts（Team/Enterprise 預設開啟）；RBAC 可細粒度授權（Enterprise）；Connector calls 有獨立開關；公開分享需 Owner 開 External sharing；Enterprise 可設保留期限（私有/已分享分開）；Compliance API 可列舉/取版/刪除；`*.claudeusercontent.com` 需加入出口允許清單。{: .doc}
- 關閉方式：`/config` Artifacts 列（寫 `"enableArtifact": false`）、settings 同鍵、`disableArtifact`（deprecated）、`CLAUDE_CODE_DISABLE_ARTIFACT=1`、`permissions.deny` 加 `Artifact`。{: .doc}

# 使用者故事
作為開發/PM，我想把終端機不適合呈現的成果（PR 導覽、儀表板、設計比較）產出成可分享的網頁連結，讓團隊直接看與互動，而不是貼一堆文字或截圖。

# 功能需求 (FR)
- FR-093-01：系統必須實作 `Artifact` 工具/發佈流程：Claude 可在回合中建立或更新 artifact（同 URL 重發佈），並支援使用者以自然語言要求建立。
- FR-093-02：發佈前權限矩陣（plan 模式／runtime capability 宣告／公開分享／scheduled task 回合／讀未授權檔案／Manual·acceptEdits 修改 artifact 檔）必須逐條實作核准流程；`Artifact` 工具 allow rule 不得繞過檔案編輯核准。
- FR-093-03：`/artifacts` 指令：列出自己與被分享的 artifacts（當前 session 優先）、Enter attach/開啟、`o` 開瀏覽器、`c` 複製連結、`d` 永久刪除（需確認、僅限自有、非雲端 session）。
- FR-093-04：頁面 CSP 與內容限制：僅允許 Google Fonts 與五個 CDN；禁止其他外部請求；`.html/.htm/.md` 來源；UTF-8/UTF-16LE 解碼；拒絕 U+FFFD；渲染 ≤16 MiB；網路路徑來源拒絕讀取。
- FR-093-05：分享模型：私有→組織內（特定人員/全組織/共享資料夾，Team/Enterprise）→公開連結（Team/Enterprise 需 Owner 開 External sharing）；公開頁對未登入者顯示 `Content is user-generated and unverified.`；編輯者角色可發佈新版本（合併衝突時拒絕以舊版為基底的發佈）。
- FR-093-06：connector-backed artifact：頁面載入時以**觀看者自己的** connector 帳號取數（未同意/未連接→該段落空白並提示）；離線資料快取於瀏覽器；Claude 發佈時應產生含 fallback 訊息的區塊；公開訪客無 connector 呼叫。
- FR-093-07：artifact 對話（評論）：發行者可讀取/回覆 artifact 評論（v2.1.221+ 讀、v2.1.228+ 自動回覆）；`Send to Claude`/`@claude` 啟用 thread；每 artifact 每小時 60 則上限；`/tasks` 顯示監看、可停止；Ctrl+C 與 Ctrl+X Ctrl+K 的暫停/停止語義。
- FR-093-08：環境開關：`/config` Artifacts 列、`enableArtifact` settings、`CLAUDE_CODE_DISABLE_ARTIFACT`、`permissions.deny` 的 `Artifact`，四種關閉路徑皆須生效且優先於任何 enable。
- FR-093-09：分享解析政策：artifact 建立需 claude.ai 登入、Anthropic API provider、非 CMEK/HIPAA/ZDR 組織、非 Bedrock/Agent Platform/Foundry；不符時 Claude 明確說明無法發佈（或產出本地 HTML 並說明原因），不得靜默失敗。
- FR-093-10：`Ctrl+]` 重開最近 artifact；`⧉` 狀態膠囊顯示數量；`CLAUDE_CODE_ARTIFACT_AUTO_OPEN=0` 抑制自動開瀏覽器。
- FR-093-11：組織治理：Owner 可整個關閉、RBAC 細粒度（Enterprise）、connector 呼叫獨立開關、公開分享開關、保留期限（私有/已分享分開）、Compliance API 列舉/取版本/刪除。

# 非功能需求 (NFR)
- NFR-093-01：artifact 內容不得明文包含使用者憑證；發佈前不得洩漏未公開的 token/key（依賴既有 secret 掃描流程或發佈前檢查）。
- NFR-093-02：發佈與更新為冪等（同內容重發不產生新 URL）；失敗不得留下半成品可見頁面。
- NFR-093-03：未授權觀看者不得讀取私有 artifact（以服務端 ACL 為準，不得僅靠 UI 隱藏）。
- NFR-093-04：`enableArtifact=false` 或 deny 規則時，任何路徑（含重啟、resume）都不得發佈。

# 驗收條件（可測試）
- AC-093-01：要求「做一個展示此 PR 的 artifact」→ 發佈成功、印出 URL、瀏覽器開啟；`/artifacts` 可見且 `d` 可刪除（需確認）。
- AC-093-02：plan 模式下發佈 → 出現核准提示；拒絕則無 artifact 產生。
- AC-093-03：含 connector 呼叫的頁面，觀看者未連接該 connector → 該區塊顯示 fallback 訊息；觀看者連接後重新載入 → 顯示其自己的資料。
- AC-093-04：`/config` 關閉 Artifacts → 再次要求發佈 → Claude 回覆不可用且未發出 publish 請求；刪除 settings 後恢復。
- AC-093-05：發佈 >16 MiB 頁面 → 拒絕並說明渲染大小上限；含 U+FFFD 的 HTML → 拒絕並指出行列。
- AC-093-06：非 Anthropic provider（如 Mistral/Bedrock）下要求發佈 → 明確錯誤訊息，不靜默改為其他行為（除明確 fallback 為本地 HTML 並告知）。
- AC-093-07：公開分享開啟後，未登入訪客看到 `Content is user-generated and unverified.`；關閉公開分享後既有公開連結失效。

# 相依
- REQ-066-mcp-subcommand / Connectors（connector-backed 頁面）。
- REQ-011-config-layers（`/config` 與 settings 開關）。
- REQ-002-permission-mode（plan/acceptEdits/manual 下的發佈核准矩陣）。
- REQ-084-agent-view（`/tasks` 監看 artifact 回覆）。

# 建議里程碑
M3 — 依賴 claude.ai 帳號體系與組織政策；對 oh-my-moda 而言，先做 FR-093-08/09（開關與資格閘），發佈本體以對接 claude.ai 服務為前提。

# 開放問題
- oh-my-moda 是否有意支援 Artifacts（依賴 claude.ai 服務與帳號），或僅需 `enableArtifact` 開關？需 lead/user 決策。
- 組織治理（CMEK/HIPAA/ZDR 禁用）在自託管情境如何對應？
- `/design-sync`、`/design`、Claude Docs 模板是否納入 oh-my-moda 範圍（依賴 claude.ai）？
