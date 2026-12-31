# 功能說明

Claude Code 提供內建 **LSP 工具**，支援語言伺服器協議（Language Server Protocol）的標準操作，包括定義（definition）、參考（references）、懸停（hover）、文件符號（documentSymbol）、工作區符號（workspaceSymbol）、實作（implementation）、呼叫階層（callHierarchy）等。此外，在編輯後（寫檔）自動觸發語言伺服器的診斷回報，顯示類型錯誤與警告訊息（例如 “Found N new diagnostic issues in M files”）。

# Claude Code 行為要點（來源：https://code.claude.com/docs/en/tools-reference、https://code.claude.com/docs/en/plugins/code-intelligence.md、https://code.claude.com/docs/en/plugins/components.md、https://code.claude.com/docs/en/plugins/manifest-reference（2026-12-05 讀取））

- LSP 工具支援的操作：definition、references、hover、documentSymbol、workspaceSymbol、implementation、callHierarchy。
- 讀取類操作（如 definition、references、hover、documentSymbol、workspaceSymbol）免除權限提示。
- 寫檔後自動回報類型錯誤／警告：`Found N new diagnostic issues in M files`。
- 語言伺服器由 `lspServers` 設定宣告（欄位包括 command、extensionToLanguage、transport、requestTimeout、restartOnCrash 等），對應 Claude Code 的 `.lsp.json`／`lspServers` 設定。
- ommd 無 plugin marketplace，v1 不做 plugin 機制、不代裝 binary。
- Claude Code 文件明載：cloud session 不會啟動語言伺服器；若無伺服器時，每次 LSP 工具呼叫皆回 error result。

# ommd 現況（2026-12-05 實測）

- `crates/oh-my-moda-agent/src/tool/` 無 LSP 相關實作。
- `permission_rules.rs` 的 `KNOWN_TOOLS` 未含 `lsp` token。
- 無 TUI 為 LSP 工具的呈現與結果渲染。
- 無寫檔後自動診斷回報機制。

# 本 REQ 規格化 ommd 對齊

內建 LSP 工具、讀取類免權限、寫檔後自動診斷、TUI 呈現與結果顯示、支援多種 LSP 操作。

# 使用者故事

作為後端工程師，我希望在編輯程式碼時能即時透過 LSP 取得函式定義、參考位置、類型資訊，並在儲存檔案後自動看到編譯器或語言伺服器回報的錯誤與警告，以減少來回切換終端與外部工具的需求。

# 功能需求 (FR)

- FR-186-01（工具定義）：新增內建 `LspTool`（`crates/oh-my-moda-agent/src/tool/lsp_tool.rs`）。輸入 schema：`operation`（列舉：definition、references、hover、documentSymbol、workspaceSymbol、implementation、callHierarchy）、`params`（依 operation 而異的結構，例如 `definition` 需要 `position` 或 `range`、`references` 需要 `position` 等）。
- FR-186-02（讀取類免權限）：對 `definition`、`references`、`hover`、`documentSymbol`、`workspaceSymbol` 五種 operation，工具呼叫時不觸發權限提示（與 Read/Grep/Glob 同類）。
- FR-186-03（寫檔後診斷）：當偵測到 `.rs`、`.ts`、`.js` 等可支援語言的檔案被寫入（Write/Edit 命令）時，自動呼叫對應語言伺服器的診斷更新，並將結果以 `⎿` 縮排顯示在工具呼叫結果區塊，格式為 `Found N new diagnostic issues in M files`。
- FR-186-04（語言伺服器設定）：讀取用戶設定（`~/.claude/settings.json`）中的 `lspServers` 欄位，每個伺服器包含 `command`（陣列）、`extensionToLanguage`（對應副檔名至語言 ID）、`transport`（`stdio`、`tcp`、`ws` 等）、`requestTimeout`（毫秒）、`restartOnCrash`（布林值）。
- FR-186-05（TUI 呈現）：工具呼叫結果顯示為 `● LspTool(<operation>)`（單行、截斷），結果以 `⎿` 縮排顯示前幾行＋`… +N lines`；診斷訊息以相同縮排顯示。
- FR-186-06（錯誤處理）：語言伺服器不可用時（未設定、啟動失敗、請求逾時），回傳 error result，訊息含具體原因（如 “Lsp server not configured for language XXX” 或 “Failed to start lsp server: …”）。
- FR-186-07（非互動模式）：`-p`（非互動）模式下，LSP 工具仍可執行並回傳結構化結果（JSON），不依賴 TUI。
- FR-186-08（權限）：`LspTool` 免權限提示（讀取類語意）；`KNOWN_TOOLS` 新增 `lsp` token；`deny` 規則可整體停用。
- FR-186-09（subagent）：subagent 內觸發 LSP 工具時，結果冒泡至主 session TUI 上呈現（與 permission prompt 同通道）。
- FR-186-10（hooks）：`PreToolUse` matcher 可匹配 `LspTool`（沿用現有 hook 機制）。

# 非功能需求

