# 內建工具預設停用：專用工具改由 `--tools` 開啟（沿用 Claude Code `--tools` 語意）
> **註記：此 REQ 已被使用者 2026-12-10 改採 Claude Code 預設而作廢。**
> **目前行為：** ommd 預設遵循 Claude Code 行為，註冊完整內建工具組（Read、Write、Edit、Fs、Glob、Grep、WebFetch 等），可透過 `--tools` 參數調整。

# 功能說明

**使用者裁決（2026-12-06，handoff/BUILTIN-TOOLS-OFF-sa-pm-lead.md）**：ommd 預設**不**把專用工具（Read／Edit／Write 等）送給模型，只留 bash 為核心的最小內建集；需要專用工具時以參數開啟。裁決依據：coordinator 2026-12-05 沙盒實測（部署 8a95f74，同一任務各 2 次）——只用 bash 平均 81 秒、只用專用工具平均 125 秒，差距主因是模型往返次數，bash 可把多步合成一個指令。

**決策地位**：這是使用者裁決的 Claude Code 對齊例外（CC 預設提供專用工具）。本 REQ 註明此例外；PM 登錄時註明 Source=user、裁決已核准，不需重問。與 CC-AGENTLOOP（REQ-202）方向不同處，**以本裁決為準**：預設 bash-only；REQ-202 其餘項目（迴圈控制、session 身分、畫面呈現、system prompt 工作指引）照常。

**參數沿用 Claude Code `--tools`（使用者 2026-12-06 裁決，handoff 末段）**：名稱、語意、`""`／`"default"`／名單寫法與 CC 一致，**不另創參數**；ommd 與 CC 的唯一差異是**預設值**。

 ommd 現況（實證，2026-12-06）：
1. `--tools` 旗標**不存在**（`crates/oh-my-moda-cli/src/main.rs` 無此 arg；PARITY 檔記載 `--tools` 旗標皆不存在）。`--allowedTools`／`--disallowedTools` 亦未實作（SA-013 Redo：`--allowed-tools/--disallowed-tools` exit 2；SA-070 Pending）。
2. 互動路徑註冊 Read/Write/Edit/Bash/Fs/Glob/Grep/WebFetch＋McpTool（main.rs:2216-2225）；print 路徑僅 Read/Write/Edit/Bash（main.rs:2003-2006）；subagent 路徑同互動路徑（:1580-1589、:1609-1618）。
3. stream-json `init` 事件的 `tools` 陣列為**硬編碼** `["bash","edit","read","write"]`（main.rs:2035 附近），與實際註冊不一致。
4. `OMD_DEBUG=1` 目前只印 history 注入摘要（agent.rs:321），不印工具清單。
5. 無 `tools` settings 鍵（`settings.rs` 無任何 `tools` 相關欄位）。

CC 行為（`claude --help`，Claude Code 2.1.337，coordinator 2026-12-06 查得）：
- `--tools <tools...>`：「Built-in tools to make available: `""` for none, `"default"` for the default set, or tool names (e.g. `"Bash,Edit,Read"`)」——直接決定送給模型的內建工具組。
- `--disallowedTools <tools...>`（及 settings `permissions.deny`）：拒絕指定工具（如 `Edit`、`Bash(git *)`）。
- `--allowedTools`：只免核准，不移除工具。

# 使用者故事

作為派工給 ommd 的使用者／lead，我希望預設啟動的 ommd 只把 bash（與非重疊的內建工具）交給模型，讓它在單指令內完成多步操作以壓低往返次數與總耗時；需要專用工具時一個參數（`--tools default`）即切回完整工具組，行為與現行版一致。

# 功能需求 (FR)

- **FR-204-01（`--tools` 旗標，CC 語意）**：新增 `--tools <tools...>`（別名 `--tools=a,b` 與空白分隔皆可，clap value_delimiter 支援 `,` 與空白）。語意（與 CC 一致）：
  - `--tools ""`：不註冊任何內建工具（agent/subagent、memory、MCP 不受影響，見 FR-204-04）；
  - `--tools default`：註冊 ommd 的**完整**內建集（Bash/Read/Write/Edit/Fs/Glob/Grep/WebFetch）——等同今版行為；
  - `--tools "Bash,Read"`：僅註冊列名集合（名稱比對大小寫不敏感，對齊現有 tool name 字串 `bash|read|write|edit|fs|glob|grep|webfetch`）；
  - 未知工具名：**fail-closed**——stderr 列出有效名稱並 exit 2（不靜默忽略）。
