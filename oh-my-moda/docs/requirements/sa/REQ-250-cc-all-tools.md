# Claude Code 全部內建工具對齊需求（REQ-250）

**Task ID:** CC-ALLTOOLS
**狀態:** SA 交付（Pending，High，lead）
**來源:** 使用者 2026-12-06：「要實作所有 claude code 工具，讓 sa 去查 cc 提供了哪些，讓 lead/pm 去處理」；backlog CC-ALLTOOLS 列（Pending/High）
**裁決:** REQ-204——工具齊全且行為對齊，非預設啟用（受 `--tools`／settings `tools` 管轄）；swe 日常必需六件套（Read／Edit／Write／Grep／Glob／Bash 行為對齊）優先拆列。
**相關檔:** docs/requirements/sa/REQ-001-builtin-tools.md、REQ-013-tool-allowlist.md、REQ-016-tools.md、REQ-070-allowed-tools.md、handoff/TOOLS-PARITY-gaps-sa-pm-lead.md

---

## 1. 盤點來源與註記

Claude Code 官方文件工具參考頁（WebFetch 嘗試 `https://platform.claude.com/docs/claude-code/reference/tools` 回 404，未能線上擷取；官方文件須認證）。下列內建工具清單與參數 schema 以 **Claude Code 工具定義（自身內建工具）** 與 **公開文件常見內容** 為整理；若與上線官方文件不符，請 PM/Lead 校正後由 SA 更新本 REQ。MCP 伺服器工具與外掛（plugin）工具不在本盤點範圍。

---

## 2. Claude Code 全部內建工具總表

| # | 工具名稱 | 用途 | 參數 schema（名稱／型別／必填／預設） | 權限分類 | `--tools` 歸屬 | 平台限制 | ommd 現況 | 狀態 |
|---|---------|------|--------------------------------------|----------|----------------|----------|-----------|------|
| 1 | Read | 讀取檔案內容，支援分頁 | `file_path` (string, required)；`offset` (number, optional)；`limit` (number, optional) | fs:read | 是（預設停用，REQ-204） | 無 | 已實作，但缺 offset/limit/pages（TOOLS-PARITY #1） | 缺口 |
| 2 | Write | 寫入或建立檔案 | `file_path` (string, required)；`content` (string, required) | fs:write | 是（預設停用，REQ-204） | 無 | 已實作，但缺 read-before-overwrite（TOOLS-PARITY #3） | 缺口 |
| 3 | Edit | 編輯現有檔案（str_replace） | `file_path` (string, required)；`old_string` (string, required)；`new_string` (string, required)；`replace_all` (boolean, optional, default false) | fs:write | 是（預設停用，REQ-204） | 無 | 已實作，但缺 replace_all 及 read-before-edit（TOOLS-PARITY #2） | 缺口 |
| 4 | Bash | 執行系統指令 | `command` (string, required)；`description` (string, optional)；`timeout` (number, optional)；`restart` (boolean, optional) | shell:exec（子權限 read/write/exec/network） | 是（預設保留，REQ-204 FR-204-03） | 無（部分 shell 內建命令行為隨平台差異；PowerShell 只在 Windows） | 已實作，但缺 timeout/run_in_background/description（TOOLS-PARITY #4） | 缺口 |
| 5 | Glob | 檔案路徑匹配搜尋 | `pattern` (string, required)；`path` (string, optional) | fs:read | 是（預設停用，REQ-204） | 無 | 已實作，但缺 path 與 100 筆上限（TOOLS-PARITY #5；`sort`／`limit`／gitignore 經實測 CC 沒有） | 缺口 |
| 6 | Grep | 檔案內容搜尋 | `pattern` (string, required)；`path` (string, optional)；`glob` (string, optional)；`type` (string, optional)；`-A`／`-B`／`-C`／`context` (number, optional)；`-n`／`-i`／`-o` (boolean, optional)；`head_limit` (number, optional)；`offset` (number, optional)；`multiline` (boolean, optional)；`output_mode` (string, optional) | fs:read | 是（預設停用，REQ-204） | 無 | 已實作，但缺幾乎所有旗標且未顯示行號（TOOLS-PARITY #6） | 缺口 |
| 7 | WebFetch | 從網路擷取網頁內容 | `url` (string, required)；`prompt` (string, optional) | network | 是（預設停用，REQ-204 OQ-1） | 無 | 已實作，但 -p 模式未註冊，互動模式缺 prompt／快取／網域允封列（TOOLS-PARITY #7） | 缺口 |
| 8 | TodoWrite | 任務追蹤（建立／更新待辦清單） | `todos` (array, required) of `{content, status, priority}` | none | 是（預設停用，REQ-204） | 無 | 未實作（Agent tool 為 placeholder，TOOLS-PARITY #8） | 缺口 |
| 9 | NotebookEdit | 編輯 Jupyter Notebook 儲存格 | `notebook_path` (string, required)；cell 操作參數（依官方定義） | fs:write | 是（預設停用，REQ-204） | 無 | 未實作（TOOLS-PARITY #9） | 缺口 |