- NFR-186-01：不破壞對話流——LSP 工具執行期間，渲染不閃爍、不遺失已輸入內容；結果回傳後 TUI 狀態（status line、計畫等）完整恢復。
- NFR-186-02：效能——單次 LSP 請求（含逾時控制）應在 2 秒內完成（視語言伺服器回應而定）；診斷更新僅在寫檔後觸發，避免頻繁輪詢。
- NFR-186-03：不新增重依賴——僅使用標準庫與現有非同步運行時（tokio/async-std），不引入第三方 LSP 客戶端庫（可實作基於 JSON-RPC 的簡易客戶端）。
- NFR-186-04：診斷訊息大小控制：單次診斷回報最多顯示 20 條，超過則顯示 `… +X more` 並提供完整診斷可透過 `/context` 查詢。

# 非目標（本 REQ 不做）

- 語言伺服器的安裝與二進位代理（使用者自行安裝或透過 `/plugin` 安裝二進位伺服器）。
- 複雜的程式碼編輯重構（如 rename、extract method）僅限於 LSP 工具提供的基本操作。
- LSP 伺服器的容錯與重試機制（超過逾時即錯誤）。
- 工作區（workspace）層級的設定與多根目錄支援（v1 單一資料夾模式）。

# 驗收條件（可測試）

- AC-186-01：模型呼叫 `LspTool({operation: "definition", params: {position: {line: 10, character: 5}}})` → TUI 顯示 `● LspTool(definition)`，結果以 `⎿` 縮排顯示返回的定義位置（檔案、行、字元），無權限提示。
- AC-186-02：在未設定 `lspServers` 的情況下呼叫任何 LSP 操作 → 回傳 error result，訊息含 “Lsp server not configured” 字樣。
- AC-186-03：設定 `lspServers` 包含一個簡易的偽語言伺服器（例如回傳固定 hover 文字）後，對支援副檔名的檔案進行寫檔（Write 工具）→ 工具呼叫結果區塊出現 `⎿ Found 1 new diagnostic issues in 1 files` 等診斷訊息。
- AC-186-04：`multiSelect` 不適用；對於支援的 operation，結果皆為結構化 JSON（依 operation 而定），可透過 `-p --output-format stream-json` 取得完整物件。
- AC-186-05：`-p` 模式下呼叫 `LspTool` → 回傳 JSON 結果（不含 TUI 標題），無 panic、無掛起。
- AC-186-06：`Permission.deny` 加入 `LspTool` → 呼叫被拒（沿用 deny 路徑）；未 deny → 無 permission prompt（因為為讀取類工具）。
- AC-186-07：subagent 內觸發 `LspTool` → 結果出現在主 session TUI（或依 OQ-4 裁決行為）；主 session 答覆後 subagent 收到結果並繼續。
- AC-186-08：設定 `requestTimeout` 為 500ms，語言伺服器故意延遲 1000ms 回應 → 工具呼叫逾時回傳 error result，訊息含 “timeout” 字樣。

# 開放問題

- OQ-1【Lead】：是否應支援多個語言伺服器並依副檔名分派（extensionToLanguage mapping）？建議採用。
- OQ-2【PM】：診斷訊息是否應該在編輯區底部以虛線框顯示（如 VS Code）？建議暫不實作，僅在工具結果區顯示。
- OQ-3【Lead】：語言伺服器啟動失敗時是否應該自動重試？建議不重試，直接回錯誤讓使用者處理。
- OQ-4【PM】：是否應該將 LSP 工具列為 `Read` 類工具（免權限）？建議是的，因其主要為查詢操作。
- **PM 裁決（2027-01-01，依 `docs/architecture/SA-186/design.md` §3 的 CC 實測，取代本檔衝突條文）：** (1) `workspaceSymbol` 不設 100 筆上限，用現有工具輸出上限。(2) OQ-2：診斷另附提醒、不放進工具結果；畫面仍顯示一行 `Found N new diagnostic issues in M files`。(3) v1 只做 stdio，其他 `transport` 略過該伺服器並警告。
- **已採用的設計（lead）：** 沙箱啟用時語言伺服器也進沙箱（ommd 自訂，比 CC 嚴；安全理由：否則寫入建置腳本再觸發伺服器，即可在沙箱外執行程式）。`lspServers` 只來自外掛（照 CC）。其餘條文由 sa 依設計 §3 改寫。

# 相依

- REQ-001（內建工具框架）
- REQ-154（互動 TUI／回合渲染）
- REQ-153（權限模式）
- REQ-116（deny 規則驗證）
- 程式碼：`crates/oh-my-moda-agent/src/tool/lsp_tool.rs`（新）、`crates/oh-my-moda-cli`（TUI 呈現、寫檔偵測觸發）、`crates/oh-my-moda-config`（`lspServers` 解析與驗證）、`crates/oh-my-moda-config/src/permission_rules.rs`（新增 `lsp` token）。

# 建議里程碑

待 PM 裁決（建議 M3，與 REQ-187／REQ-190 同批）。本 REQ 為規格，不構成實作授權；派工由 Lead 決定。

# 變更紀錄

- 2026-12-07：初版。來源：使用者指示巡檢並挑選未有 REQ 的功能區。CC 行為依 code.claude.com/docs/en/tools-reference（LSP 工具節）與 plugins/code-intelligence.md、plugins/components.md、plugins/manifest-reference（2026-12-05 讀取）。ommd 現況：無 LSP 工具實作、無 `lsp` token、無診斷回報機制。