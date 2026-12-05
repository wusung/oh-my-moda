# 功能說明

Claude Code 提供內建 **`LSP` 工具**：透過 Language Server Protocol（LSP）對接使用者安裝的語言伺服器，提供 code intelligence（跳轉定義、查找 references、型別資訊、符號列表、工作區符號搜尋、找實作、call hierarchy），並在每次檔案編輯後**自動把 type errors／warnings 回報給模型**（無需另跑 build）。

Claude Code 行為要點（【來源: https://code.claude.com/docs/en/tools-reference（2026-12-05 讀取）】）：

- `LSP` 工具權限類別為「No」（與 Read/Grep/Glob 同類；`Read(<path>)` 類路徑規則涵蓋 LSP）。
- 工具在語言伺服器存在前保持 inactive；每個檔案在「該語言的 code intelligence plugin 已安裝但 server 無法啟動」時，每次 LSP 呼叫回傳 error result。
- 在 cloud session 中不啟動 plugin 語言伺服器，LSP 工具保持 inactive。
- 每次編輯後自動回報診斷；對話中顯示 `Found N new diagnostic issues in M files (ctrl+o to expand)` 摘要行。

plugin／server 設定（【來源: https://code.claude.com/docs/en/plugins/code-intelligence.md、https://code.claude.com/docs/en/plugins/components.md、https://code.claude.com/docs/en/plugins/manifest-reference（2026-12-05 讀取）】）：

- 語言伺服器由 **code intelligence plugin** 提供（Anthropic 官方 marketplace 有 13 種語言 plugin；使用者自行安裝 server binary，plugin 只宣告如何連線）。
- plugin 以 `.lsp.json`（或 manifest `lspServers`）宣告 server：鍵＝server 名稱，值為 `{ command, args, extensionToLanguage（必填，≥1 個 `.ext → languageId`）, transport（`stdio` 預設；`socket` 被接受但一律走 stdio）, env, initializationOptions, settings, workspaceFolder, startupTimeout（ms）, shutdownTimeout（ms，v2.1.333+ 預設 60000）, requestTimeout（ms，預設 60000，v2.1.288+）, restartOnCrash（預設 true）, maxRestarts, diagnostics（預設 true）}`。
- stdio 協議：stdout 只傳 LSP 訊息；header ≤ 64 KiB、body ≤ 32 MiB；違反 → 斷線，計入 crash（`restartOnCrash`／`maxRestarts`）。binary 不存在 → debug log `LSP server <name> failed to start`；extension 衝突時先註冊者勝出；`lspServers` manifest 鍵與 `.lsp.json` 合併載入（後者先、前者覆蓋同名）。

omd 現況：**完全無 LSP 支援**——`crates/oh-my-moda-agent/src/tool/` 無 lsp.rs；`permission_rules.rs` `KNOWN_TOOLS` 無 `lsp` token；無任何 LSP client、無診斷回報機制。REQ-172 已將 LSP 列入 read-class 工具的防護範圍規劃。

本 REQ 規格化 ommd 對齊：內建 LSP client（stdio JSON-RPC）、`LSP` 工具、編輯後診斷注入、`lspServers` 設定宣告。ommd 無 plugin marketplace，v1 不做 plugin 機制，server 以設定檔宣告（見 OQ-1）。

# 使用者故事

作為 ommd 使用者（ommd 以 Rust 等系統語言開發），我希望 ommd 在我（或模型）編輯檔案後立即看到型別錯誤，並能跳到定義、找 references、看 hover 型別、列檔案／工作區符號、找實作與 call hierarchy，而不是靠 grep 猜測或每次都跑完整 build；且我不需要編輯器，只需要在設定檔宣告一次語言伺服器（如 `rust-analyzer`），與 Claude Code 的使用體驗一致。

# 功能需求 (FR)