**註記：**
- `multi_tool_parallel` 為模型幻覺，實際不存在（TOOLS-PARITY #10），不列為工具。
- ommd 已實作但行為不一致的工具（Read/Write/Edit/Bash/Glob/Grep/WebFetch）列為「缺口」，需補齊參數與行使對齊。
- TodoWrite、NotebookEdit 為 ommd 完全缺少，需新增實作。
- 受 `--tools` 管轄：全部內建工具均由 `--tools` 決定是否送給模型；預設值依 REQ-204 FR-204-02/03（bash 保留、其餘專用工具預設停用）。

---

## 3. 對照既有 REQ 與 TOOLS-PARITY 實測缺口

### 3.1 既有 REQ 對照
- **REQ-001-builtin-tools.md**：已列 Read/Write/Edit/Bash/Glob/Grep/WebFetch，但僅描述基本用途，無參數 schema、無權限分類、無 `--tools` 歸屬、無平台限制，且未列 TodoWrite／NotebookEdit。
- **REQ-013-tool-allowlist.md** (`--allowed-tools`/`--disallowed-tools`)：未實作（SA-013 Redo）。與本 REQ 正交：`--tools` 決定工具存在性，`--disallowedTools`/`permissions.deny` 再縮減，`--allowedTools` 僅免審批（見 REQ-204 FR-204-09）。
- **REQ-016-tools.md** (`--tools` 旗標)：未實作（main.rs 無此 arg）。本 REQ 依賴 REQ-016 落實 `--tools` 解析；本 REQ 僅定義工具清單與行為對齊，不重複實作旗標。
- **REQ-070-allowed-tools.md**：未實作（SA-070 Pending），與 REQ-013 重複。

### 3.2 TOOLS-PARITY 實測缺口（handoff/TOOLS-PARITY-gaps-sa-pm-lead.md，2026-12-06）
1. Read 缺少 offset/limit/Pages 支援（高優先）。
2. Edit 缺少 replace_all 旗標，且未執行 read-before-edit 安全檢查（高優先）。
3. Write 未執行 read-before-overwrite 檢查（中優先）。
4. Bash 缺少 timeout、run_in_background、description 參數，timeout 僅由環境變數控制（中優先）。
5. Glob 缺少 path 參數、依 mtime 排序與 100 筆上限（中優先；CC 無 sort／limit 參數、不遵照 gitignore）。
6. Grep 缺少幾乎所有旗標（-A/-B/-C/-i/--glob/--type/output_mode/head_limit/offset/multiline），且未顯示行號（高優先）。
7. WebFetch 在 -p 模式下未註冊，互動模式下缺少 prompt、快取、網域允封列等功能（中優先）。
8. Agent tool 僅為 placeholder，不會實際產生子代理（高優先）。
9. 完全缺少 TodoWrite、NotebookEdit（及 WebSearch、AskUserQuestion、Skill、ToolSearch、PlanMode、Cron*、LSP、Monitor、Workflow 等，低至中優先視需求而定）。本 REQ 僅涵蓋 **Claude Code 內建工具** 即 Read/Write/Edit/Bash/Glob/Grep/WebFetch/TodoWrite/NotebookEdit；上述非內建工具（WebSearch 等）歸各自 REQ（REQ-140 跨會話訊息、REQ-151 Skill 背景執行、REQ-088 loop/Cron 等）。

---

## 4. 依 REQ-204 裁決：非預設啟用

