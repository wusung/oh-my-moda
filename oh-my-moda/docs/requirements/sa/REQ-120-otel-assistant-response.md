# 功能描述
OpenTelemetry 回應日誌（response logging）：當明確啟用（`OTEL_LOG_ASSISTANT_RESPONSES=1`）時，Claude 經由 SendUserMessage（CLI 對應的送訊息通道）送出的文字會產生 `assistant_response` OTel 事件；未啟用時，`tool_input` 僅含該文字的長度而不含內容。預設不記錄回應內容。

# Claude Code 行為（含來源）
- Claude Code 2.1.332（2026-11-25）changelog，原文兩條：
  - "Added an OpenTelemetry `assistant_response` event for text Claude sends through SendUserMessage or Cowork's message tool, when response logging is on"（Added 節）
  - "Changed OpenTelemetry `tool_input` to show only the length of text sent through SendUserMessage or Cowork's message tool, unless response logging is on (`OTEL_LOG_ASSISTANT_RESPONSES=1`)"（Changed 節）
- 相關 2.1.329 條目（Code Mode 與 OTel 並存）已由 REQ-114-code-mode（FR-114-11）涵蓋，本 REQ 不重複。
- 同版本另有「Desktop Code tab 的 `service.name` 預設改為 `claude-code-desktop`」一條，為 Desktop 專屬，不在 oh-my-moda（終端 CLI）範圍，僅記錄。
- 來源：`https://code.claude.com/docs/en/changelog`（2026-12-05 取得）。

# 使用者故事
作為需要稽核 Claude 實際對使用者說了什麼的組織（例如合規抽查），我希望在明確開啟回應日誌後，OTel 管線能收到 `assistant_response` 事件；而未開啟時，任何 payload 都不得洩漏回應文字，`tool_input` 只保留長度資訊。

# 功能需求 (FR)
- FR-120-01：僅當 response logging 明確啟用（環境變數或等價設定，例如 `OTEL_LOG_ASSISTANT_RESPONSES=1`）時，系統才發送 `assistant_response` OTel 事件；預設關閉。
- FR-120-02：`assistant_response` 事件涵蓋 Claude 經由 SendUserMessage（CLI）送出的文字；Cowork 的 message tool 屬 Desktop 範疇，非 oh-my-moda 範圍（見開放問題）。
- FR-120-03：未啟用 response logging 時，`tool_input` 中與 SendUserMessage／message tool 相關的文字欄位僅呈現字元長度，不得包含原文。
- FR-120-04：啟用 response logging 時，`tool_input` 可含原文（與 2.1.332 的「unless response logging is on」一致）。
- FR-120-05：`assistant_response` 事件必須帶可關聯的識別資訊（至少 session／conversation 識別與 model 識別；確切屬性集見開放問題），以便與同 session 的其他事件關聯。
- FR-120-06：response logging 的開關為正交旗標：不得因其開啟而連帶開啟其他內容型日誌（如完整 prompt、tool result 全文）。
- FR-120-07：啟用狀態必須可從啟動設定／`/status` 類介面辨識（至少能查出目前是否啟用），避免「以為沒記實際上有記」的錯配。

# 非功能需求
- NFR-120-01：未啟用時不得產生 `assistant_response` 事件，也不得在任何 log／span 屬性中夾帶回應文字。
- NFR-120-02：事件發送失敗不得影響對話流程（與既有 OTel 事件一致的非阻斷語義）。
- NFR-120-03：文件須明示隱私影響：開啟後 response 文字會進入 OTel 後端，組織須自行評估保留政策。

# 驗收條件（可測試）
- AC-120-01：預設（未設旗標）執行一輪對話，OTel 輸出中無 `assistant_response` 事件；`tool_input`（若有）僅含長度數值。
- AC-120-02：設 `OTEL_LOG_ASSISTANT_RESPONSES=1` 後執行一輪對話，收到至少一筆 `assistant_response` 事件，內容對應 Claude 實際送出的文字。
- AC-120-03：開啟旗標後，`tool_input` 依新語義包含（或旁路提供）原文；關閉後僅長度。
- AC-120-04：旗標開關在同一設定下兩次啟動行為一致；變更旗標後重啟即生效。
- AC-120-05：以 mock exporter 驗證事件不阻斷對話（exporter 拋錯時對話正常完成）。

# 相依
- REQ-114-code-mode（FR-114-11 定義了 `tool_use_id` 前綴與 REPL 範圍；本需求為一般路徑）
- REQ-097-status-command（FR-120-07 的可查詢面可併入 `/status`）
- 既有 OTel 匯出基礎設施（若 oh-my-moda 尚未具備，本 REQ 連同事件基礎設施一併排程）

# 建議里程碑
M3 — 觀測性增強；依賴 OTel 基礎設施是否先行。

# 開放問題
- changelog 未給 `assistant_response` 的屬性 schema（事件名稱大小寫、必要屬性、是否含 token 用量）；實作前需對照官方文件或實測確認。
- Cowork／Desktop 的 message tool 與 CLI SendUserMessage 的事件是否同事件名、差異屬性為何，未述明。
- `OTEL_LOG_ASSISTANT_RESPONSES` 與既有 `OTEL_LOG_*` 旗標家族的一致性與優先序未述明。
- 2.1.332 的 `service.name` 預設變更（`claude-code-desktop`）為 Desktop 專屬；oh-my-moda 的預設 `service.name` 應為何值，待決定。
- 事件是否受取樣（sampling）影響、是否包含 tool 呼叫上下文，未述明。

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