- FR-186-01（設定宣告）：ommd 設定（settings.json 系列，沿用 ommd 既有設定載入層級與優先序，見 OQ-1）新增 `lspServers` 物件，鍵＝server 名稱，值＝server 設定。欄位與語意與 CC `lspServers` 一致：`command`（必填，無空白；有空白須以絕對路徑且 `/` 開頭）、`extensionToLanguage`（必填，≥1 個 entry，key 以 `.` 開頭，值為 LSP languageId）、`args`、`transport`（`stdio` 預設；`socket` 接受但仍走 stdio）、`env`、`initializationOptions`、`settings`（以 `workspace/didChangeConfiguration` 送出）、`workspaceFolder`、`startupTimeout`（ms，正整數）、`shutdownTimeout`（ms，預設 60000）、`requestTimeout`（ms，預設 60000）、`restartOnCrash`（預設 true）、`maxRestarts`（0 以上整數）、`diagnostics`（預設 true）。設定無效（缺 `command`／`extensionToLanguage` 空／未知鍵）→ 該 server 不啟動、log 一筆 `lspServers[<name>] invalid: <原因>`、其餘 server 與主流程不受影響。session 啟動時載入一次；v1 不熱重載。
- FR-186-02（生命週期）：lazy spawn——首個匹配副檔名的 Edit/Write/LSP 呼叫時啟動 server；stdio JSON-RPC；`initialize` 攜 `initializationOptions` 與 `workspaceFolder`（預設 workspace root）與 client capabilities（`textDocument.synchronization` 支援 didOpen/didChange/didSave/didClose）；`initialized` 後可服務請求。session 結束時送 `shutdown` → `exit`；逾時 `shutdownTimeout` 後強制結束 process。
- FR-186-03（文件同步）：ommd 寫入檔案後送 `textDocument/didOpen`／`didChange`（full 同步）→ `didSave`；檔案刪除或 session 結束送 `didClose`。診斷必須反映最新內容。
- FR-186-04（`LSP` 工具，read-only）：操作（`operation` 欄位）：`goToDefinition`、`findReferences`、`hover`、`documentSymbol`、`workspaceSymbol`（以 `query` 字串）、`implementation`、`callHierarchy`（`direction: incoming|outgoing`）。輸入含 `file`（絕對路徑）、`line`、`character`（`workspaceSymbol` 除外；模型面 1-based，內部轉 LSP 0-based／UTF-16 code unit，見 OQ-7）。輸出：結構化 location 清單（`uri`、range、預覽行文字）；結果過多時截斷並註明總數（上限 OQ-9）。工具 permission 類別＝read（免提示，與 Read/Grep/Glob 同類）；`lsp` 加入 permission rules 的 `KNOWN_TOOLS`（對齊 CC D-007）。
- FR-186-05（編輯後診斷）：Write/Edit 成功後，對該 server 等待 `publishDiagnostics`（debounce 窗口見 OQ-4），把摘要附加到 tool result：`Found N new diagnostic issues in M files`，內含前 K 條（file、line、severity、message；K 見 OQ-2）；`diagnostics: false` 或 server 未啟動時靜默略過（debug log 記錄）。同檔同診斷（uri＋range＋code＋message 雜湊）不重複回報給模型（依檔案版本 dedupe）。
- FR-186-06（錯誤語意，無靜默失敗）：server 未設定／未啟動／啟動失敗／請求逾時／crash 後停用 → 每次 LSP 呼叫回傳 error result（含 server 名與原因，例：`LSP server "rust-analyzer" failed to start: executable not found in PATH`）；不 panic、不影響主迴圈；診斷失敗退化為無診斷＋debug log。請求逾時（`requestTimeout`）→ 送 `$/cancelRequest` 並回傳 timeout error。
- FR-186-07（崩潰與重啟）：server 異常退出或 stdout 違反協定（header >64 KiB／body >32 MiB／非協定位元組）→ 計 1 次 crash；`restartOnCrash=true` 時依退避重啟（OQ-6），`maxRestarts` 用盡後停用該 server（本 session），後續呼叫回 error result；stderr 轉入 ommd debug log（截斷）。
- FR-186-08（`-p` 與 subagent）：LSP 工具在非互動模式與 subagent 中可用；診斷以純文字附加於 tool result。TUI 模式呈現方式見 OQ-2。
- FR-186-09（多 server 衝突）：同一副檔名被多個 server 覆蓋 → 先註冊者（順序依 OQ-1 裁決）取得該副檔名，其餘該副檔名停用並 log 一行 `LSP server "<name>" is not used for <ext> files`（對齊 CC）。
- FR-186-10（信任模型）：server 以使用者權限執行；文件明載「設定 `lspServers`＝信任該 binary」（同 MCP server 信任模型）；ommd 不沙箱化、不代裝 binary。`lspServers` 不支援 `${VAR}` 展開（v1；OQ-8）。
- FR-186-11（不代裝、無 marketplace）：ommd 不下載、不安裝語言伺服器；缺 binary 時工具回 error result 並在文件列出常見語言的安裝指引（僅文件）。
- FR-186-12（無 server 不註冊工具）：未設定任何 `lspServers` 時，`LSP` 工具不出現在工具列表（對齊 CC「tool stays inactive」）；設定至少一個 server 後才註冊。
- FR-186-13（權限路徑）：LSP 屬 read 類，`Read(<glob>)` 類路徑規則涵蓋 LSP（對齊 CC `Read(~/secrets/**)` 涵蓋 `Read, Grep, Glob, LSP`）；`deny: ["LSP"]` 全域拒絕 LSP；與 REQ-172（working-directory 圍欄）一致：working directory 外的檔案路徑受同一圍欄約束。

