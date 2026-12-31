# 功能描述
Claude Code 可從已連線的 MCP server 載入 skills（beta）。這些來自 MCP 的 skills 會以 `server:skill` 形式出現在 `/` 選單中；非 MCP 來源的 skills 維持原本名稱。此需求定義 oh-my-moda 應如何發現、命名、呈現與執行 MCP 提供的 skills，避免與本機 skills 衝突。

# Claude Code 行為（含來源）
- Claude Code 2.1.332（2026-11-25）changelog：Added skills from MCP servers (beta). They show as `server:skill` in the `/` menu; other skills keep their names。
- 來源：`https://code.claude.com/docs/en/changelog`（2026-12-05 取得；changelog 僅明示 beta 與 `server:skill` 命名，未公開完整協定欄位）。

# 使用者故事
作為已連線多個 MCP server 的使用者，我希望 MCP server 提供的 skills 能直接出現在 `/` 選單並以 `server:skill` 形式辨識來源，讓我不必手動複製 MCP prompt/skill 定義，也能避免不同 server 提供同名 skill 時混淆。

# 功能需求 (FR)
- FR-111-01：系統必須在 MCP server 完成能力協商後，查詢該 server 是否提供 skills（例如其 resources/prompts/tools 能力中明確標示 skill 的項目），並將可用 skills 註冊到 `/` 選單。
- FR-111-02：MCP 提供的 skill 在 `/` 選單中的顯示名稱必須採用 `server:skill` 格式；`server` 為 MCP server 的設定名稱，`skill` 為 skill 名稱；非 MCP skill 不加前綴。
- FR-111-03：若同一 server 提供多個同名 skill，或 `server:skill` 與既有本機 skill 名稱衝突，系統必須以穩定規則消歧義並在 `/` 選單與 debug log 標示來源；不得靜默覆蓋本機 skill。
- FR-111-04：呼叫 `server:skill` 時，系統必須以該 MCP server 的能力執行該 skill；參數、上下文與回傳內容依 MCP 協定與該 server 宣告的 schema 處理。
- FR-111-05：MCP server 中斷、重新連線或被移除後，系統必須重新整理其 `server:skill` entries：新增者加入、消失者移除、變更者更新；不得保留指向已失效 server 的可執行項目。
- FR-111-06：此功能必須標示為 beta；設定層必須能關閉 MCP-provided skills，且關閉後 `/` 選單不得顯示任何 `server:skill` 項目。
- FR-111-07：`/skills` 或等效列表介面（若有）必須能區分 `local` 與 `mcp:<server>` 來源，並顯示名稱、來源 server、簡短描述與啟用狀態。
- FR-111-08：MCP skill 的執行錯誤（server 回傳 error、schema 驗證失敗、連線中斷）必須以可診斷訊息呈現，且不得使整個 CLI 崩潰或污染後續回合的狀態。

# 非功能需求
- NFR-111-01：啟動或連線時的 MCP skill 探索不得顯著拖慢 prompt 就緒時間；超時應降級為「該 server 無可用 skills」並記錄，而非阻塞所有 skills。
- NFR-111-02：`server:skill` 的解析必須避免 shell/命令注入；skill 名稱與 server 名稱在選單與內部 map 中必須一致編碼。
- NFR-111-03：除錯 log 必須能回答「這個 `server:skill` 來自哪個 server、何時取得、上次呼叫結果」。
- NFR-111-04：預設不執行未受信任 server 提供的 skill；需沿用既有 MCP 信任／allowlist 模型。

# 驗收條件（可測試）
- AC-111-01：連接一個測試 MCP server，提供名為 `summarize` 的 skill；`/` 選單出現 `testserver:summarize`，呼叫後由該 server 執行並回傳結果。
- AC-111-02：同時存在本機 skill `summarize` 與 MCP skill `testserver:summarize`；兩者皆可辨識且互不覆蓋；除去 `testserver:` 前綴不能誤觸 MCP skill。
- AC-111-03：兩個不同 MCP server 都提供 `summarize` 時，選單分別顯示 `a:summarize` 與 `b:summarize`；呼叫各自觸發對應 server。
- AC-111-04：停用該 MCP server 後，對應 `server:skill` 項目不再可執行，且列表不再顯示；重新啟用後恢復。
- AC-111-05：關閉 beta 設定後，`/` 選單不再出現任何 `server:skill`，本機 skills 不受影響。
- AC-111-06：MCP server 回傳 malformed skill 定義或執行錯誤時，CLI 顯示可診斷錯誤，會話不崩潰，其他 skills 仍可使用。