- 工具齊全且行與 Claude Code 對齊，但**非預設啟用**，受 `--tools`／settings `tools` 管轄。
- 預設註冊集合＝`bash` ＋ 非重疊內建工具（Agent/subagent 家族、memory、MCP 工具）；**不含** Read/Write/Edit/Glob/Grep/WebFetch 等專用檔案/搜尋/網頁工具（REQ-204 FR-204-03）。
- 需使用專用工具時以 `--tools default` 或 `--tools "Bash,Read"` 等開啟。
- `--tools ""` ＝不註冊任何內建工具；未知工具名 fail-closed（exit 2，stderr 列出有效名稱）。
- settings 鍵 `tools`（字串或字串陣列），優先序：CLI `--tools` ＞ settings `tools` ＞ ommd 內建預設。
- 互動模式與 `-p` 預設行為一致；stream-json `init` 事件的 `tools` 陣列須反映實際註冊清單（修掉硬編碼）。
- 停用工具被呼叫時回傳明確錯誤，迴圈不終止、不 panic、不靜默吞掉。

---

## 5. 每缺口功能需求 (FR) 與驗收條件 (AC)

### 5.1 Read — 分頁讀取（對齊 TOOLS-PARITY #1）

**FR-250-01-01**：Read 支援 `offset` 與 `limit` 參數，分頁讀取檔案；`offset` 為從 1 起算的起始行號，預設 1（從第一行開始）；`limit` 為行數，未給則讀至檔尾。輸出上限依 REQ-294 FR-294-06。
**FR-250-01-02**：Read 錯誤處理：檔案不存在、路徑不對、權限不足時回傳明確錯誤，不 panic。
**FR-250-01-03**：Read 行為與 Claude Code 一致：回傳內文連同行號，超大檔案不得靜默截斷導致模型誤判。

**AC-250-01-01**：`Read(file_path, offset=5, limit=10)` 回傳第 5～14 行，且每行標示實際行號。
**AC-250-01-02**：讀取不存在檔案 → 明確錯誤訊息，程式不崩潰。
**AC-250-01-03**：`--tools ""` 下 Read 不在模型可用工具清單（stream-json init `tools` 不含 read）；`--tools Read` 下含 read。

### 5.2 Write — 寫入前讀取檢查（對齊 TOOLS-PARITY #3）

**FR-250-02-01**（D-338）：Write 覆寫既有檔案前，本會話須讀過該檔（規則同 FR-250-03-04）；不符時回錯誤、檔案不變。建立新檔不受限。Jupyter notebook 與只讀到 `PARTIAL view` 的檔案，任何模型都須先完整讀取。
**FR-250-02-02**：Write 支援建立新檔與覆寫既有檔；父目錄不存在時自動建立（照 CC 2.1.358 實測）。
**FR-250-02-03**：Write 行為與 Claude Code 一致：內容原樣寫入，不自動轉換編碼（UTF-8 預設）。

**AC-250-02-01**：覆寫本會話沒讀過的既有檔案（依 FR-250-03-04 須先讀的模型）→ 錯誤、內容不變。對照：先 `Read` 再寫 → 成功。
**AC-250-02-02**：寫入新檔成功，`cat` 內容與寫入一致。
**AC-250-02-03**：父目錄不存在（`a/b/c.txt`）→ 建立目錄與檔案、回成功。

### 5.3 Edit — replace_all 與 read-before-edit（對齊 TOOLS-PARITY #2）

**FR-250-03-01**：Edit 支援 `replace_all` 旗標（預設 false），true 時替換所有符合 `old_string` 的出現。
**FR-250-03-02**：Edit 執行前執行 read-before-edit 安全檢查：`old_string` 必須在目前檔案內容中存在且唯一（replace_all=false 時），否則回傳錯誤，不誤寫。
**FR-250-03-03**：Edit 錯誤處理：`old_string` 不存在、出現多次（replace_all=false）、檔案不存在 → 明確錯誤，不 panic。
**FR-250-03-04**（D-338，先讀後改；https://code.claude.com/docs/en/tools-reference 「Edit tool behavior」「Write tool behavior」，2026-12-31 讀取，未實測）：
- 本會話讀過才能修改既有檔案；被 `PARTIAL view` 截斷的讀取不算。以 `cat`、`nl`、`bat`、`batcat`、`head`、`tail`、`sed -n 'X,Yp'`、`grep`、`egrep`、`fgrep`、`rg` 對單一檔案（無管線、重導向）且印出檔案內容，視同讀過。
- Claude Opus 4.6、Haiku 4.5 與更舊的模型一律要求。較新的 Claude 模型在「讀該檔不會跳權限詢問且有 `Read` 工具」時，可直接改未讀過的檔案。非 Claude 模型一律要求（ommd 自訂，見 OQ-D338）。
- 讀過後磁碟上又改變：`old_string` 在目前內容精確且唯一、讀檔不需詢問時仍可改，結果註明檔案另有變更；否則須重讀。
- 壓縮後重新計算（REQ-310 FR-310-18）。
- ommd 現況：main 的 `edit`、`write` 沒有這項檢查。