# 非功能需求

- NFR-186-01：未設定 `lspServers` 時，ommd 行為與現行完全一致（零 spawn、零額外 I/O、工具列表不變）。
- NFR-186-02：協定合規——header `Content-Length`（ASCII）、CRLF、header ≤ 64 KiB、body ≤ 32 MiB；違反即斷線並計 crash。
- NFR-186-03：無靜默失敗——所有失敗路徑進 debug log（`OMD_DEBUG`），含 server 名、操作、原因；工具結果為可讀錯誤字串。
- NFR-186-04：可測性——測試內建 mock LSP server fixture（Rust、stdio JSON-RPC：支援 initialize／definition／references／hover／documentSymbol／workspace/symbol／implementation／callHierarchy／publishDiagnostics／shutdown，可注入延遲、crash、超大 header）；不依賴真實 gopls/pyright。
- NFR-186-05：相依最小化——以 serde_json 手刻 LSP framing 或僅引入 `lsp-types`（型別）；不引入完整 LSP client 框架（Lead 裁決）。
- NFR-186-06：文件——`docs/` 新增 lspServers 設定說明：欄位表、gopls／pyright／rust-analyzer 範例、常見錯誤排查（binary 不在 PATH、extension 衝突、診斷不出現）、與 CC plugin 機制差異對照表。

# 非目標（本 REQ 不做）

- plugin marketplace／plugin 機制、官方 marketplace 對接、自動安裝語言伺服器、LSP plugin 推薦對話框（CC 的 LSP plugin recommendation dialog 等價物；是否需要見 OQ-3）。
- code actions／quick fix、rename、formatting、code lens、inlay hints、semantic tokens（另立 REQ）。
- cloud session 的 LSP 差異處理（ommd 無 cloud session；若未來有，另立 REQ）。
- MCP 化的 LSP 暴露（ommd MCP client 側 REQ-005 未落地，無相關性）。
- 診斷的「自動修正」（那是模型行為，非本工具職責）。

# 驗收條件（可測試）

- AC-186-01：設定 mock server（`.mock` → `mock-lsp`）後，對一個 `.mock` 檔 Write → tool result 含 `Found 2 diagnostic issues` 與檔案路徑與兩條診斷；對同一檔再次 Write（內容不變）不重複回報同一（range, code）診斷。
- AC-186-02：`LSP` `goToDefinition`（mock 回固定 location）→ 輸出含該 uri 與 `start.line/character`；`findReferences`／`hover`／`documentSymbol`／`workspaceSymbol`／`implementation`／`callHierarchy(incoming|outgoing)` 各至少一例通過。
- AC-186-03：未設定 `lspServers` → 工具列表無 `LSP`、Write/Edit 輸出與變更前一致（無新增行）。
- AC-186-04：`command` 指向不存在的 binary → 首次 LSP 呼叫回 error result 含 `failed to start`；同 session 後續呼叫不重試 spawn；debug log 有且僅有一行啟動失敗記錄。
- AC-186-05：mock server 於回應前 `exit(1)` → 依 `restartOnCrash`/`maxRestarts` 重啟（spawn 次數＝maxRestarts+1）；超限後回 error result 且不再 spawn。
- AC-186-06：mock server 送 `Content-Length: 70000` → ommd 斷線、計 crash、依重啟策略；debug log 含 server 名與原因。
- AC-186-07：`-p` 模式執行 `LSP goToDefinition` → 正常回傳純文字結果；permission prompt 不出現（read 類）；`deny: ["LSP"]` 時呼叫被拒。
- AC-186-08：session 結束 → mock 收到 `shutdown` 後 `exit`；`shutdown` 不回應超過 `shutdownTimeout` → mock process 被 kill（fixture 可偵測）。
- AC-186-09：兩個 server 皆宣告 `.mock` → 僅先註冊者生效；log 出現 `not used for .mock`；另一 server 不 spawn。
- AC-186-10：`requestTimeout=200`、mock 延遲 1000ms 回應 → 工具回 timeout error；mock 收到 `$/cancelRequest`。
- AC-186-11：`extensionToLanguage` 缺 `.` 前綴／`extensionToLanguage` 為空／未知鍵 → 該 server 不啟動、log 一筆 `invalid`、其餘 server 正常。
- AC-186-12：`KNOWN_TOOLS` 含 `lsp`；`lsp` 出現在權限規則驗證（REQ-116）的合法工具名單；`Read(**/*.rs)` 路徑規則涵蓋 LSP 呼叫（若規則語意如此，依 REQ-172/153 對齊；否則於 OQ-7 裁決後改寫）。

