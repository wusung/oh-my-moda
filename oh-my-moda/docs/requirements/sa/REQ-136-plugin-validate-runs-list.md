# 功能說明
Claude Code 2.1.333 起，`claude plugin validate` 的輸出包含一個 `Runs` 清單，列出外掛或市集（marketplace）自己的檔案中所點名（name）的 commands 與 servers。本 REQ 規範 ommd `plugin validate` 對應的 `Runs` 清單輸出。

# Claude Code 行為（來源）
Claude Code 2.1.333（2026-11-30）changelog，Added 節，逐字原文：

> Added a
> `Runs`
> list to
> `claude plugin validate`
> for the commands and servers that a plugin’s or marketplace’s own files name

【來源: https://code.claude.com/docs/en/changelog（2.1.333, 2026-11-30）】

補充脈絡（不改寫來源語意）：
- 來源只明示：validate 新增一個名為 `Runs` 的清單；內容是「外掛／市集自己的檔案所點名的 commands 與 servers」。
- 來源未說明：清單格式（人類可讀／`--json`）、「own files」的涵蓋範圍、commands 與 servers 各自的指涉（slash commands？hook 命令？MCP servers 的名稱？）、排序與去重、退出碼是否受影響、marketplace 驗證時是逐外掛分組還是合併輸出、是否標示來源檔案。這些列為開放問題，不自行發明。
- 本 REQ 不涵蓋同版 2.1.333 的 `/plugin` Built-in tab（另一條獨立條目，未涵蓋，留待後續）。

# 使用者故事
作為要發佈或審核外掛的作者／審查者，我希望 `ommd plugin validate` 直接列出這個外掛（或 marketplace 內各外掛）自己的檔案會觸發哪些命令、連到哪些伺服器，讓我在安裝或上架前就能盤點其執行面，而不需要自行逐檔 grep。

# 功能需求 (FR)
- FR-136-01：`ommd plugin validate <path>` 的輸出必須包含 `Runs` 區段，列出該外掛（或 marketplace 中各外掛）自己的檔案所點名的 commands 與 servers。
- FR-136-02：`Runs` 清單必須區分 commands 與 servers 兩類呈現。
- FR-136-03：`Runs` 為資訊性輸出，不得改變 validate 的退出碼與既有錯誤判定（除非開放問題另有裁決）。
- FR-136-04：當沒有任何 commands／servers 被點名時，必須明確輸出空清單（或明確的「無」），不得靜默省略該區段、也不得報錯。
- FR-136-05：檔案掃描僅限外掛／市集自身的檔案；不得執行其中內容、不得連線到任何伺服器、不得跟隨網路資源。
- FR-136-06：若 validate 提供 `--json` 輸出，`Runs` 必須以結構化欄位呈現（含類型與名稱）；欄位命名依開放問題裁決前，不得破壞既有 `--json` 消費者的解析。

# 非功能需求
- NFR-136-01：掃描為純本地檔案操作，不得引入網路請求或代碼執行。
- NFR-136-02：掃描耗時與被掃描檔案大小成線性關係；大型外掛不得明顯拖慢 validate（相對既有 validate 耗時增加不逾一個可感知的常數量級）。
- NFR-136-03：讀取失敗的單一檔案不得中止整體掃描；必須記錄為可診斷的警告並繼續。

# 驗收條件（可測試）
- AC-136-01（PM 2027-01-01 修訂）：fixture 外掛含 hook 指令、MCP 伺服器（帶 env）與一段 inline shell → hook 與 MCP 指令列在 `Provides`，env 鍵名（不含值）與 inline shell 列在 `Runs`。
- AC-136-02：fixture 外掛無任何點名 → 輸出明確的空 `Runs` 區段；退出碼依既有 validate 規則判定。
- AC-136-03（PM 2027-01-01 修訂）：對 marketplace 目錄執行 `validate` → 不出 `Provides`／`Runs`／`Hosts`，只彙整警告。
- AC-136-04：掃描過程不執行被點名的命令、不建立任何網路連線（以無副作用 fixture＋攔截驗證）。
- AC-136-05（PM 2027-01-01 修訂）：本批不做。CC 的 `validate --json` 未測，sa 實測後再定。

# 開放問題（待確認，不自行決定）
- `Runs` 的呈現格式：純文字對齊？是否附來源檔案位置？排序規則？去重規則？
- 「own files」的確切範圍：`plugin.json`、`commands/`、`skills/`、`agents/`、hooks 設定、`bin/`？是否跟隨 symlink？
- commands 指 slash commands、hook 命令，還是任一可執行檔引用？servers 是否涵蓋 stdio／HTTP／SSE／WebSocket 全部 transport？
- marketplace 驗證時 `Runs` 是逐外掛分組，還是合併成單一清單？
- 是否納入 `--json` 輸出？欄位命名與 schema？
- 與 `--strict` 的互動：Runs 區段是否可能產生 warning（例如點名了不存在的 server）？
- marketplace 中外掛的 `Runs` 是否也涵蓋其 `optionalDependencies`（REQ-135）帶入的外掛？

# 相依
- REQ-063-plugin-command.md（`plugin validate` 主體，FR-063-06／AC-063-03 的延伸）
- REQ-132-plugin-validate-ts-hooks.md、REQ-133-plugin-validate-bin-warning.md（同屬 validate 輸出擴充家族）
- REQ-135-plugin-optional-dependencies.md（optionalDependencies 帶入的外掛是否納入掃描範圍）

# 建議里程碑
M2 — 隨外掛管理面（REQ-063／REQ-131／REQ-132／REQ-133／REQ-135）同批實作。

## CC 2.1.358 實測（sa 2027-01-01；`docs/architecture/SA-140/`）

輸出順序：errors／warnings → `Provides:`（hooks 列事件、matcher、指令或網址；`mcpServers: <名> stdio <command> <args JSON>`／`http <url>`；skills、commands 名稱）→ **`Runs:`**（本例 `mcpServerEnv: m ["SECRET_X"]` 只列鍵名、`inlineShell: p:c "echo hi"`）→ `Hosts:`。
- env 值與 header 值不印出；疑似明文憑證另出 warning。
- hook 指令與 MCP 指令列在 `Provides`，不在 `Runs`（與 FR-136 對「Runs 列 commands／servers」的寫法不同）。
- 對 marketplace 目錄執行 `validate`：沒有 `Provides`／`Runs` 區段，只彙整警告。
- 未測：`../` 與外部連結、LSP、monitors、控制字元跳脫。
- **PM 裁決（2027-01-01）：照 CC 版面：`Provides`（含 hook 與 MCP 指令／網址）→ `Runs`（env 鍵名、inlineShell）→ `Hosts`；env 與 header 值不印。FR-136 中要求指令列在 `Runs` 的部分改為列在 `Provides`；ommd 目前沒有 `Provides` 時一併補上，不得只做 `Runs`。控制字元照 ommd 既有 `printable` 處理。**