**AC-250-03-01**：`replace_all=false` 且 `old_string` 唯一時，替換成功且 `git diff` 只包含該處變更。
**AC-250-03-02**：`replace_all=true` 時，所有出現皆被替換。
**AC-250-03-03**：`old_string` 不存在 → 明確錯誤，檔案內容不變。
**AC-250-03-04**（D-338）：模型直接 `Edit` 沒讀過的既有檔案（須先讀的模型）→ 錯誤、內容不變。對照：先 `Read`，或先以 Bash `cat <檔>` 看過 → 成功；`cat <檔> | head` → 仍是錯誤。
**OQ-D338（PM）**：非 Claude 模型是否一律要求先讀？建議要求：官方只放寬「較新」的 Claude 模型，其他模型沒有依據。**PM 裁決（2026-12-31）：** 照建議，非 Claude 模型一律要求先讀。
**D-338 補充裁決（PM 2026-12-31）：** (1) `cat a && cat b` 算讀過兩檔（仍不含管線與重導向）。(2) 超過讀取上限的大檔，給明確 `offset`／`limit` 的讀取算完整，`NotebookEdit` 同。(3) Sonnet 4.x 與 `moda-*` 別名要求先讀。(4) `@檔案` 附帶的內容算讀過，與 CC 一致（PM 2026-12-31 依 sa 實測 105ad9db5 重裁）；內容被截斷時依 (2) 的完整性標準。自動載入的指示檔不算讀過。驗收：`@t.txt` 後直接 `Edit` 成功；`CLAUDE.md` 自動載入後直接 `Edit` 被拒。
  - 查證（sa，CC 2.1.358、claude-sonnet-4-5、`-p`，`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/revise-d/out/read.txt`）：`CLAUDE.md` 自動載入後直接 `Edit`／`Write` 被拒（`File has not been read yet`），與裁決一致。**`@t.txt` 後直接 `Edit`、`Write` 成功，與第 (4) 點「`@檔案` 不算讀過」不同，已重裁，見上一段第 (4) 點。** 互動模式與其他模型未測。

#### 5.3.1 權限詢問停留期間目標改變（SA-440；CC 2.1.358 實測）

證據：`docs/architecture/SA-440/`。主對話與背景子代理結果相同。CC **核准後重新檢查**，但不重新詢問、畫面不更新。

| 詢問中發生 | `Edit` | `Write`（已讀過的既有檔） | `Write`（原本不存在的新檔） |
|---|---|---|---|
| 無改變 | 成功 | 成功 | 成功 |
| 內容改變，`old_string` 仍唯一 | **套用到新內容**，結果附 `note: the file had been modified on disk since you last read it…` | 錯誤 `File content has changed since it was last read…`，不寫 | — |
| 內容改變，`old_string` 消失 | 同上錯誤，不寫 | 同上 | — |
| 檔案被刪 | `String not found in file. Failed to apply edit.` | **重建並寫入**（`File created successfully`） | — |
| 別人先建立了同名檔 | — | — | **覆寫，不報錯** |
| 換成 symlink（指向工作目錄內或外） | `Refusing to write <路徑>: its parent-directory symlink resolution changed after permission was checked.` | 同左 | 同左 |