- **FR-204-02（ommd 預設值）**：未給 `--tools` 且 settings 無 `tools` 鍵時，預設註冊集合＝`bash` ＋ 非重疊內建工具（見 FR-204-03）；**不含**任何專用檔案/搜尋/網頁工具。此為與 CC 的唯一刻意差異，`--help` 與文件須明示（見 FR-204-08）。
- **FR-204-03（預設停用清單，Lead 已核定 2026-12-06）**：下列內建工具預設**不**註冊，逐項理由（與 bash 功能重疊）：
  - `read`（bash cat/sed -n）；`write`（bash cat >／heredoc）；`edit`（bash sed -i/perl -0pi）；`fs`（read/write/list 三合一，完全重疊）；`glob`（bash find/compgen/ls）；`grep`（bash grep/rg）；`webfetch`（bash curl／wget；且 ommd 無 domain 權限規則配套，預設關閉較安全）。
  預設**保留**：`bash`（核心）、`Agent`/`create_subagent`/`get_subagent`/`list_subagents`/`terminate_subagent`/`sendmessage`（子代理編排，無 bash 等價物）、`memory`（ommd 專屬 memory 儲存，無 bash 等價物）、MCP 工具（外部伺服器，無 bash 等價物；受 `--strict-mcp-config`／`--restricted` 既有語意管轄）。
  新增的未來內建工具預設啟用，除非另立 REQ 或 lead 裁決納入停用清單（隨 REQ 更新本清單）。
- **FR-204-04（settings 鍵與覆寫序）**：settings（user/project/local 依現行合併規則）新增 `tools` 鍵：字串（`""`／`"default"`／`"Bash,Read"`）或字串陣列。優先序：`--tools` CLI ＞ settings `tools` ＞ ommd 內建預設（FR-204-02）。空字串 `""` 與 CLI 同義（無內建工具）。
- **FR-204-05（兩種模式一致）**：`-p` 與互動模式使用同一註冊路徑（與 REQ-202 FR-202-01 的 `register_default_tools()` 單一函式合流實作），預設集合、`--tools` 解析、錯誤行為完全一致。
- **FR-204-06（system prompt 不得提及停用工具）**：base system prompt（REQ-202 FR-202-02）改為**依實際註冊工具生成**：未註冊的工具不得出現在 prompt 中（含「優先用 Read 而非 cat」類指引）；預設模式下 prompt 改為 bash-first 工作流（先探索→計畫→小步修改→驗證→回報證據）。`--tools default` 時才含專用工具優先段落。`--append-system-prompt` 內容不受此限（使用者自負），但 help 需註明。
- **FR-204-07（停用工具被呼叫的錯誤）**：模型呼叫未註冊的工具名時，tool_result 回傳明確錯誤，例：`tool 'read' is not available in this session (built-in tools disabled by default; restart with --tools default or --tools "Bash,read" to enable)`。迴圈不終止、允許模型自行改用 bash 重試；不得 panic、不得靜默吞掉。
- **FR-204-08（可觀測性）**：`OMD_DEBUG=1` 時 stderr 於啟動時印出實際送出模型的 tools 名稱清單（與 history 注入摘要並列）；stream-json `init` 事件的 `tools` 陣列改為**實際註冊清單**（修掉 main.rs:2035 硬編碼）。`--help` 對 `--tools` 的說明明示 ommd 預設與 CC 不同及開法。
- **FR-204-09（與 REQ-013／REQ-070 的關係與優先序）**：三者正交、依序生效——① `--tools`＝工具**存在性**（決定送給模型的定義與可呼叫性，本 REQ）；② `--disallowedTools`／`permissions.deny`＝**存在的工具被禁止/需審批**（可帶 matcher，如 `Bash(git *)`）；③ `--allowedTools`＝**免審批**（不移除工具、不改變存在性）。`--tools` 未註冊的工具，`--allowedTools` 無法復活（allow 只作用於已註冊工具）；`--disallowedTools` 可再縮減 `--tools` 的結果。REQ-013／REQ-070 現況皆未實作（SA-013 Redo、SA-070 Pending）；本 REQ **不依賴**其實作，亦不修復它們；REQ-013／070 落地時依本優先序併入。
- **FR-204-10（文件與 README 總表）**：REQ-202（FR-202-01/02 預設行為）同步修訂（見本文「對 REQ-202 的修訂」）；docs/usage.md 或等效文件補 `--tools` 範例；README 總表新增本 REQ 列。