# 相依
- REQ-005-mcp（MCP 連線與管理）
- REQ-007-skills（skills 註冊、選單與執行語義）
- REQ-066-mcp-subcommand（`claude mcp` 管理介面）
- MCP 信任／allowlist 機制（若已存在；否則需一併定義）

# 建議里程碑
M2 — 依賴 MCP 與 skills 兩個子系統；適合作為 MCP beta 能力的一部分。

# 開放問題
- MCP 協定中「skill」的確切能力名稱／欄位為何？changelog 僅稱 skills from MCP servers；實作前需對照 MCP spec 與實際 server 回應確認。
- `server:skill` 中的 `server` 是設定名、URL 主機名還是 server 自報 name？衝突時如何逸出 `:` 字元？
- MCP skill 是否支援參數 schema、互動式提問與 `disable-model-invocation` 等本機 skill frontmatter 等價物？
- beta 開關的設定鍵名稱為何？是否預設開啟？

# MCP skills 的協定與 CC 行為（sa 2027-01-01）

**來源：官方文件，行為未實測。** code.claude.com/docs/en/mcp「Use skills from MCP servers」、modelcontextprotocol.io/extensions/skills/overview（SEP-2640 Final）。

**實測嘗試（CC 2.1.358，`docs/architecture/SA-120/`）：** 斷網沙盒中（一般 `-p`、互動 TUI、第一方 base URL 覆寫、旗標與政策快取）CC 只送 `server/discover`、`resources/list`、`tools/list`，從未送 `skills/list`。文件要求互動 session、直連 Anthropic、可擷取功能旗標；本環境無法滿足。

**協定欄位**
- 伺服器在 `server/discover` 宣告 `resources` 與 `extensions["io.modelcontextprotocol/skills"]`（選填 `directoryRead`）；協定 2026-07-28 以後。
- `skills/list` → `{resultType:"complete", skills:[{uri, frontmatter, resources}], ttlMs, cacheScope, nextCursor?}`；`resources` 是 `[{uri, digest:"sha256:…", size}]` 完整清單或 `"dynamic"`。`skills/get {uri}` → `{skill}`。內容走 `resources/read`。
- 主機必須：只讀清單內的檔、逐檔驗大小與 SHA-256、比對 frontmatter；驗證失敗不載入；不預先抓檔；每個 skill 至少支援 512 檔／16 MiB；不同來源同名不得互相覆蓋。

**CC 行為（文件）**
- 版本 2.1.331 起；`-p`、GitHub Actions、Agent SDK 不支援；自訂 `ANTHROPIC_BASE_URL`、`apiKeyHelper`、`ANTHROPIC_AUTH_TOKEN` 不支援。
- 名稱 `<server>:<skill>`，`/名稱` 可直接呼叫；manual／acceptEdits 模式模型載入前詢問。
- 不支援 `allowed-tools` 與 `!` 命令。
- deny `Skill(mcp__srv__*)` 擋全部（含手打）；`Skill(srv:pdf)` 擋單一；`mcp__srv` 擋 skills 與工具；一般 resource 讀取仍可（要擋須 deny `ReadMcpResourceTool`）。
- managed `disableDirectMcpSkills` 關閉非 connector 的 skills。

**ommd 待裁決（pm）：** ommd 走 moda 端點，照 CC 的「直連 Anthropic」條件會永遠關閉；建議屬 moda 平台例外、不照抄該條件。`-p` 是否支援照 CC（不支援）。

**PM 裁決（2027-01-01）：**
- **moda 平台例外：** 不照抄 CC 的「直連 Anthropic、自訂端點／權杖不啟用、需可擷取功能旗標」條件。理由：ommd 一律走 moda 端點，照抄等於永遠停用。
- 其餘照 CC：預設開啟；`-p` 與 SDK 不支援；`manual`／`acceptEdits` 模式下模型載入前詢問；不支援 `allowed-tools` 與 `!` 命令；deny 規則與 managed `disableDirectMcpSkills` 依上節；內容驗證（大小、SHA-256、frontmatter）失敗不載入。
- 上節與 FR-111-01～06 衝突時以上節為準。CC 行為未實測的部分，驗收以官方文件與 SEP-2640 為依據。
- **範圍（PM 2027-01-01）：** 本單只做手打 `/<server>:<skill>` 與送模型的技能清單。`/` 選單列出（FR-111-02 的選單部分）併入 SA-135；FR-111-07 因 `/skills` 尚未支援而不適用，日後實作 `/skills` 時一併做。