- FR-250-03-10：核准後、寫入前重新讀取目標。`Write` 目標是已讀過的檔案且內容已變 → 上表錯誤、不寫；`Edit` 依當下內容比對，`old_string` 仍唯一時套用並在結果附 `note`。
- FR-250-03-11：詢問時與寫入時的 symlink 解析結果不同（含原本是一般檔或不存在、現在是連結）→ 拒絕寫入，連結目標不變。
- FR-250-03-12：檔案被刪時 `Write` 重建、`Edit` 回錯；新檔 `Write` 遇到詢問期間新建的同名檔照 CC 覆寫。
- AC-250-03-10：詢問停留時從外部改檔再核准 `Write` → 錯誤、外部內容保留。對照：不改 → 寫入。`Edit` 改到別行 → 成功、兩處改動都在、結果含 `note`。
- AC-250-03-11：詢問停留時把目標換成指向專案外檔案的連結再核准 → 拒絕、專案外檔案不變。對照：不換 → 寫入。
- AC-250-03-12：刪檔後核准 → `Write` 建立、`Edit` 回錯。
- **PM 裁決（2027-01-01，SA-440）：** (1) 詢問期間目標被換成 hard link（連結數大於 1 且不是詢問時的同一檔）→ 拒絕寫入。ommd 自訂、CC 未測；理由：安全，效果等同換成指向專案外的連結。(2) `NotebookEdit` 在內容變更時比照 `Write` 拒絕。(3) `Edit` 的 `replace_all` 套用到新內容時，結果附 `note`。
- AC-250-03-13：詢問停留時把目標換成專案外檔案的 hard link 再核准 → 拒絕、專案外檔案不變。對照：詢問前就是 hard link → 寫入。
- ommd 現況（讀碼，未實跑）：`loop_/file_gate.rs:83` `check_before_run` 只重驗 deny 與 worktree 隔離；`tool/write.rs:63`、`tool/edit.rs:72` 直接 `fs::write`（跟隨連結、不比對詢問前內容）；路徑只做文字正規化（`tool/file_access.rs:65`）。先讀後改（D-338）尚未實作，FR-250-03-10 的內容比對需要它的讀取紀錄。
- 風險（待 PM 知悉）：新檔被覆寫與 `Edit` 套用到未顯示過的內容是 CC 現行行為；要更嚴屬 ommd 自訂。
- 未測：`NotebookEdit`、`Edit` 改變後 `old_string` 變成多處、父目錄（非檔案本身）換成連結。

### 5.4 Bash — timeout／run_in_background／description（對齊 TOOLS-PARITY #4）

**FR-250-04-01**：Bash 的 `timeout` 單位為**毫秒**（照 CC）：前景預設 120000、上限 600000；`BASH_DEFAULT_TIMEOUT_MS`、`BASH_MAX_TIMEOUT_MS` 可改，超過上限的值壓到上限、不報錯。前景到時**移入背景**並回報 `Command did not complete within its <n>s timeout and was moved to the background (ID: …)`；`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` 時改為終止（`Exit code 143`、`Command timed out after <n>s`）。`run_in_background: true` 時 `timeout` 是背景執行上限；預設與最大值依 REQ-191 FR-191-04（PM 2027-01-01：實測的 600000 是純文字 `-p` 的預設，兩份不衝突）。
**FR-250-04-02**：Bash 支援 `run_in_background` 參數，長執行指令不阻塞會話。
**FR-250-04-03**：Bash 支援 `description` 參數，供日誌與顯示用。
**FR-250-04-04**：Bash 權限分類為 shell:exec，子權限 read/write/exec/network 依 `--disallowedTools`／`permissions.deny` matcher（如 `Bash(git *)`）再縮減（見 REQ-204 FR-204-09；REQ-013／070 未實作時不阻塞本 REQ）。

**AC-250-04-01**：停用背景任務時 `timeout=5000` 執行超長指令 → 5 秒後終止、回逾時錯誤，會話繼續；`timeout=5` → `after 5ms`。對照：未停用時到時移入背景、指令跑完。
**AC-250-04-02**：`run_in_background=true` 執行長任務 → 立即回傳，會話不阻塞。
**AC-250-04-03**：`description` 出現在執行日誌／顯示中。

### 5.5 Glob — path／sort／limit 與 gitignore（對齊 TOOLS-PARITY #5）