# 對 REQ-202 的修訂（同步修改 REQ-202 文件）

1. **FR-202-01 修訂**：print 路徑與互動路徑一致性要求**保留**（本 REQ FR-204-05 同向）；唯「預設註冊 Read/Write/Edit/Bash/Fs/Glob/Grep/WebFetch＋McpTool」改為「預設註冊集合＝REQ-204 FR-204-02 之最小集；完整集須 `--tools default`」。單一註冊函式要求不變並由本 REQ 落實。
2. **FR-202-02 修訂**：base system prompt 之工具指引改為**依實際註冊工具生成**——預設（無專用工具）時輸出 bash-first 工作流；`--tools default` 時才輸出專用工具優先段落。(a)–(e) 的工作流骨架（探索→計畫→小步→驗證→回報）不變。
3. REQ-202 其餘 FR/OQ 不變；FR-202-02 相關 OQ-5（英文 base prompt）不受影響。

# 非功能需求

- NFR-204-01：預設啟動的 binary 行為變更屬**使用者裁決之破壞性變更**：`--version` 不變；於 help 明示；changelog 由 platform 於部署時記錄（本 REQ 不代寫）。
- NFR-204-02：`--tools` 解析錯誤（未知工具名、衝突值）必須在第一次模型呼叫前失敗（exit 2），不得帶錯誤集合啟動。
- NFR-204-03：token 成本：預設模式下不送出專用工具 schema（可量測：stream-json init `tools` 長度 ≤ 最小集數量）。
- NFR-204-04：不新增外部依賴；不更動 MCP／agent 註冊路徑。
- NFR-204-05：`cargo test --workspace` 全綠；新增測試：預設註冊集合、`--tools ""`、`--tools default`、名單子集、未知名 exit 2、settings 覆寫/CLI 覆寫 settings、stream-json init `tools` 與實際一致、停用工具被呼叫的錯誤訊息、預設 system prompt 不含 `Read`／`Grep` 等字樣。

# 非目標

- 不實作 `--allowedTools`／`--disallowedTools`／`permissions.deny`（REQ-013／070；本 REQ 僅定義優先序）。
- 不改變 permission gate、permission mode、plan mode（REQ-203）行為；停用的是「工具是否存在」，不是「呼叫是否被允許」。
- 不引入 CC 的 `--permission-mode`（REQ-002 範圍）。
- 不移除任何工具的實作程式碼（只控制註冊與曝露）。
- 不處理 `multi_tool_parallel` 之類不存在工具的模型幻覺本身（屬 REQ-202 面向 1）。

# 驗收條件（可測試）

- AC-204-01：預設 `ommd -p "列出你可用的工具" --output-format stream-json` → init 事件 `tools` **不含** `read|write|edit|fs|glob|grep|webfetch`，含 `bash`；OMD_DEBUG=1 stderr 印出相同清單。
- AC-204-02：`--tools default` → init `tools` 含上述全部八種內建＋bash；行為與本次變更前一致（Read/Edit 可用）。
- AC-204-03：`--tools ""` → 無任何內建工具；模型回答「無可用工具」或僅能依賴 MCP；程式不崩潰。
- AC-204-04：`--tools "Bash,Read"` → 僅 bash+read（＋agent/memory 等非重疊內建）；`--settings` 設 `tools: ["Read"]` 且 CLI 未給 `--tools` → 僅 read；CLI `--tools "Bash"` 覆寫 settings `tools:["Read"]` → 僅 bash。
- AC-204-05：`--tools "bogus"` → stderr 列出有效名稱、exit 2、無模型呼叫。
- AC-204-06：預設模式完成同一讀改搜任務（如：找出 X 檔中 Y 行並改 Z）——bash 全程完成、檔案確實修改（git diff 可見）；`--tools default` 下同任務完成且至少觸發一次專用工具呼叫（stream-json 可證）。
- AC-204-07：預設模式下模型若輸出 `read` 工具呼叫 → 收到 FR-204-07 明確錯誤、迴圈繼續、最終以 bash 完成（不 panic、不靜默）。
- AC-204-08：預設模式的 base system prompt 不含 `Read`／`Edit`／`Grep`／`Glob` 等專用工具指引（以 OMD_DEBUG 或單元測試斷言）；`--tools default` 時含。
- AC-204-09：互動模式與 `-p` 預設行為一致（同一清單）。
- AC-204-10：`cargo test --workspace` 全綠（新增上述單元／整合測試）。

