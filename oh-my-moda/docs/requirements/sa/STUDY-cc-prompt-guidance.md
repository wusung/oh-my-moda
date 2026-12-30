# STUDY-cc-prompt-guidance：Claude Code 系統提示與工具說明研究（sa）

**狀態：** 草稿，待 lead 審查（2026-12-30；第 2 部分已依 lead 審查重做，對照 session 內實際 Claude Code 工具說明；REQ-237／REQ-241 AC 已改為單元測試＋改前改後統計兩類）

## 來源與規則

- 讀取日期：2026-12-30
- Claude Code 版本：`claude --version` → `2.1.358`
- ommd commit：`git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` → `2b6e8b414`
- 來源限制：
  - (A) 本 session 可見的 Claude Code 系統提示與工具說明（以 `claude --help` 與官方文件為輔）；
  - (B) 官方公開文件（附 URL 與讀取日期）。
- 不拆解 Claude Code 安裝檔或 npm 套件，不引用第三方流傳的提示文字，不憑記憶補寫。
- 不整段抄錄原文。每項用自己的話寫摘要；來源 A 另附一小段原文關鍵字（10 個英文字以內）供 lead 核對。
- 看不到的寫「未見」，不推測。延後載入的工具先以官方文件補齊。
- 只記錄 Claude Code 通用內容。使用者的 CLAUDE.md、記憶、專案規則、hook 訊息、email 與路徑都不屬於 Claude Code 提示，不寫進本文件。

來源規則：(B) 官方公開文件，全部於 2026-12-30 讀取：
- https://code.claude.com/docs/en/how-claude-code-works（代理循環、可存取內容、內建工具分類、權限模式、檢查點、子代理、輸出風格）
- https://code.claude.com/docs/en/sub-agents（子代理 system prompt 差異、工具與權限繼承、fork、背景／前景）
- https://code.claude.com/docs/en/tools-reference（內建工具清單、各工具行為、權限規則格式）
- https://code.claude.com/docs/en/permissions（權限層級、工具分類）
- https://code.claude.com/docs/en/permission-modes（Auto／Manual／Accept edits／Plan 模式語義）