**FR-250-05-01**：Glob 支援 `path` 參數，指定搜尋根目錄（預設 cwd）。
**FR-250-05-02**：Glob 參數只有 `pattern`（必填）、`path`（照 CC）；**沒有** `sort`、`limit`（傳入回 `InputValidationError`）。結果固定依修改時間排序（舊的在前），最多 100 筆，超過時附 `(Showing 100 of <n> matching files; … Narrow the pattern or path to see the rest.)`。
**FR-250-05-03**：Glob 預設**不**遵照 `.gitignore`（被忽略的檔案照列；Grep 才略過）。
**FR-250-05-04**：Glob 回傳完整檔案路徑清單，與 Claude Code 行為一致。
**FR-250-05-05**：不含 `/` 的樣式在任何深度比對檔名（`*.txt` 等同 `**/*.txt`，含隱藏檔與 `.git/` 內的檔）；含目錄部分的樣式（`sub/*.txt`）只比該層。只列檔案、不列目錄。`permissions.deny` 的 `Read(…)` 命中者從結果濾掉；`path` 指向被 deny 的目錄 → `Permission to read <路徑> has been denied.`。沙箱 `filesystem.denyRead` 不影響 Glob（CC 2.1.358 實測，`docs/architecture/D-392/`；沙箱內 Bash 因 bwrap 無法建 namespace 未啟動，僅驗證設定存在時 Glob 照列）。

**AC-250-05-01**：`Glob("*.rs", path="src")` 僅回傳 src 下的 `.rs` 檔。
**AC-250-05-02**：被 `.gitignore` 忽略的檔案：`Glob` 列出；對照 `Grep` 不搜尋。
**AC-250-05-03**：150 個符合檔 → 回 100 筆與上述提示；傳 `limit` → `InputValidationError`。
**AC-250-05-04**：`a.txt`、`sub/b.txt`、目錄 `d.txt/`：`Glob("*.txt")` 列出 `a.txt`、`sub/b.txt`，不列 `d.txt/`；對照 `sub/*.txt` 只列 `sub/b.txt`。
**AC-250-05-05**：deny `Read(sub/**)` → `*.txt` 不含 `sub/`，`path=sub` 回拒絕；對照：僅設沙箱 `denyRead` → 照列。

### 5.5.1 CC 2.1.358 工具參數清單（sa 2027-01-01 實測）

證據：`docs/architecture/REQ-250/`（`cc-2.1.358.txt`、`cc-2.1.358-schema.txt`、探針）。三者皆 `additionalProperties: false`。

| 工具 | 參數（型別；必填標 *） | 預設／單位 |
|---|---|---|
| Bash | `command`* string；`timeout` number；`description` string；`run_in_background` boolean；`dangerouslyDisableSandbox` boolean | `timeout` 毫秒，見 FR-250-04-01；無 `restart` |
| Glob | `pattern`* string；`path` string | `path`＝cwd |
| Grep | `pattern`* string；`path`、`glob`、`type` string；`output_mode` enum（`content`／`files_with_matches`／`count`）；`-A`、`-B`、`-C`、`context`、`head_limit`、`offset` number；`-n`、`-i`、`-o`、`multiline` boolean | `output_mode`＝`files_with_matches`；`-n`＝true；`head_limit`＝250（0＝不限），截斷附 `[Showing results with pagination = limit: 250]`；`offset`＝0 |

- CC 預設工具清單（`-p` 與互動相同）**不含** `Glob`、`Grep`（實測；`cc4-default-tools.txt`、`cc5-tui-tools.txt`）。原因（文件 tools-reference「Glob tool behavior」，未實測替代指令本身）：macOS／Linux／WSL 改由 `Bash` 的 `find`、`grep`（內嵌 `bfs`、`ugrep`）搜尋，權限與 hook 看到的是 `Bash` 呼叫；Windows 仍預設提供。以 `--tools`／`--allowedTools` 指名、移除 `Bash`（`-p --disallowedTools Bash` 實測兩者回來）、或子代理只列它們時恢復。ommd 依 PM 裁決仍預設保留（AC-250-R03）。**PM 裁決（2027-01-01）：ommd 不照做，AC-250-R03 維持（預設含 Glob、Grep）。** 理由：ommd 的 Bash 沒有替代的內建搜尋，移除會讓模型只剩系統指令；sa 查證相符（433b9f348），裁決確定。
- 文件稱 `CLAUDE_CODE_GLOB_NO_IGNORE=false` 可讓 Glob 遵照 `.gitignore`；本次實測（`false`／`0`／`true`）結果相同、仍列出，**不列需求**。
- ommd 現況（讀碼）：`bash.rs:96` 前景時限由環境變數以秒設定；`bash.rs:248` `timeout`（毫秒）只對背景有效；`write.rs:31` 參數名為 `path`（CC 為 `file_path`），`write.rs:59` 已自動建父目錄。
- 未測：前景上限 600000 本身（只以 `BASH_MAX_TIMEOUT_MS` 縮小驗證）、互動模式。

