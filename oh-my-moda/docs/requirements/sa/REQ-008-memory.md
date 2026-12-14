# 功能說明
memory／AGENTS.md 功能：讓 ommd 在啟動時自動發現並載入分層的 AGENTS.md 檔作為會話指令（系統提示詞的一部分），並提供跨會話記憶（auto-memory）能力，使重要資訊可在會話之間保存與恢復。本版（2026-12-06 修訂）補齊 PM 裁決的三項範圍：(1) AGENTS.md 階層合併規格（user → project → local）；(2) 載入注入方式（注入時機／位置／各模式一致性）；(3) memory 格式對齊 Claude Code auto-memory（或明文宣告 moda 例外，需 PM 核准）。此為使用者明示要求的「不對齊 Claude Code」例外：ommd 故意讀取 AGENTS.md 而非 CLAUDE.md，理由見「使用者故事」與「開放問題」項目。

# Claude Code 行為（來源）- 對照說明
- Claude Code 依固定順序自動發現並載入 CLAUDE.md 系列檔案：user（`~/.claude/CLAUDE.md`）→ project（`<repo>/CLAUDE.md` 或 `<repo>/.claude/CLAUDE.md`）→ local（`CLAUDE.local.md` 或 `<repo>/.claude/CLAUDE.local.md`）。官方 memory 文件描述此階層；`/memory` 可檢視與編輯記憶；auto-memory 目錄為 `~/.claude/projects/<project-slug>/memory/`（索引檔 `MEMORY.md`）。【來源: code.claude.com docs（memory）＋ `claude --help`；見 PARITY-claude-code.md §8】
- ommd 故意不對齊：ommd 讀取 AGENTS.md 而非 CLAUDE.md，依使用者 2026-12-06 明示要求（「全域讀 CLAUDE.md，改為 AGENTS.md。這個不與 claude code 對齊 才是合理的。」）。此為產品原則允許的例外：需記錄理由並經 PM 核准（使用者本人已裁定，PM 記錄即可）。
- 實測（2026-12-05，本機，Claude Code 2.1.x）：於暫存目錄建立 `CLAUDE.md`（`marker-project=AAA111`）、`.claude/CLAUDE.md`（`marker-dotdir=BBB222`）、`CLAUDE.local.md`（`marker-local=CCC333`），`claude -p "List every marker-* you can see"` 回覆三者皆見（`AAA111`／`BBB222`／`CCC333`），證實三個 project 層檔案皆會載入並進入模型上下文。測試後已刪除暫存目錄與對應的 `~/.claude/projects/-tmp-cc-probe*`。
- 實測（2026-12-05，ommd 0.1.0，deployed `3c27af4`；`ommd --version` = oh-my-moda-cli 0.1.0）：
  - `HOME=/tmp/<fixture>` 建 user 層 `CLAUDE.md`（`HOME/.claude/CLAUDE.md`，marker `XYZZY-USER-444`）＋ project 層（`CLAUDE.md`、`.claude/CLAUDE.md`、`CLAUDE.local.md`，markers `XYZZY-PROJECT-111`／`XYZZY-DOTDIR-222`／`XYZZY-LOCAL-333`），執行 `ommd --print "List the magic marker strings you can see in your context. If none, reply NONE."` → 回覆 `NONE`（使用預設 HOME 重測亦為 `NONE`）。**ommd 不載入任何一層 CLAUDE.md**（與 PARITY-claude-code.md 一致）。
  - `ommd memory --project parity-redo-probe list` → 空輸出、exit 0；會建立 `~/.claude/projects/parity-redo-probe/memory/` 目錄（與 CC auto-memory 同路徑形狀），但輸出格式與 CC `MEMORY.md` 索引格式的對齊無法確認，且無自動寫入證據（測試後已 `rm -rf ~/.claude/projects/parity-redo-probe`）。

補充脈絡（不改寫來源語意）：
- 來源未說明 user 層與 project 層內容衝突時的覆寫語義（串接順序見 FR-008-06；是否有優先級標註屬未確認事項）。
- 來源未說明注入區塊是否含來源標記、是否有 token 上限與截斷策略。
- CC auto-memory 的自動寫入觸發條件（何時把什麼寫入 MEMORY.md）未公開；ommd 若主張對齊，僅需對齊「目錄結構＋索引格式＋檢視/編輯介面語義」，自動寫入觸發條件列為開放問題。
- 實測所用 `ommd --print` 過程中 stderr 有一則既有警告（`settings 檔無法解析…missing field 'deny'`，來源為 `~/.claude/settings.json`），與本 REQ 無關，不在本範圍。

# 使用者故事
作為在專案中工作的開發者，我希望 ommd 能自動載入分層的 AGENTS.md（個人偏好 → 專案規範 → 本機覆寫），不必每次啟動重述；並希望跨會話保存的重要資訊（決策、進度）在下次會話仍可見。根據使用者 2026-12-06 明示要求：「全域讀 CLAUDE.md，改為 AGENTS.md。這個不與 claude code 對齊 才是合理的。」我接受此為有理由的例外，願意為 ommd 學習一套不同的規則（讀取 AGENTS.md 而非 CLAUDE.md）。