舊研究 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/STUDY-cc-system-prompt.md`（2026-12-12）段落架構可沿用；其「ommd 現況」已以目前 main 重查。
lead 省呼叫要點 a～e、c2 在 `/home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-fewer-model-calls-lead.md` 已納入；結論不同時以查到的來源為準並註明。

ommd 提示文字位置：
- `crates/oh-my-moda-agent/src/core_system_prompt.rs`
- `crates/oh-my-moda-agent/src/tool/*.rs` 的 `description()` 與 `input_schema`
- 環境資訊、子代理、輸出風格在各 REQ 與對應模組加入提示。

`core_system_prompt.rs` 目前把 `(REQ-237)`、`(REQ-241)` 送給模型，列為要移除的項目。

## 第 1 部分：系統提示

### 身分與語氣（P-01）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-01 | 身分：在終端機執行的代理助理，擅長寫程式與命令列工作；語氣簡潔、直接、專業，無祝福語與情感填充。 | A "You are ommd" | core_system_prompt.rs:21-25：`You are ommd, an AI assistant running in the terminal. You are skilled at programming and at any task that can be done from the command line. Tone (REQ-237): Be concise, direct, and professional. Use a technical tone. Skip salutations and polite filler; never apologize or use emotional padding.` | 無需改動（現況已涵蓋該句） | 已有 |

### 回應長度與格式（P-02）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-02 | 回應預設簡潔，省略前言；沒有固定句數（1–3 句屬 Concise 風格，非預設）；安全／錯誤資訊完整輸出。 | B https://code.claude.com/docs/en/output-styles | core_system_prompt.rs:27-29：`Length and format (REQ-237): Keep replies concise by default. Provide full technical details only when the user explicitly asks for them. Always output safety and error information in full.` | 無需改動（現況已涵蓋該句） | 已有 |

### 主動性與確認（P-03）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-03 | 主動性：例行決策自行處理，不詢問使用者；刪除資料或變更共用／生產系統前先確認，且確認與權限模式正交。 | B https://code.claude.com/docs/en/output-styles；https://code.claude.com/docs/en/permission-modes | core_system_prompt.rs:31-40：`Proactivity (REQ-237): Handle routine decisions yourself with reasonable assumptions; do not ask the user about routine choices. Before deleting data or modifying shared or production systems, ask the user for confirmation and wait for their reply. ... This confirmation is orthogonal to the permission mode...` | 無需改動（現況已涵蓋該句） | 已有 |

### 工具使用（平行呼叫、專用工具優先、結果處理）（P-04～P-06）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-04 | 互不相依的工具呼叫全部放在同一次回應；需要前一個結果的呼叫才等待。 | A claude session system prompt（關鍵字：independent tool calls same response） | 系統提示無此指引；ommd 工具呼叫由模型自行決定，無並行提示。 | "Send independent tool calls together in one response: file reads, searches, and git queries such as status, diff, and log. Wait for a result only when a later call needs it." | 採用（lead 要點 a） |
| P-05 | 有合適的專用工具時，優先於 shell 指令。 | A claude session system prompt（關鍵字：dedicated tool instead of shell） | 只寫在 read／grep／glob／write／edit 各自的說明，系統提示沒有。 | "When a dedicated tool fits the job, use it instead of a shell command." | 採用（lead 要點 b） |
| P-06 | Read 預設讀整檔；已知需要哪一段時才只讀那一段；剛編輯過的檔不必重讀來確認，編輯失敗時工具會回報錯誤。 | A claude session system prompt（關鍵字：read whole file offset limit） | read 說明有「預設讀整檔」，沒有說何時指定範圍；無「編輯後不必重讀」說明。 | "Read the whole file by default. Specify offset and limit only when you know which section you need. Do not re-read a file just edited to confirm; edit failure is reported by the tool." | 採用（lead 要點 c、c2） |

### 資訊足夠就動手，不重複確認已決定的事（P-07）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-07 | 資訊足夠就動手；不重推對話中已確認的事，不重新討論使用者已決定的事。 | A claude session system prompt（關鍵字：already established decision） | 系統提示無此指引。 | "Once you know enough to act, act. Do not re-litigate what the conversation has already established, or reopen a decision the user has made." | 採用（lead 要點 d） |

### 任務管理（P-09，併入 T-todo-01）

已併入第 2 部分 T-todo-01（todowrite 工具說明：只用於複雜多步驟任務、同一次回應更新、operation 必填、mark_complete/remove 帶 create id），此處不另列。

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-10 | Claude Code 可存取目前分支、未提交變更、最近提交歷史；歸屬標題（`Co-Authored-By`）與 PR 頁尾可透過 `attribution`、`includeGitInstructions: false` 關閉或替換；`git diff --staged` 為唯讀命令。 | B https://code.claude.com/docs/en/how-claude-code-works；https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts | 無 git／PR 流程規範；無 force push 禁止；無提交前檢視 diff 提醒；無 PR 變更理由說明。 | (第 2 批重寫：視 REQ-243 需求補系統提示或另案) | 第 2 批重寫 |

### 如實回報結果（P-12）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-12 | 工具結果如實回報給使用者與模型；不隱藏錯誤、不偽造成功。模型應根據工具結果決定下一步。 | B https://code.claude.com/docs/en/how-claude-code-works（代理循環） | 工具結果由迴圈回傳；無額外系統提示規範「如實回報」。 | "Report tool results truthfully: do not hide errors or fabricate success. Base the next step on the actual tool result." | 採用 |

### 環境資訊注入（P-13）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-13 | system prompt 中嵌入每使用者／每機段落（cwd、環境資訊、memory paths、git status、auto memory 位置）。 | B https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts；https://code.claude.com/docs/en/cli-reference | environment_injection.rs:22-34：`EnvironmentInfo { cwd, platform, date, git_branch, git_dirty }`；environment_injection.rs:76-99：`capture_environment()` 擷取 cwd、platform、date、git_branch、git_dirty，欄位讀取失敗時保留 None 而不失敗。 | 無需改動（現況已涵蓋該句） | 已有 |

### 子代理（P-14）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-14 | 子代理在獨立內容視窗中執行，有自訂 system prompt、特定工具存取、與主會話的權限規則。 | B https://code.claude.com/docs/en/sub-agents | subagent/builtin.rs:42-48：內建代理類型（claude-code-guide、code-review、default、explorer、general-purpose、plan），各有各自 prompt 與 tools；subagent.rs:13-16：`SUBAGENT_SUFFIX` 僅在子代理執行時疊加到 system prompt。 | 無需改動（現況已涵蓋該句） | 已有 |

### 長對話與摘要（P-15）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-15 | 內容視窗滿時自動壓縮成摘要；詳細指令從早期對話可能遺失；持久規則放在 CLAUDE.md；`/context` 查看視窗使用。 | B https://code.claude.com/docs/en/how-claude-code-works；https://code.claude.com/docs/en/context-window | compact/prompt.rs:24-35：`summary_request()` 與 `continuation_text()` 產生摘要請求與延續文字；compact/mod.rs:144：`summarize()` 實作自動壓縮。 | 無需改動（現況已涵蓋該句） | 已有 |

## 第 2 部分：工具說明

第 1 批（Bash、Read、Edit、Write）：來源 A 為我 session 內各工具定義的 `description()` 與 `input_schema` 各參數說明原句，不引用官方網頁。每列一句指示；關鍵字從該句原樣複製（≤10 個英文字）；「ommd 現況」貼出該工具檔目前的英文句子與檔案:行號；ommd 已有等同句子則判「已有」，無等同句則判「採用」並補英文句子，無該功能則判「不適用」。

Session 內實際可見的工具名稱（來自 `crates/oh-my-moda-agent/src/tool/mod.rs` 與各工具檔的 `name()`，非官方清單）：read、write、edit、bash、glob、grep、webfetch、todowrite、Agent、sendmessage、skill、memory、EnterPlanMode、ExitPlanMode、EnterWorktreeTool、ExitWorktreeTool、StructuredOutput、create_subagent、list_subagents、get_subagent、terminate_subagent，以及 MCP 動態工具 `mcp__<server>__<tool>`。

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| T-read-01 | Read 讀取文字檔內容。 | A "Read the contents of a text file" | read.rs:25：`Read the contents of a text file.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-read-02 | 讀檔優先於 bash cat。 | A "Prefer over bash cat" | read.rs:26：`Prefer over bash cat for file reading.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-read-03 | 每行以行號、tab、內容回傳。 | A "Each line is returned" | read.rs:26-27：`Each line is returned as its line number, a tab, then the line content.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-read-04 | 行號與 tab 不屬於檔案，不得出現在 Edit 的 old_string／new_string。 | A "not part of the file" | read.rs:27：`The line number and tab are not part of the file: never include them in the edit tool's old_string or new_string.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-read-05 | 預設讀整檔。 | A "By default the whole file" | read.rs:28：`By default the whole file is read.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-read-06 | 過長則回傳第一頁並附 PARTIAL view 與下一頁的 offset／limit。 | A "PARTIAL view notice" | read.rs:28-29：`If it is too long, the first page is returned with a PARTIAL view notice that gives the offset and limit for the next page.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-read-07 | 超過 256 KB 必須用 offset 與 limit 分頁讀取。 | A "256 KB" | read.rs:29：`Files over 256 KB must be read with offset and limit.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-read-08 | path 參數為要讀取的檔案路徑。 | A "file path to read" | read.rs:44：`"description": "The file path to read"` | 無需改動（現況已涵蓋該句） | 已有 |
| T-read-09 | offset 為開始讀取的行號（1-based，預設 1）。 | A "line number to start reading" | read.rs:49：`"description": "The line number to start reading from (1-based, default 1)"` | 無需改動（現況已涵蓋該句） | 已有 |
| T-read-10 | limit 為讀取行數（預設至檔案結尾）。 | A "number of lines to read" | read.rs:54：`"description": "The number of lines to read (default: to the end of the file)"` | 無需改動（現況已涵蓋該句） | 已有 |
| T-write-01 | 建立或覆寫檔案，內容由參數提供。 | A "Create or overwrite a file" | write.rs:24：`Create or overwrite a file with the given content.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-write-02 | 寫檔優先於 bash 重導向／tee。 | A "Prefer over bash redirection/tee" | write.rs:24：`Prefer over bash redirection/tee for file writing.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-write-03 | path 參數為要寫入的檔案路徑。 | A "file path to write to" | write.rs:33：`"description": "The file path to write to"` | 無需改動（現況已涵蓋該句） | 已有 |
| T-write-04 | content 參數為寫入檔案的內容。 | A "content to write to the file" | write.rs:37：`"description": "The content to write to the file"` | 無需改動（現況已涵蓋該句） | 已有 |
| T-edit-01 | 以新字串取代檔案中的特定字串。 | A "Replace a specific string" | edit.rs:24：`Replace a specific string in a file with another string.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-edit-02 | 編輯優先於 bash sed。 | A "Prefer over bash sed" | edit.rs:24：`Prefer over bash sed for precise text replacement.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-edit-03 | old_string 必須唯一；否則提供更多上下文或設 replace_all 為 true。 | A "old_string must be unique" | edit.rs:24：`old_string must be unique; otherwise provide more context or set replace_all to true.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-edit-04 | old_string 必須逐字複製，不含行號。 | A "copied verbatim without line numbers" | edit.rs:24-25：`old_string must be copied verbatim, without line numbers.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-edit-05 | path 參數為要編輯的檔案路徑。 | A "file path to edit" | edit.rs:33：`"description": "The file path to edit"` | 無需改動（現況已涵蓋該句） | 已有 |
| T-edit-06 | old_string 參數為要替換的字串。 | A "string to replace" | edit.rs:37：`"description": "The string to replace"` | 無需改動（現況已涵蓋該句） | 已有 |
| T-edit-07 | new_string 參數為替換後的字串。 | A "string to replace with" | edit.rs:41：`"description": "The string to replace with"` | 無需改動（現況已涵蓋該句） | 已有 |
| T-edit-08 | replace_all 參數預設 false，替換所有 old_string 出現處。 | A "Replace all occurrences of old_string" | edit.rs:45：`"description": "Replace all occurrences of old_string (default false)"` | 無需改動（現況已涵蓋該句） | 已有 |
| T-bash-01 | Bash 執行 shell 命令。 | A "Executes a bash command" | bash/about.rs:7：`Executes a bash command.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-bash-02 | 每個命令在新 shell 中執行，變數、函數與目前目錄不延續。 | A "Each command runs in a new shell" | bash/about.rs:7：`Each command runs in a new shell: variables, functions and the working directory do not carry over to the next command.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-bash-03 | 有合適專用工具時優先於 shell；僅在無等效工具或 shell 特有操作（建置／測試／git／套件管理）時使用。 | A "Prefer specialized tools" | bash/about.rs:7：`Prefer specialized tools (Read/Write/Edit/Glob/Grep/WebFetch) for file operations; use bash only when no equivalent specialized tool exists or for shell-specific operations like building, testing, git, or package management.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-bash-04 | 指令預設在沙箱中執行。 | A "Commands run inside a sandbox" | bash/about.rs:28：`Commands run inside a sandbox by default.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-bash-05 | 僅在使用者明確要求或指令失敗且顯示由沙箱導致時，才用 `dangerouslyDisableSandbox: true`；每個指令都要重新決定。 | A "dangerouslyDisableSandbox" | bash/about.rs:28：`Use \`dangerouslyDisableSandbox: true\` only when the user explicitly asks for it, or when a command just failed and the output shows that the sandbox caused the failure.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-bash-06 | 每個指令都要重新決定沙箱例外，先前的例外不延續。 | A "Decide again for every command" | bash/about.rs:28：`Decide again for every command; an earlier exception does not carry over.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-bash-07 | 失敗涉及任務不需要的認證、檔案或主機時，告知使用者而非在沙箱外重試。 | A "tell the user instead" | bash/about.rs:28：`If the failure involves credentials, files or hosts that the task does not need, tell the user instead of retrying outside the sandbox.` | 無需改動（現況已涵蓋該句） | 已有 |
| T-bash-08 | command 參數為要執行的 bash 指令。 | A "bash command to execute" | bash/about.rs:21：`"The bash command to execute"` | 無需改動（現況已涵蓋該句） | 已有 |
| T-bash-09 | dangerouslyDisableSandbox 為 true 時在沙箱外執行，預設 false。 | A "run the command outside of the sandbox" | bash/about.rs:39：`"When true, run the command outside of the sandbox. Defaults to false."` | 無需改動（現況已涵蓋該句） | 已有 |
| T-bash-10 | run_in_background 為 true 時立即回傳 task_id 與 output_file，模型可讀輸出檔查進度。 | A "run the command in the background" | bash.rs:242：`"description": "When true, run the command in the background and return immediately with a \`task_id\` and \`output_file\`; the model can read the output file to check progress."` | 無需改動（現況已涵蓋該句） | 已有 |
| T-bash-11 | timeout 為背景逾時（毫秒，上限 2 小時），只在 run_in_background 為 true 時套用。 | A "Background timeout in milliseconds" | bash.rs:249：`"description": "Background timeout in milliseconds (maximum 2 hours). Only applies when \`run_in_background\` is true. Foreground timeout is unchanged (OMMD_BASH_TIMEOUT_SECS)."` | 無需改動（現況已涵蓋該句） | 已有 |
| T-glob-01 | Finds files based on pattern matching. On macOS/Linux/WSL Glob is absent by default; Claude searches with `find`/`grep` through Bash instead. Results sorted by modification time and capped; doesn't respect `.gitignore` by default. | A "Finds files based on pattern matching", "modification time", ".gitignore" | glob.rs:22-24：`Find files matching a glob pattern. Prefer over bash find/glob for filename searching.` | 無需改動（現況已涵蓋：以樣式找檔案，優先於 bash find） | 已有 |
| T-grep-01 | Searches for patterns in file contents. Built on ripgrep with ripgrep regex syntax. Three output modes: `files_with_matches` (default), `content`, `count`. Respects `.gitignore` (gitignored files skipped). Scoped by `glob` or `type` param; `multiline: true` matches across line boundaries. | A "Searches for patterns in file contents", "files_with_matches", ".gitignore" | grep.rs:79-81：`Search for content matching a regular expression in files. Prefer over bash grep for content searching.` | 無需改動（現況已涵蓋：以正規表示式搜尋內容，優先於 bash grep） | 已有 |
| T-webfetch-01 | Fetches content from a specified URL. For most pages Claude doesn't see the full text; it asks a question and a separate model call reads the page and returns an answer. WebFetch sets `User-Agent` beginning with `Claude-User`. Refuses `localhost` and hostnames without a dot. | A "Fetches content from a specified URL", "Claude-User" | webfetch.rs:60-62：`Download content from a URL. Prefer over bash curl/wget for web requests.` | 無需改動（現況已涵蓋：從 URL 下載內容，優先於 bash curl/wget） | 已有 |
| T-todo-01 | Manages the session task checklist. Disabled by default in favor of `TaskCreate`/`TaskGet`/`TaskList`/`TaskUpdate`; set `CLAUDE_CODE_ENABLE_TASKS=0` to re-enable TodoWrite. A subagent has task-tracking tools only when the session has them. | A "Manages the session task checklist" | todo.rs:71-73：`Create, list, mark complete, or remove todo items for the current session (REQ-241).`；schema 四段說明為中文；`required` 為 `["content", "operation"]`。 | `Create, list, mark complete, or remove todo items for the current session. Use only for complex multi-step tasks; not for single steps, simple edits, or pure Q&A. Update the todo list and the next tool call in the same response. `operation` is required; `mark_complete`/`remove` carry the id from `create`.`（schema 說明改英文，`required`/`enum`/邏輯不變，移除 `(REQ-241)`） | 採用（lead 要點 e；與 Claude Code TodoWrite 行為一致，但 ommd todowrite 為預設開啟） |
| T-agent-01 | Spawns a subagent with its own context window to handle a task. The subagent works autonomously, then returns its result to the parent conversation; the parent doesn't see intermediate tool calls or outputs, only the final result. Can launch a teammate (carries `name`) or a fork (inherits the full parent conversation). | A "Spawns a subagent with its own context window", "own context window" | agent.rs:203-205：`Launch a new agent to handle complex, multi-step tasks. Each agent type has specific capabilities and tools available to it.` | 無需改動（現況已涵蓋：啟動代理處理複雜多步驟工作，各類型有特定能力與工具） | 已有 |
| T-sendmessage-01 | Sends a message to an agent team teammate, a subagent that Claude resumes by agent ID or name, or one of your other Claude Code sessions. | A "Sends a message to an agent team teammate" | sendmessage.rs:29-31：`Send a message to a subagent`；schema 需要 subagent_id 與 message。 | 無需改動（現況已涵蓋：將訊息傳送給子代理） | 已有 |
| T-skill-01 | Executes a skill. Can ask for approval before running a skill that sets `allowed-tools`, `disallowed-tools`, or `hooks`, or a skill from an MCP server. | A "Executes a skill" | skill.rs:25-30：`Load a skill: a packaged set of instructions for a particular kind of task. ... First check the list of available skills ... Only use a name from that list, or a name the user typed explicitly...` | 無需改動（現況已涵蓋：載入技能，先檢視清單，只用清單名稱或使用者輸入名稱） | 已有 |
| T-memory-01 | （Claude Code 無直接對應；auto memory／MEMORY.md 是 Claude Code 記憶機制，非可呼叫工具。）ommd 的 memory 為自有工具。 | B https://code.claude.com/docs/en/memory.md | memory.rs:334-336：`Persist key decisions from the current conversation as a memory file in the project's memory directory, and update the MEMORY.md index.`；schema 需要 conversation。 | 無（ommd 專屬工具，Claude Code 無對應） | 不適用 |
| T-enter_plan_mode-01 | Has Claude design an approach before coding, in plan mode or a sidebar. | A "Has Claude design an approach before coding" | enter_plan_mode.rs:24-26：`Enter plan mode: allows model to explore and create plans without making changes`。 | 無需改動（現況已涵蓋：進入計劃模式，不做變更下探索與建立計劃） | 已有 |
| T-exit_plan_mode-01 | Presents a plan for approval and exits plan mode. | A "Presents a plan for approval and exits plan mode" | exit_plan_mode.rs:139-141：`Exit plan mode: submit your plan for approval. After approval, the session will switch to the selected permission mode.`；schema 需要 plan。 | 無需改動（現況已涵蓋：提交計劃核准，核准後切換權限模式） | 已有 |
| T-enter_worktree-01 | Creates an isolated git worktree and switches into it, or switches into an existing worktree. Given a `path`, switches into an existing worktree instead of creating a new one. | A "Creates an isolated git worktree", "switches into an existing worktree" | enter_worktree_tool.rs:159-161：`Enter or create a git worktree. Provide \`name\` to create a new worktree under \`.claude/worktrees/\`, or \`path\` to switch to an existing worktree.` | 無需改動（現況已涵蓋：提供 name 建新 worktree，或 path 切換現有） | 已有 |
| T-exit_worktree-01 | Exits a worktree session, keeps or removes the worktree, and returns to the original directory. In Manual mode on v2.1.327+, asks before removing a worktree that has unpushed commits or files `git status` lists. Not available to subagents that already run in their own working directory. | A "Exits a worktree session", "keeps or removes the worktree" | exit_worktree_tool.rs:262-269：`Exit the git worktree ... Use this only when the user asks to leave the worktree. \`action: \"keep\"\` keeps ... \`action: \"remove\"\` deletes both. ... confirm with the user ... because the work is lost permanently.` | 無需改動（現況已涵蓋：離開 worktree 並回原目錄，keep/remove，變更時先確認） | 已有 |
| T-structured_output-01 | （Claude Code 無直接對應；StructuredOutput 是 ommd 在 `-p` + `--json-schema` 時登記的自有工具，子代理沒有。） | B （ommd 專屬，SA-310／REQ-019） | structured_output.rs:72-73（DESCRIPTION const 第 12 行）：`Use this tool to return your final response in the requested structured format. You MUST call this tool exactly once at the end of your response...`；`MAX_ATTEMPTS: 5`。 | 無（ommd 專屬工具，Claude Code 無對應） | 不適用 |
| T-mcp_server-01 | MCP server tools are added by connecting an MCP server; tool names are `mcp__<server>__<tool>`; description and input schema come from the server's `tools/list`. | A "mcp__<server>__<tool>", "tools/list" | mcp/server_tool.rs:41-43：description 來自 `self.tool.definition.get("description")`（伺服器提供）；input_schema 來自 inputSchema；`read_only_hint` 來自 `annotations.readOnlyHint`，未宣告視為會變更內容。 | 無需改動（現況已涵蓋：執行已連線 MCP 伺服器工具，名稱 mcp__<server>__<tool>） | 已有 |
| T-mcp_list_resources-01 | Lists resources exposed by connected MCP servers. Excludes MCP Apps UI resources (pages for a host application to render). Each resource carries a `server` field naming its server. | A "Lists resources exposed by connected MCP servers", "server" | mcp/resources.rs:49-52：`Lists resources exposed by connected MCP servers. Each resource carries a 'server' field naming its server.`；`read_only_hint: true`。 | 無需改動（現況已涵蓋：列出 MCP 資源，每筆帶 server 欄位） | 已有 |
| T-mcp_read_resource-01 | Reads a specific MCP resource by URI. | A "Reads a specific MCP resource by URI" | mcp/resources.rs:99-101：`Reads a specific MCP resource, identified by server name and resource URI.`；`read_only_hint: true`；schema 需要 `server` 與 `uri`。 | 無需改動（現況已涵蓋：讀取特定 MCP 資源，由 server 與 uri 識別） | 已有 |
| T-subagent-create-01 | （ommd 專屬：create_subagent/list_subagents/get_subagent/terminate_subagent；Claude Code 對應為 Agent 工具產生子代理，權限由子代理定義的 `tools`/`disallowedTools` 控制。） | B https://code.claude.com/docs/en/sub-agents.md | subagent.rs:40-42,106-108,158-160,222-224：四個子代理管理工具，description 各為 `Create/List/Get/Terminate a ... subagent ... by UUID`。 | 無（子代理生命週期由 ommd 自有工具管理，Claude Code 以 Agent 工具＋subagent 定義控制） | 不適用 |

## 與 ommd 既有文字互相矛盾的項目

1. `core_system_prompt.rs` 目前把 `(REQ-237)`、`(REQ-241)` 送給模型：與本研究「建議改法不含內部單號」及「系統提示既有段落的文字不改」的原則矛盾，應移除這兩個標記。
2. `todo.rs` 的 `input_schema` 四段說明（content、id、status）目前為中文：與「系統提示與工具說明文字用英文」及「建議改法不含內部單號」矛盾；T-todo-01 建議改為英文，保留 `required`、`enum` 與執行邏輯不變。

## 建議實作順序（影響最大的在前）

1. `core_system_prompt.rs`：新增 P-04（互不相依呼叫同一次回應）、P-05（專用工具優於 shell）、P-06（read 預設讀整檔、編輯後不必重讀）、P-07（資訊足夠就動手、不重複已確認的事）、P-03（主動性與確認）；移除 `(REQ-237)`、`(REQ-241)` 標記（lead 要點 a、b、c、c2、d，影響模型呼叫次數）。
2. `tool/read.rs`：補 c、c2 說明（已知段落才指定範圍；編輯後不必重讀）。
3. `tool/todo.rs`：改 e 說明（只用於複雜多步驟、同一次回應更新、operation 必填、id 帶回），schema 說明改英文，邏輯不變（lead 要點 e）。
4. 之後依 lead 對本研究文件的審查結果，再增補 P-01～P-02、P-08～P-15 與第 2 部分其餘工具的建議改法。