# 開放問題

- **OQ-1【Lead 已裁決 2026-12-06】** FR-204-03 清單照案核准：停用 `read`／`write`／`edit`／`fs`／`glob`／`grep`／`webfetch`；保留 `bash`、Agent／subagent 家族（create_subagent/get_subagent/list_subagents/terminate_subagent/sendmessage）、`memory`、MCP 工具。**webfetch 一併停用獲同意**——ommd 無 domain 權限規則配套，預設開啟風險大於便利；`bash curl`/`wget` 可替代；使用者要用時 `--tools webfetch` 或 `--tools default` 開啟。
- **OQ-2【Lead 已裁決 2026-12-06】** settings 鍵採 top-level `tools`（與 CLI 同名、與 CC settings 風格一致；`permissions.*` 保留給權限語義，混用 `permissions.tools` 會誤導）。settings 形狀：字串（`""`／`"default"`／`"Bash,Read"`）或字串陣列；優先序 CLI `--tools` ＞ settings `tools` ＞ 內建預設（FR-204-04 維持）。
- **OQ-3【Lead 已裁決 2026-12-06】** 未知工具名 fail-closed（exit 2）獲同意——靜默忽略會讓使用者誤以為工具限制生效（呈現層安全行為不可 fail-open）；stderr 列有效工具名即足夠自救；與 clap 既有錯誤風格一致。
- **OQ-4【Lead 已裁決 2026-12-06】** 未來新增內建工具**預設啟用**，除非該工具所屬 REQ 或另案明示列入停用清單（並同步更新 FR-204-03）。理由：CC 對齊為預設、本裁決例外僅限本批七項不擴大；新工具靜默停用會造成「工具消失」的隱性除錯成本。若未來某新工具與 bash 高度重疊，由該 REQ 個案裁決停用，不改本預設。
- **OQ-5【PM】** 排程：建議與 REQ-202（SA-202）同批或緊接其後（同改 main.rs 註冊點與 base prompt 生成）；REQ-202 的 FR-202-01/02 依本 REQ 修訂生效。
- **OQ-6【PM】** 是否需在 README 總表標註「使用者裁決之 CC 對齊例外」（本 REQ 已標明；README 列摘要照實寫）。

# 相依

- REQ-202（agent loop；本 REQ 修訂其 FR-202-01/02）、REQ-013（--allowed/disallowed-tools，未實作）、REQ-070（allowed tools，未實作）、REQ-008（system prompt 疊加語意，不受影響）、REQ-195（未來 task 工具，預設狀態見 OQ-4）、REQ-200（呈現層不受影響）、REQ-203（plan mode 的唯讀探索在預設模式下經 bash 進行，語義相容）
- 程式錨點：`main.rs:2003-2006`（print 註冊）、`:2216-2225`（互動註冊）、`:1580-1589／:1609-1618`（subagent 路徑）、`:2035`（stream-json init 硬編碼 tools）、`crates/oh-my-moda-agent/src/agent.rs`（system prompt 組裝與 OMD_DEBUG）、`crates/oh-my-moda-config/src/settings.rs`（新增 `tools` 鍵）、`tool/*.rs`（name() 字串）
- 來源：handoff/BUILTIN-TOOLS-OFF-sa-pm-lead.md（使用者 2026-12-06 裁決全文與 coordinator 實測）；CC `--tools` 語意（`claude --help`，Claude Code 2.1.337，coordinator 2026-12-06 查得）

# 建議里程碑

M2（與 REQ-202／SA-202 同批；實作由 lead 派 moda swe；swe-ommd 不得承接）。實際排程由 PM 決定。

# 變更紀錄

- 2026-12-06：初版。依使用者 2026-12-06 裁決（專用工具預設停用；沿用 CC `--tools` 語意與名稱，ommd 僅改預設值）與 lead 指示（REQ-202 衝突須明文修訂；停用清單提案待 lead 核定；OMD_DEBUG 與 stream-json init 須反映實際註冊集合）。
- 2026-12-06：落地 Lead 裁決（handoff/REQ-204-203-lead-rulings.md）：OQ-1～OQ-4 全數裁決（清單照案核准、top-level `tools`、fail-closed exit 2、新工具預設啟用）。OQ-5／OQ-6 已裁決。FR-204-03 標題改為已核定。