# 功能需求 (FR)
- FR-008-01: 系統必須在會話啟動時自動尋找並載入下列檔案（存在才載入，缺檔靜默跳過）：
  1. user 層：`~/.claude/AGENTS.md`
  2. project 層：`<repo 根>/AGENTS.md` 與 `<repo 根>/.claude/AGENTS.md`（兩者皆載入）
  3. local 層：`<repo 根>/AGENTS.local.md` 與 `<repo 根>/.claude/AGENTS.local.md`（兩者皆載入）
- FR-008-02: 載入的內容必須納入系統提示（早於對話歷史、晚於身份／工具定義之後或以明確分隔區塊標示），作為模型可見的指令脈絡。
- FR-008-03: 系統必須提供跨會話記憶能力（auto-memory）：會話間可保存並恢復重要資訊；目錄結構對齊 Claude Code：`~/.claude/projects/<project-slug>/memory/`，索引檔為 `MEMORY.md`，主題內容拆分為獨立 .md 檔。若經 PM 核准改採 moda 專用格式，必須於檔案與文件中明文宣告「moda 專用格式＋理由（對標 Claude Code 的例外）」並附 PM 核准紀錄（見「moda 例外」節）。
- FR-008-04: 系統必須提供使用者檢視／編輯記憶的入口（`ommd memory` 子命令或對話內 `/memory` 語義），可列出、檢視、新增、刪除記憶項目。
- FR-008-05: AGENTS.md 缺檔不得影響啟動；讀取錯誤（權限、編碼、非 UTF-8）必須降級為警告並繼續啟動，不得中止會話、不得靜默吞掉錯誤而無任何提示。
- FR-008-06: 階層合併方式為純串接（append），不做語意層級的覆寫或去重：注入順序固定為 user 層 → project 層（先 `./AGENTS.md`，再 `./.claude/AGENTS.md`）→ local 層（先 `./AGENTS.local.md`，再 `./.claude/AGENTS.local.md`）。晚出現的內容在 prompt 中的位置較後；不宣稱「後者覆寫前者」的強制語義（模型遵循與否不作保證，僅保證順序確定）。
- FR-008-07: 注入時機：每個會話啟動時注入一次（含互動模式、`--print` 單次模式、`--resume`／`--continue` 續接）；會話進行中不重新讀取（除非未來明確支援 `/memory reload`，見開放問題）。`--print`、互動、Agent／subagent 迴圈三條路徑的注入內容必須一致。
- FR-008-08: 注入區塊必須以可分辨的標記包覆（例如 `<!-- user AGENTS.md: <絕對路徑> --> … <!-- /user AGENTS.md -->`），使除錯與除錯輸出能定位來源；不得注入檔案中不存在的內容。
- FR-008-09: `ommd memory` 的輸出格式必須與所選 memory 格式一致：若對齊 CC，則 `MEMORY.md` 為索引（每行一個指向主題檔的連結＋一行描述），主題檔為純 Markdown；`ommd memory list` 的輸出必須能由 CC 的 `/memory` 開啟編輯而不需轉換。若採 moda 例外，輸出格式由 moda 規格定義但須在文件明示。

# 階層合併（摘要）
| 層 | 路徑 | 順序 | 缺檔行為 |
|---|---|---|---|
| user | `~/.claude/AGENTS.md` | 1（最前） | 跳過 |
| project | `<root>/AGENTS.md` → `<root>/.claude/AGENTS.md` | 2、3 | 各自跳過 |
| local | `<root>/AGENTS.local.md` → `<root>/.claude/AGENTS.local.md` | 4、5 | 各自跳過 |

合併＝依序串接；無去重、無覆寫；衝突以「後者＝較晚注入」處理，語義衝突不偵測、不報錯。

# 注入方式
- 時機：會話建立時（含 `--resume`／`--continue` 續接建立新模型上下文時），對每個會話注入一次。
- 位置：system prompt 內，對話歷史之前；建議位於工具定義之後、歷史之前，以獨立區塊並以來源標記包覆（FR-008-08）。
- 一致性：`ommd --print`、互動模式、Agent／subagent 迴圈注入內容完全相同；不因模式而裁剪。
- 失敗容忍：單一層讀取失敗不影響其他層；全部失敗等同無 AGENTS.md，會話正常啟動並於診斷輸出註明。

# memory 格式對齊（二選一，需 PM 裁決）
- 方案 A（對齊 CC）：目錄 `~/.claude/projects/<slug>/memory/`；`MEMORY.md` 為索引；主題檔為獨立 `.md`；`ommd memory` 與 CC `/memory` 讀寫同一格式，兩者可交替檢視同一資料。ommd 現行 `memory` 子命令的輸出重做以符合此格式；`~/.claude/projects/<slug>/memory/` 目錄已存在（2026-12-05 實測由 `ommd memory --project <name> list` 建立），遷移成本低。
- 方案 B（moda 例外）：維持 moda 專用格式與路徑，但必須：(1) 於本 REQ 與使用者文件明文宣告「moda 專用格式，對標 Claude Code 的例外」；(2) 附設計理由（例：moda 平台欄位、憑證分離、非 CC 相容的額外メタ資料）；(3) 取得 PM 書面核准並在 backlog 註記。未經核准不得宣告例外。
- 現況（2026-12-06 實測）：`ommd memory --project parity-redo-probe list` 空輸出、exit 0；目錄結構路徑已與 CC 相同；內容格式與索引機制未對齊、無自動寫入證據。ommd 故意讀取 AGENTS.md 而非 CLAUDE.md，依使用者 2026-12-06 明示要求。