# 開放問題

- OQ-1【Lead（技術）】：`lspServers` 的設定層級與優先序——建議兩層：user（`~/.claude/settings.json`，沿用 ommd 現行 user 層）與 project（`./ommd.json`／`./.claude/settings.json`），project 覆蓋 user；project 層是否需 workspace trust 把關（對齊 CC trust 語意）由 Lead 裁決。
- OQ-2【PM】：TUI 診斷摘要呈現——沿用 CC 單行 `Found N new diagnostic issues`＋展開機制 vs 直接內嵌完整清單（ommd 無 Ctrl+O 慣例時的降級）；內嵌時 K 上限值（建議 10）。
- OQ-3【PM】：是否需要「建議安裝」提示（CC 的 LSP plugin recommendation 等價物；ommd 無 marketplace，僅能提示「偵測到 .rs 檔但無對應 server，可安裝 rust-analyzer」）——做不做、做到什麼程度。
- OQ-4【Lead】：診斷 debounce 窗口與合併策略（建議 300–500ms 或以 server idle 為準）。
- OQ-5【PM】：v1 是否納入 code actions（quick fix）／rename？建議排除，另立 REQ。
- OQ-6【Lead】：`maxRestarts` 預設值與重啟退避（CC 未載明；建議 3 次、指數退避 1s/2s/4s）。
- OQ-7【Lead/PM】：模型面行號 1-based ↔ LSP 0-based／UTF-16 code unit 轉換位置（工具層轉換，模型永不見 0-based）；`LSP` 路徑規則與 `Read(...)` 是否完全等價（含符號連結）。
- OQ-8【Lead】：`env` 值是否支援 `${VAR}` 展開（CC 文件未載明 lspServers.env；plugin 欄位支援）；建議 v1 原樣傳值不展開。
- OQ-9【PM/Lead】：`workspaceSymbol` 結果上限（建議 100 筆，超出截斷並在輸出註明總數）。

# 相依

- REQ-001（內建工具框架）、REQ-154（互動 TUI／回合渲染；診斷呈現）、REQ-172（讀路徑圍欄；LSP 屬 read 類）、REQ-116（permission 規則驗證；`lsp` token）、REQ-153（權限模式矩陣）。
- REQ-005（MCP transport）不相依；REQ-183（tool search）不相依。
- 程式碼：`crates/oh-my-moda-agent/src/tool/lsp.rs`（新增）、`crates/oh-my-moda-config`（`lspServers` 解析）、`crates/oh-my-moda-cli`（Edit 後診斷注入點）、`crates/oh-my-moda-config/src/permission_rules.rs`（`KNOWN_TOOLS` 加 `lsp`）。

# 建議里程碑

待 PM 裁決（建議 M3，與 REQ-185 同級；不排在 REQ-005 之前）。本 REQ 為規格，不構成實作授權；派工由 Lead 決定。

# 變更紀錄

- 2026-12-05：初版。來源：使用者指示巡檢 CC 功能、挑尚未有 REQ 的功能區。CC 行為依 code.claude.com/docs/en/tools-reference（LSP 工具、`Permission required: No`、權限字串 `lsp`、read 路徑規則涵蓋 `Read, Grep, Glob, LSP`、cloud session 不啟動 server、error result 語意）、/docs/en/plugins/code-intelligence.md（13 個官方 code intelligence plugin、binary 自行安裝、`Found N new diagnostic issues` 摘要行、Ctrl+O 展開）、/docs/en/plugins/components.md（`.lsp.json`：`command`／`extensionToLanguage` 必填、stdio 為主、binary 由使用者安裝）、/docs/en/plugins/manifest-reference（`lspServers` 完整欄位表：`transport`／`env`／`initializationOptions`／`settings`／`workspaceFolder`／`startupTimeout`／`shutdownTimeout`（預設 60000）／`requestTimeout`（預設 60000）／`restartOnCrash`（預設 true）／`maxRestarts`／`diagnostics`（預設 true）；stdout header ≤64 KiB、body ≤32 MiB；extension 衝突 first-registered-wins；`.lsp.json` 先載、manifest 後覆蓋），2026-12-05 讀取。ommd 現況：無 LSP（rg 無命中）、`KNOWN_TOOLS` 無 `lsp`、REQ-172 已預留 LSP 為 read 類工具。