### 5.6 Grep — 旗標與行號（對齊 TOOLS-PARITY #6）

**FR-250-06-01**：Grep 參數與預設照 5.5.1（`head_limit` 預設 250）。
**FR-250-06-02**：Grep 結果顯示行號，與 Claude Code 一致。
**FR-250-06-03**：Grep 支援正規表達式模式；無匹配時回傳空結果而非錯誤。

**AC-250-06-01**：`Grep("TODO", path="src", output_mode="content", head_limit=10)` 最多回傳 10 筆且每筆含行號。
**AC-250-06-02**：`-i` 模式不區分大小寫匹配。
**AC-250-06-03**：無匹配 → 空結果，不 panic。

### 5.7 WebFetch — -p 模式註冊與互動模式功能（對齊 TOOLS-PARITY #7）

**FR-250-07-01**：WebFetch 在 `-p`（print/非互動）模式下亦註冊可用。
**FR-250-07-02**：互動模式下支援 `prompt` 參數（對擷取內容的額外指示）、快取、網域允封列（受既有網路權限規則管轄）。
**FR-250-07-03**：網路錯誤與逾時回傳明確錯誤，不 panic（REQ-001 NFR-001-05）。

**AC-250-07-01**：`-p` 模式下 `WebFetch(url)` 能擷取網頁並回傳文字。
**AC-250-07-02**：互動模式下 `prompt` 參數影響擷取結果。
**AC-250-07-03**：無效 URL → 明確錯誤，不崩潰。

### 5.8 TodoWrite — 新增內建工具（對齊 TOOLS-PARITY #9）

**FR-250-08-01**：新增 TodoWrite 內建工具，支援建立與更新待辦清單；每項待辦含 `content`、`status`（in_progress/completed/pending）、`priority`。
**FR-250-08-02**：TodoWrite 受 `--tools` 控制，預設停用；`--tools TodoWrite` 或 `--tools default` 開啟。
**FR-250-08-03**：TodoWrite 與 Agent loop 的任務追蹤整合（不依賴 REQ-202，但行為相容）。

**AC-250-08-01**：TodoWrite 註冊後，模型可呼叫建立待辦並標示 completed。
**AC-250-08-02**：`--tools ""` 下 TodoWrite 不在可用工具清單。

### 5.9 NotebookEdit — 新增內建工具（對齊 TOOLS-PARITY #9）

**FR-250-09-01**：新增 NotebookEdit 內建工具，支援編輯 Jupyter Notebook（`.ipynb`) 的儲存格（新增／修改／刪除／執行）。
**FR-250-09-02**：NotebookEdit 受 `--tools` 控制，預設停用。
**FR-250-09-03**：錯誤處理：檔案不存在、不是有效 notebook、儲存格索引越界 → 明確錯誤，不 panic。

**AC-250-09-01**：NotebookEdit 能新增一個 code 儲存格並寫入內容。
**AC-250-09-02**：無效 notebook 路徑 → 明確錯誤，不崩潰。

---

## 6. 驗收條件（可測試，彙總）