# 非功能需求
- NFR-008-01: AGENTS.md 載入不得使啟動時間增加超過 100ms（本機檔案，快取可）；`--print` 冷啟動亦適用。
- NFR-008-02: memory 讀寫不得阻塞會話主線程超過 50ms（背景寫盤或啟動時一次性載入）。
- NFR-008-03: 注入內容須原樣包含檔案內容（byte-for-byte，經 UTF-8 解碼），不得摘要、改寫或截斷（除非超過明示上限並出現警告）。
- NFR-008-04: 注入失敗不得洩漏檔案內容至 log 以外的輸出通道；錯誤訊息不得包含檔案內容本體。

# 驗收條件（可測試）
- AC-008-01: 以 fixture（user 層以 `HOME=<tmp>` 隔離；project／local 三檔含不同 marker）執行 `ommd --print "List the marker strings you can see. If none, reply NONE."` → 輸出含全部三層 marker（實測 2026-12-05 為 `NONE`，本條在修復後必須轉 PASS）。marker 應為使用者自定義的字串，例如 `MARKER-USER-XXX`、`MARKER-PROJECT-XXX`、`MARKER-LOCAL-XXX`。
- AC-008-02: 刪除全部 fixture AGENTS.md 後執行 `ommd --print "reply with exactly: PONG"` → exit 0 且輸出 `PONG`（無 AGENTS.md 不影響啟動）。
- AC-008-03: 將某一層檔案設為不可讀（chmod 000；如以 root 執行則以目錄不可執行模擬）→ ommd 仍啟動，stderr／診斷含一行該層讀取失敗的警告，其他層仍注入。
- AC-008-04: `--resume <id>` 續接後提問 marker：模型仍能回答 fixture marker（證明 resume 路徑同樣注入）。
- AC-008-05: 注入順序驗證：user／project／local 三層各含同名衝突指示（如「只回覆 U-USER」「只回答 P-PROJECT」「只回答 L-LOCAL」），以 prompt dump 或 hook 擷取實際注入字串，確認順序 user → project → local；若以模型自陳驗證，須在報告中標明「模型遵循非保證」。
- AC-008-06: memory 對齊方案裁決後，`ommd memory list` 對含 `MEMORY.md` 的 fixture 目錄輸出索引內容；方案 B 則檢查文件含「moda 專用格式」宣告與 PM 核准連結。
- AC-008-07: `ommd --print`、互動模式（`printf '...\n' | ommd`，timeout 保護）、resume 三路徑對同一 fixture 的注入內容一致（以 prompt dump 或 hook 擷取比對）。

# 開放問題（待確認，不自行決定）
- 階層衝突的強制語義：串接順序是否足夠，或需在注入標記中標示優先級（例：`priority=local`）？
- 會話中 AGENTS.md 被修改後是否重新載入（watch／mtime 檢查／僅新會話生效）？本 REQ 預設「不重載」。
- `.claude/AGENTS.md` 與 `./AGENTS.md` 同時存在時的相對順序：本 REQ 暫定先前者後後者（project 內）；如與 CC 實測不符需修正。
- auto-memory 自動寫入的觸發時機與內容篩選（CC 未公開；ommd 若實作需自行定義並標註為 ommd 擴充）。
- token 上限與截斷策略：超大 AGENTS.md 是否截斷、截斷位置與警告方式。
- 注入區塊是否要有上限（如 100KB）與對應設定鍵。
- moda 例外（方案 B）是否成立——需 PM 裁決；未裁決前預設走方案 A（對齊 CC）。
- subagent／Agent 迴圈中的 AGENTS.md 注入是否與主會話完全相同（尤其 resume 的子代理）。
- 故意不對齊 Claude Code：ommd 讀取 AGENTS.md 而非 CLAUDE.md 是否應該被視為永久特性？此為使用者 2026-12-06 明示要求的例外，需 PM 持續核准。

# 相依
- REQ-010-session-resume.md（resume 路徑的注入點一致）
- REQ-011-config-layers.md（設定層概念，與 CLAUDE.md 層級獨立但讀者易混淆，需文件交叉引用）
- PARITY-claude-code.md §8（現況實測與缺口清單）

# 建議里程碑
M1（P0 缺口：實測確認零載入；屬「預設互動／專案上下文」前置能力）— 實際排程由 PM 依 backlog 決定。

---
2026-12-05 SA-008 Redo（PM 裁決，見 handoff/PARITY-pm-followup.md）
2026-12-06 SA-008 修訂：將 CLAUDE.md 替換為 AGENTS.md，依使用者明示要求（非對齊 Claude Code 例外）。
