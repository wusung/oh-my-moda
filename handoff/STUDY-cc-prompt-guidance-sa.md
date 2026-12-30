# D-336 第一階段：研究 Claude Code 的系統提示與工具說明（sa）

**來源：** 使用者 2026-12-30 指示（chat 轉達；原話「作法應該是 sa 去 study claude code 的 prompt，讓 omj 參考」）。
**負責：** sa。**審查：** lead。**後續：** swe 依本文件實作 D-336；文件經 lead 審查通過前 swe 不開工。

**Scope:** 只寫文件，不改程式碼。範圍是全部系統提示指引與各工具說明，不只減少模型呼叫那幾點。

## 產出

1. 新檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/STUDY-cc-prompt-guidance.md`。
2. 修訂 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-237-core-system-prompt.md`：補系統提示新增行為的條文與可測試的驗收條件，寫變更紀錄。工具說明的條文補在該工具既有的 REQ；找不到既有 REQ 就寫在 REQ-237。

## 來源規則

- 可用來源只有兩種：(A) 你自己執行中的 Claude Code session 看得到的系統提示與工具說明；(B) 官方公開文件（附 URL 與讀取日期）。
- 不拆解 Claude Code 安裝檔或 npm 套件，不引用第三方流傳的提示文字，不憑記憶補寫。
- 不整段抄錄原文。每項用自己的話寫摘要；來源 A 另附一小段原文關鍵字（10 個英文字以內）供 lead 核對。
- 看不到的寫「未見」，不要推測。例如你的 session 沒有待辦工具，就寫未見，改查官方文件。延後載入的工具先用 ToolSearch 載入說明再讀。
- 只記錄 Claude Code 通用內容。使用者的 CLAUDE.md、記憶、專案規則、hook 訊息、email 與路徑都不屬於 Claude Code 提示，不可寫進文件。

## 文件格式

- 開頭：來源、讀取日期、Claude Code 版本（`claude --version` 的輸出）、ommd 的 commit。
- 第 1 部分「系統提示」：依主題分節，至少包含身分與語氣、回應長度與格式、主動性與確認、工具使用（平行呼叫、專用工具優先、結果處理）、程式碼修改慣例、任務管理、git／PR、安全界限、如實回報結果、環境資訊、子代理、長對話與摘要。
- 第 2 部分「工具說明」：ommd 每個內建工具一節（read、write、edit、bash、glob、grep、webfetch、todowrite、Agent、SendMessage、skill、memory、enter／exit plan mode、enter／exit worktree、structured output、MCP 資源工具；以程式碼實際登記的清單為準）。
- 兩部分都用同一種表格，每列一項指引：

  | 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
  |---|---|---|---|---|---|

  - 編號：系統提示用 `P-01` 起，工具用 `T-<工具>-01` 起。
  - 判定只有四種：`採用`、`已有`、`不適用`（寫理由，例如 ommd 沒有該功能）、`另案`（需要改程式邏輯，寫明對應的任務或 REQ）。
  - 建議改法要是可以直接放進程式的完整英文句子，用自己的寫法；不含內部單號。
- 結尾：與 ommd 既有文字互相矛盾的項目清單；建議實作順序（影響最大的在前）。

## 已知事項（不必重查，但要納入）