- AC-250-R01：總表列齊 9 種 Claude Code 內建工具，每項皆有參數 schema、權限分類、`--tools` 歸屬、平台限制、ommd 現況。
- AC-250-R02：每缺口（Read/Write/Edit/Bash/Glob/Grep/WebFetch/TodoWrite/NotebookEdit）皆有對應 FR 與 AC，且可測試。
- AC-250-R03：依 REQ-016 FR-016-04 與 OQ-3：不給 `--tools` 時，stream-json init 的 `tools` 是 ommd 現行註冊的完整內建工具，含 Read、Write、Edit、Glob、Grep、Bash、WebFetch；`--tools default` 的清單與它完全相同。對照：`--tools "Bash"` → 只有 Bash。
- AC-250-R04（2026-12-20 修訂，對齊 REQ-016 AC-016-01／05）：`--tools ""` → exit 0，init `tools` 為 `[]`、送模型的請求沒有內建工具；`--tools Bogus` → exit 0，init `tools` 為 `[]`，未知名稱靜默忽略（不印錯誤、不改 exit code）；`--tools "Read,Bogus"` → init 只有 Read。
- AC-250-R05：互動模式與 `-p` 預設行為一致；停用工具被呼叫時回傳明確錯誤、迴圈繼續、不 panic。
- AC-250-R06：swe 日常必需六件套（Read／Edit／Write／Grep／Glob／Bash）行為對齊優先完成（FR-250-01～06）。

---

## 7. 非功能需求 (NFR)

- NFR-250-01：不新增外部依賴；不更動 MCP／agent 註冊路徑。
- NFR-250-02：`--tools` 解析錯誤（未知工具名）必須在第一次模型呼叫前失敗（exit 2）。
- NFR-250-03：所有新增／修改的工具錯誤皆為明確訊息，不 panic、不靜默吞掉。
- NFR-250-04：不實作 `--allowedTools`/`--disallowedTools`/`permissions.deny`（REQ-013／070；本 REQ 僅定義優先序）。

---

## 8. 非目標

- WebSearch、AskUserQuestion、Skill、ToolSearch、PlanMode、Cron*、LSP、Monitor、Workflow 等非 Claude Code 內建工具，歸各自 REQ。
- `multi_tool_parallel` 之類不存在工具的模型幻覺本身（屬 REQ-202 面向）。
- `--allowedTools`/`--disallowedTools`/`permissions.deny` 的實作（REQ-013／070）。

---

## 9. 相依

- REQ-204（內建工具預設停用；本 REQ 依其 FR-204-02/03 預設集合與 FR-204-09 優先序）
- REQ-001（現有內建工具 REQ，本 REQ 補充參數 schema 與對齊缺口）
- REQ-016（`--tools` 旗標實作，未實作；本 REQ 定義清單，不重複實作旗標）
- REQ-013／REQ-070（允許／禁止清單，未實作；正交）
- handoff/TOOLS-PARITY-gaps-sa-pm-lead.md（實測缺口來源）

---

## 10. 建議里程碑

M2（與 REQ-202／SA-202 同批；實作由 lead 派 moda swe；swe-ommd 不得承接）。實際排程由 PM 決定。

---

## 11. 變更紀錄

- 2026-12-13：初版。盤點 Claude Code 全部內建工具（Read/Write/Edit/Bash/Glob/Grep/WebFetch/TodoWrite/NotebookEdit），產出總表＋每缺口 FR／AC；依 REQ-204 裁決非預設啟用。官方文件 WebFetch 404 未能線上驗證，以 Claude Code 工具定義＋公開文件內容整理，待 PM/Lead 校正。
- 2026-12-20：AC-250-R04 修訂為與 REQ-016 AC-016-01／05 一致（CC 2.1.353 實測：未知工具名靜默忽略、exit 0，不是 exit 2；PM 採用 REQ-016 e45f4129a）。
- 2026-12-22：更正 FR-250-01-01 與 AC-250-01-01：`offset` 從 1 起算，`offset=5, limit=10` 回傳第 5～14 行（PM 以 CC Read 實測）；輸出上限改引用 REQ-294 FR-294-06。

## 變更紀錄
- 2026-12-31：D-338：Edit／Write 先讀後改的條文（FR-250-02-01、03-04，AC-250-02-01、03-04）。
- 2026-12-31：AC-250-R03 依 REQ-016 OQ-3 修訂（PM 裁決 CC-ALLTOOLS）。
- 2027-01-01：依 CC 2.1.358 實測修訂 FR-250-02-02、04-01、05-02、05-03、06-01 與對應 AC（父目錄自動建立；timeout 毫秒、到時移背景；Glob 無 sort／limit、不遵照 gitignore）。
- 2027-01-01：新增 5.3.1（SA-440，FR-250-03-10～12）與 Glob 遞迴／目錄／deny（FR-250-05-05、AC-250-05-04、05；D-392）。