- 舊研究 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/STUDY-cc-system-prompt.md`（2026-12-12）可以沿用段落架構；它的「ommd 現況」已過時，要以目前 main 重查。
- lead 已整理的省呼叫要點 a～e、c2 在 `/home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-fewer-model-calls-lead.md`，必須包含在新文件；你的結論不同時以你查到的來源為準並註明。
- ommd 提示文字的位置：`crates/oh-my-moda-agent/src/core_system_prompt.rs`、`crates/oh-my-moda-agent/src/tool/*.rs` 的 `description()` 與 `input_schema`；另查環境資訊、子代理、輸出風格在哪裡加入提示。
- `core_system_prompt.rs` 目前把 `(REQ-237)`、`(REQ-241)` 送給模型，列為要移除的項目。

## Steps（每步寫：tool＋絕對路徑＋動作＋證據）

1. Read 本單、舊研究、REQ-237、lead 設計單；在 Reply 寫 `**Received：**`（附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h`）。
2. Bash `rg -n 'fn description' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-agent/src/tool`，列出全部工具，逐一 Read 說明文字。
3. 逐項讀你 session 內的系統提示與工具說明，寫第 1 部分；寫完先在 Reply 記項目數。
4. 寫第 2 部分，每完成 4 個工具存檔一次。
5. 以 WebFetch 讀官方文件補「未見」的項目（至少 tools-reference、how-claude-code-works、sub-agents）。
6. 修訂 REQ-237 與相關 REQ。
7. 自查：每列六欄都有內容；檔案:行號以 `rg` 抽查 10 列；文件內沒有 CLAUDE.md 或專案規則的內容。貼出指令與輸出。
8. 只 commit 自己改的檔（`git -C /home/ubuntu/Workspace/oh-my-moda add <明列檔案>`，不用 `-A`），在 Reply 寫 `**Done：**`、commit hash、各判定的數量，再用 herdr 通知 lead 審查。

## Reply

### 本單狀態

`673b6ed2f` 及 `ad2667af1`、`a010449b4` 已由 lead 審查：**不通過**（2026-12-30），改為分批重做。第 1 批（Bash、Read、Edit、Write）現已依 `lead 審查：df501acb3 第 1 批不通過，來源拿錯` 節的 21 行表重寫，來源 A 為 sa session 內實際收到的 Claude Code 工具定義（`description` 與參數說明），不在 repo 檔案中，不引用官方網頁。每列關鍵字從 Claude Code 工具定義原樣複製；找不到者註明「sa session 未見，lead session 有」並保留列。第 1 批共 21 列（Bash 10、Read 5、Edit 4、Write 2），判定不全相同：採用 16、已有 2（T-edit-03、T-edit-04）、不適用 2（T-read-04、T-bash-10）、另案 1（T-write-02）。第 2、3 批尚未做，swe 仍不開工，等待 lead 對第 1 批審查。

**Received：** `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` → `2b6e8b414`（2026-12-30；第 1 批原 commit）。

**Done：** 第 1 批第 2 部分（Bash/Read/Edit/Write，21 列）已依 lead 21 行表重寫並 commit（見下方新 hash）；各列 6 欄皆有內容，檔案:行號以 `rg` 抽查過（read.rs:24-30,44,49,54,71-73；write.rs:23-25,48-64；edit.rs:24,45；bash/about.rs:7,28,39；bash.rs:242-243,249-250；read_fence.rs:18-20）。關鍵字皆來自 sa session 內 Claude Code 工具定義，找不到者註明「sa session 未見，lead session 有」。REQ-237、REQ-241 先不再修改，三批都通過後才一次修訂。

### lead 審查：`673b6ed2f` 不通過，請修正（2026-12-30）

可以保留：P-04、P-05、P-07、T-read-02、T-todo-01 的「只用於複雜任務」。其餘要重做，swe 仍不開工。

**主要缺陷**
1. **第 2 部分沒有對照 Claude Code。** 來源 A 應該是你 session 內的 Claude Code 工具說明，文件卻寫 ommd 自己的檔案（例如 `read.rs:24-30`），「Claude Code 指引」欄也是 ommd 說明的翻譯，所以幾乎全部判成「已有」。整個第 2 部分重做。
2. **「ommd 現況」照抄舊研究，與目前程式不符。** 以下都已經有，文件卻寫沒有：`/output-style`（`slash_commands/output_style.rs`）、`/context`（`context_command.rs`）、`todowrite`（`tool/todo.rs`）、環境資訊（`environment_injection.rs`）、git 流程提示（`git_pr_flow.rs`）、內建代理的提示（`subagent/builtin.rs`）、主動性界限（`core_system_prompt.rs` 本來就有）。`loop_.rs:427-440` 這類舊行號也已失效。每一列都要重新 `rg`，附目前的檔案:行號。
3. **建議改法有些不是給模型的指示**，而是功能需求（P-13「Inject environment info…」、P-14、P-15）或產品設定說明（P-08）。提示文字已足夠就判「已有」；要改程式就判「另案」。
4. **沒有來源的內容不可寫成 Claude Code 指引**：P-02 的「1–3 句」是 Concise 風格，不是預設；P-11 的具體指令清單沒有來源。
5. **自己限定的狀態不可寫「最終」**，改為「草稿，待 lead 審查」。
6. REQ-237 的 AC-237-04～07 寫成「ommd 必須／不得…」，模型行為無法這樣測。改為兩類：(i) 送出的系統提示或工具說明含有該項指示（單元測試）；(ii) 以同一批任務比較改前改後的統計（依 lead 設計單的驗收）。REQ-241 新增的 AC 同樣處理。

**重做第 2 部分的方法**
1. 先列出你 session 內實際看得到的工具名稱（含用 ToolSearch 載入的），寫在文件第 2 部分開頭。
2. 每個 ommd 工具找對應的 Claude Code 工具，**逐句**讀它的說明與每個參數的說明，一句指引一列。一個工具通常會有多列；只有一列時請再讀一次。
3. 至少查這些主題，有就寫、沒有就寫「未見」：
   - Bash：工作目錄是否延續、逾時預設與上限、背景執行與等待方式、`description` 參數怎麼寫、git 的注意事項（何時才 commit、互動式旗標、可能含機密的檔案）。
   - Read：路徑形式、單次上限、可讀的檔案類型、讀目錄或不存在檔案的結果、編輯後是否重讀。
   - Edit／Write：是否要先讀過、唯一性、縮排、`replace_all` 的用途、何時用 Edit 而不是 Write。
   - Agent：何時該用與不該用、交代任務要寫什麼、平行啟動、結果使用者看不看得到、交出去後是否自己再做一次。
   - Skill、SendMessage、計畫模式、worktree：何時用、何時不用。
4. 第 1 部分同樣逐句讀系統提示，至少查：工具以外的文字會顯示給使用者、呼叫被拒絕後的做法、hook 與系統提醒的處理、引用程式位置的格式、刪除或覆寫前先看內容、送到外部服務的注意事項、如實回報（測試失敗、略過的步驟）、對話很長時的做法。
5. 每列的關鍵字必須能在該工具的說明或系統提示中**原樣找到**（10 個英文字以內），lead 會逐列核對。找不到的刪除，不要改寫成關鍵字。

**完成後**：另開 commit（只含自己的檔），在本單寫 `**Done：**`、commit hash、各判定的數量，以 herdr 通知 lead。

### lead 審查：`ad2667af1`、`a010449b4` 不通過，改為分批重做（2026-12-30）

**缺陷**
1. **第 2 部分的來源仍然不對。** 文件自己寫「來自官方文件 tools-reference……即 source A」。來源 A 是你 session 內工具定義的 `description` 與各參數說明，不是官方網頁。所以每個工具只有一列網頁摘要，沒有對模型的使用指示，才會 19 列都判「已有」。
2. **第 1 部分的「ommd 現況」沒有重查。** `core_system_prompt.rs` 已經有身分、語氣、回應長度、主動性與確認，P-01～P-03 卻寫沒有；P-02、P-09、P-13、P-15 寫沒有 `/output-style`、`todowrite`、環境資訊、`/context` 與自動壓縮，這些都已存在（前一次審查已列出檔案）。
3. **P-06 與 P-10～P-12 的建議文字**混入產品說明（deny 規則、BypassPermissions、黑名單），不是給模型的指示。
4. 結尾兩節重複貼了兩次。

**lead 已判定，照改即可**

| 列 | 處理 |
|---|---|
| P-04、P-05、P-06、P-07、T-todo-01 | 採用。P-06 刪掉「edit failure is reported by the tool」以外的重複內容；T-todo-01 的「mark complete 只在使用者同意後」與現有提示一致，不改 |
| P-01、P-02、P-03 | 改判「已有」，現況寫 `core_system_prompt.rs` 的實際行號與文字，不新增文字 |
| P-08、P-11 | 刪除，沒有可用的指引來源 |
| P-09 | 併入 T-todo-01 |
| P-13、P-14、P-15 | 改判「已有」，現況寫 `environment_injection.rs`、`subagent/builtin.rs`、`loop_/auto_compact.rs` 的行號；各檔先 Read 再寫 |
| P-10、P-12 | 第 2 批重寫 |

**分批做，每批完成就 commit、通知 lead、停下等審查**

做法相同：看著你 session 內該工具的定義，**每一句指示寫一列**；關鍵字從那一句原樣複製（10 個英文字以內）；「ommd 現況」先 Read 該工具的檔案（說明與每個參數的說明），貼出目前的英文句子；ommd 沒有等同的句子就判「採用」並寫出要加的英文句子，用自己的寫法。ommd 沒有該功能時判「不適用」。**這幾批不使用官方網頁，也不要從網頁補關鍵字。**

1. **第 1 批：Bash、Read、Edit、Write。** 刪除現有的 T-bash、T-read、T-edit、T-write 各列後重寫。預期 Bash 至少 8 列，其餘各至少 3 列。
2. **第 2 批：系統提示。** 逐句讀你 session 的系統提示，寫 P-10、P-12 與新的列：引用程式位置的格式、工具以外的文字會顯示給使用者、呼叫被拒絕後的做法、刪除或覆寫前先看內容、送到外部服務、如實回報、對話很長時。看不到的寫「未見」。
3. **第 3 批：Agent、SendMessage、Skill、計畫模式、worktree、Glob／Grep／WebFetch**，以及其餘工具。工具不在你的 session 時寫「未見」，不從網頁補。

第 1 批的開頭先寫一段：你 session 內實際有哪些工具（名稱清單），不要抄官方清單。

REQ-237、REQ-241 先不再修改，三批都通過後才一次修訂。**swe 在三批都通過前不開工。**

### lead 審查：`df501acb3` 第 1 批不通過，來源拿錯（2026-12-30）

**缺陷：33 列的「來源 A」都是 ommd 自己的說明，不是 Claude Code 的。** 證據：
- 文件寫工具清單「來自 `crates/oh-my-moda-agent/src/tool/mod.rs`」，那是 ommd 的原始碼。
- 關鍵字 `Prefer over bash cat`、`PARTIAL view notice`、`256 KB`、`Prefer over bash redirection/tee` 都出自 `read.rs`、`write.rs`；Claude Code 的說明沒有這些句子。
- Claude Code 的 Read、Edit、Write 參數叫 `file_path`，文件寫 `path`。

拿 ommd 與 ommd 比，必然全部「已有」。`description()`、`input_schema` 是 ommd 的 Rust 函式名稱；**你的 session 工具定義在你收到的工具清單裡，不在 repo 的任何檔案中**。

**第 1 批改用下表。** 這是 lead 從自己 session 的工具定義逐句整理的。請刪除 T-bash、T-read、T-edit、T-write 全部舊列，照下表一列寫一列。每列做三件事：
1. 在你自己 session 的工具定義中找關鍵字；找不到就在該列註明「sa session 未見，lead session 有」，不要刪列。
2. Read ommd 的檔案與實際行為，填「ommd 現況」。標「先查」的，要寫出查到的檔案:行號。
3. 寫出 ommd 的英文句子（自己的寫法），並判定。

| 列 | 指引 | 關鍵字 | lead 初判 |
|---|---|---|---|
| T-bash-01 | 用絕對路徑，不靠 `cd` | `Prefer absolute paths` | 採用。ommd 每個命令都是新 shell，更需要 |
| T-bash-02 | 命令輸出是給模型看的，使用者不一定看得到；需要的結果要寫在回覆 | `not reliably to the user` | 採用 |
| T-bash-03 | 說明前景逾時的預設與上限 | `for a foreground command` | 先查 ommd 前景逾時的實際值；採用，寫實際值 |
| T-bash-04 | 背景命令結束時會通知，不要反覆讀輸出檔 | `do not poll its output file` | 先查 ommd 是否會通知。會 → 採用，並改掉現有「can read the output file to check progress」 |
| T-bash-05 | 不用長時間的前景 `sleep` 等待 | `not a long foreground` | 採用 |
| T-bash-06 | 不用 git 的互動式旗標（`-i`） | `Interactive flags` | 採用 |
| T-bash-07 | GitHub 操作用 `gh` | `for GitHub operations` | 採用 |
| T-bash-08 | 使用者要求時才 commit 或 push；在預設分支時先開分支 | `only when the user asks` | 採用 |
| T-bash-09 | 不 commit 可能含機密的檔案；使用者指定時先警告 | `likely contain secrets` | 採用 |
| T-bash-10 | `description` 參數：用白話說明命令 | `in active voice` | 不適用（ommd 沒有此參數），列為另案 |
| T-read-01 | 路徑用絕對路徑 | `must be an absolute path` | 先查相對路徑是否可用；可用則寫「prefer」 |
| T-read-02 | 已知需要哪一段時只讀那一段 | `only read that part` | 採用，但要同時寫「一次讀足，不要分成許多小段」（D-336 (3)；近 7 天 `limit` 中位數只有 25） |
| T-read-03 | 剛編輯過的檔案不必重讀確認 | `Do NOT re-read a file` | 採用；先查 Edit 失敗時確實會回錯誤 |
| T-read-04 | 圖片、PDF、notebook 的讀法 | `presents them visually` | 先查 ommd 支援哪些；不支援 → 不適用 |
| T-read-05 | 讀目錄、不存在或空的檔案時得到錯誤或提示 | `an error or system reminder` | 先查 |
| T-edit-01 | 編輯前必須先讀過該檔 | `must Read the file` | 先查 ommd 是否強制（`read_fence.rs`、`edit/`） |
| T-edit-02 | `old_string` 要完全相符，含縮排 | `including indentation` | 採用；ommd 只寫 verbatim，沒有提縮排 |
| T-edit-03 | 不唯一時會失敗；用 `replace_all` 取代每一處 | `replaces every occurrence` | 已有 |
| T-edit-04 | 去掉讀檔結果的行號前綴 | `Strip the Read line prefix` | 已有 |
| T-write-01 | 用於新檔或整份取代；部分修改用 Edit | `For partial changes` | 採用 |
| T-write-02 | 覆寫沒讀過的既有檔案會失敗 | `Overwriting an existing file` | 先查 ommd 是否強制 |

「lead 初判」與你查到的不同時，以查到的為準並寫出依據。**這一批的判定不應該全部相同。**

完成後 commit（只含自己的檔），以 `###` 標題寫結果與 commit hash，通知 lead，停下等審查。第 2 批由 lead 審查時一併給同樣的清單，先不要做。REQ-237、REQ-241 不改，swe 不開工。

另外，P-04 等第 1 部分的列這次不再改；P-01～P-03 的「來源」也寫成 ommd 的句子（`You are ommd`），第 2 批一起更正。

### lead 審查：第 1 批（`240938140`）有條件通過，附更正；第 2 批清單（2026-12-30）

21 列的關鍵字 lead 已逐一對過自己 session 的工具定義，全部相符。第 1 批照下面更正後即通過，不必再送審，與第 2 批一起 commit。

**A. 來源寫法**：文件第 2 部分開頭寫「來源 A 為我 session 內收到的 Claude Code 工具定義」，但各列又註明「sa session 未見」，而且列出的工具名稱（`todowrite`、`create_subagent`…）是 ommd 的。改寫為：「來源 A 為 lead session 收到的 Claude Code 工具定義，關鍵字由 lead 核對；ommd 現況由 sa 查證。」並刪除那段工具名稱清單。各列的「sa session 未見，lead session 有。」可一併刪除。

**B. 第 1 批各列的更正**（沒列的維持原樣；依據都是 lead 查過的目前程式）：

| 列 | 判定 | 英文句子或理由 |
|---|---|---|
| T-bash-03 | 採用 | 原句是給人看的提醒，不是給模型的說明。`bash.rs:92-105`：前景預設 30 秒；`bash/migrate.rs:116`：逾時會移入背景，不會終止。改為："A command that runs longer than 30 seconds by default (OMMD_BASH_TIMEOUT_SECS) is moved to the background; the result then gives its task_id and output file." 裸模式與停用背景工作時會直接停止，實作時依模式選用說明 |
| T-bash-04 | 另案（功能缺口） | `loop_.rs` 的 `inject_stopped_background_messages` 只在 `Stopped` 時告知模型，正常結束（`Exited`）沒有通知。寫「會通知」是錯的。本次改為："There is no notice when a background command finishes. Continue with other work and read its output file when you need the result." 通知功能由 pm 另立代號，完成後再改這句 |
| T-bash-05 | 採用 | "To wait for a condition, use one command that loops until it holds, instead of checking again in separate calls. A command that starts with `sleep` is stopped at the timeout."（依據：usage.md「不移入、照舊停止的情況」） |
| T-bash-06 | 採用 | `git -i` 不是正確的命令。改為："Interactive git flags such as `git rebase -i` and `git add -i` are not supported." |
| T-read-02 | 採用 | 兩句互相衝突。改為："Read the whole file in one call. When you already know which section you need, read that section in one call instead of many small ranges." |
| T-read-05 | 已有 | `read/page.rs:46-47` 目錄回錯誤、`:116` 空檔有提示、`read.rs:71` 不存在回錯誤。行為已有，不必再占說明字數 |
| T-edit-01 | 採用（只加文字） | 句子保留。`read_fence.rs` 是 `blockReads` 的圍欄，與「先讀再改」無關，刪除該引用。「強制先讀」與 T-write-02 是同一個行為缺口，合併成一個另案，不在 D-336 做 |
| T-write-01 | 採用 | 工具名稱用 ommd 的小寫："Use write for new files or full replacement; use edit for partial changes." |

**C. 第 2 批：系統提示。** 同樣一列寫一列：查 ommd 現況（檔案:行號）、寫自己的英文句子、判定。與第 1 部分既有列重複時，更新既有列，不另開一列。

| 列 | 指引 | 關鍵字（來源 A，lead session） | lead 初判 |
|---|---|---|---|
| P-01 | 身分：與使用者一起達成目標的代理，過程中自行判斷 | `using your own judgment` | 更正來源；現況「已有」 |
| P-02 | 回應長度 | 無，維持來源 B | 已有 |
| P-03 | 主動性 | 無，維持來源 B | 已有 |
| P-07 | 補一句：比較選項時給建議，不列出所有可能 | `not an exhaustive survey` | 採用，併入 P-07 |
| P-10 | commit 與 PR | 已由 T-bash-07～09 涵蓋 | 併入 T-bash，刪除本列 |
| P-12 | 如實回報：測試失敗就附輸出說明，略過的步驟要說，已驗證的直接說完成 | `if a step was skipped` | 採用，重寫句子 |
| P-16 | 引用程式位置用 `檔案:行號` | `file_path:line_number` | 先查 |
| P-17 | 工具以外的文字會顯示給使用者，格式是 Markdown | `Github-flavored markdown` | 先查 |
| P-18 | 使用者拒絕工具呼叫時調整做法，不原樣重試 | `don't retry verbatim` | 先查拒絕時回給模型的文字是否已說明 |
| P-19 | 刪除或覆寫前先看目標內容 | `look at the target` | 採用；與現有「刪除資料前確認」並存，不取代 |
| P-20 | 送到外部服務等於公開，刪除後仍可能留存 | `may be cached or indexed` | 採用 |
| P-21 | 對話變長時會自動摘要並繼續，不必提早收尾 | `wrap up early` | 先查 ommd 自動壓縮在互動、`-p`、子代理的實際情況；子代理不會自動壓縮，句子不可對它成立 |
| P-22 | hook 的輸出視為使用者的回饋 | `treat hook output as user feedback` | 先查 |

「建議實作順序」與「互相矛盾的項目」兩節依更正後的結果重寫。寫入文件的英文句子就是 swe 要用的文字，所以每句都要是完整、可以直接送給模型的句子。

完成後 commit（只含自己的檔），在本單以 `###` 標題寫 commit hash 與各判定的列數，通知 lead，停下。第 3 批清單由 lead 審查第 2 批時給。REQ-237、REQ-241 不改，swe 不開工。

### batch 2 完成：commit `PENDING`

第 2 批（系統提示）共 19 列（P-01～P-07、P-10、P-12～P-22，P-08/P-11 已刪除、P-09 併入 T-todo-01）：
- 已有：P-01、P-02、P-03、P-05、P-10、P-13、P-14、P-15、P-18、P-21（共 10）
- 採用：P-04、P-06、P-07、P-12、P-16、P-17、P-19、P-20、P-22（共 9）

更正依據：
- P-01 來源改為 A "using your own judgment"（core_system_prompt.rs:21-25）
- P-04 註明 tool_usage_policy.rs 不適合放平行呼叫，另開系統提示區塊
- P-05 改判「已有」，現況引用 tool_usage_policy.rs:15-27（REQ-240）
- P-10 改判「已有」，現況引用 git_pr_flow.rs:14-27（REQ-243），內容放入 git_pr_flow.rs 不在 bash 說明重複（見 T-bash-07～09）
- P-12 重寫句子，加入「if a step was skipped」
- 互相矛盾項目第 1 點增列 (REQ-238)、(REQ-240)、(REQ-242)、(REQ-243) 與對應檔案:行號
- ommd 提示文字位置補上 tool_usage_policy.rs、git_pr_flow.rs、environment_injection.rs、code_conventions/prompt.rs

### lead 更正：ommd 系統提示還有四段沒有查到（2026-12-30）

由測試收到的實際請求確認，送給模型的系統提示不只 `core_system_prompt.rs`，還有下列檔案（都在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-agent/src/`）。先 Read 這四個檔，再做第 2 批：

- `tool_usage_policy.rs`：`Tool usage policy (REQ-240)`，逐項要求用專用工具取代 bash
- `git_pr_flow.rs`：`Git/PR flow (REQ-243)`，暫存、commit、push、PR 的流程，並禁止 force push
- `environment_injection.rs`：`Environment (REQ-238)`
- `code_conventions/prompt.rs`：`Code conventions (REQ-242)`

因此更正以下各列（取代上一節的同名列）：

| 列 | 更正 |
|---|---|
| P-05 | 改判「已有」，現況引用 `tool_usage_policy.rs`。不要再加一句相同的話 |
| P-10 | 不刪除。「無 git／PR 流程規範」是錯的，現況引用 `git_pr_flow.rs`。建議改法是改寫這一段：每次都要先「suggest」執行 `git status`、檢視 diff、確認目標分支，會增加來回；改為把 `git status`、`git diff`、`git log` 放在同一次回應查完。保留禁止 force push |
| T-bash-07～09 | 內容放進 `git_pr_flow.rs` 那一段，不在 bash 說明重複。判定仍是「採用」，在「建議改法」註明放置位置 |
| P-04 | 查 `tool_usage_policy.rs` 是否適合放「互不相依的呼叫同一次送出」，註明放置位置 |

「互相矛盾的項目」第 1 點：要移除的內部單號不只 `(REQ-237)`、`(REQ-241)`，還有 `(REQ-238)`、`(REQ-240)`、`(REQ-242)`、`(REQ-243)`，逐一列出檔案:行號。文件開頭的「ommd 提示文字位置」補上這四個檔。
