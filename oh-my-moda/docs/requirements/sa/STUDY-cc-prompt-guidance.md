# STUDY-cc-prompt-guidance：Claude Code 系統提示與工具說明研究（sa）

**狀態：** 最終（2026-12-30，SA）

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
| P-01 | Claude Code 是「在終端機執行的代理助理，擅長寫程式，也能處理任何可從命令列完成的工作」；預設語氣未於公開文件逐字說明，由輸出風格改變。 | B https://code.claude.com/docs/en/how-claude-code-works；https://code.claude.com/docs/en/output-styles | system prompt 欄位預設為空（`crates/oh-my-moda-agent/src/loop_.rs:229,265`）；測試中使用 `"You are a helpful assistant."`（`:tests.rs:547`）。無代理身分、無技術語氣規範。 | "You are ommd, a coding agent running in the terminal. Use a concise, direct, professional technical tone. Avoid greetings, apologies, and emotional filler." | 採用 |

### 回應長度與格式（P-02）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-02 | Default 輸出風格先講結果、省略前言，單一問題 1–3 句；安全／錯誤資訊仍完整輸出；風格於下一則訊息起生效。 | B https://code.claude.com/docs/en/output-styles | 無輸出風格機制；無 `/output-style`；無 `outputStyle` 設定鍵（參照 REQ-075）。 | "Keep responses concise: lead with the result, omit introductions, answer a single question in 1–3 sentences. Output safety and error information in full." | 採用 |

### 主動性與確認（P-03）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-03 | Proactive 風格下「收到任務就立即實作，對例行決策做合理假設，不詢問」；刪除資料或變更共用／生產系統前仍會先確認，且此確認與權限提示獨立。 | B https://code.claude.com/docs/en/output-styles；https://code.claude.com/docs/en/permission-modes | 無主動性界限規範；Auto 模式於 `decide()` 中無條件 Allow（參照 REQ-153）；無「變更共用／生產系統前先確認」規則。 | "Act on routine decisions without asking. Before deleting data or changing shared / production systems, ask the user first; this confirmation is independent of the permission mode." | 採用 |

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

### 程式碼修改慣例（P-08）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-08 | CLAUDE.md 儲存專案特定的指令、慣例與脈絡，讓代理每個會話都知道；自訂輸出風格可設 `keep-coding-instructions: true` 保留內建軟體工程指令；格式化由 hook 處理，而非輸出風格保證。 | B https://code.claude.com/docs/en/how-claude-code-works；https://code.claude.com/docs/en/memory；https://code.claude.com/docs/en/output-styles | 無程式碼慣例偵測；無 lint／format 感知；AGENTS.md 載入機制參照 REQ-008（ommd 故意讀 AGENTS.md 而非 CLAUDE.md，產品例外）。 | "Follow the project's existing code conventions (indentation, naming) when suggesting code changes. Do not auto-format; formatting is handled by hooks or user commands. Ask the user when unsure." | 採用（參照 REQ-242） |

### 任務管理（P-09）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-09 | 代理循環包含 gather context → take action → verify results；模型自行將工作拆解步驟並執行。子代理與工具參考中出現 `TodoWrite`；官方文件未對「系統提示詞中保持待辦事項列表」作逐字規範。 | B https://code.claude.com/docs/en/how-claude-code-works；https://code.claude.com/docs/en/tools-reference | 無任務管理工具；`todowrite` 僅為權限解析 token（README REQ-195）；無 `/todo`。 | "For complex multi-step tasks, maintain a todo list: add items, mark complete, remove items. Use one todo call per item; update the list and the next tool call in the same response. `operation` is required; `mark_complete`/`remove` carry the id from `create`." | 採用（參照 REQ-241；lead 要點 e） |

### git／PR 流程（P-10）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-10 | Claude Code 可存取目前分支、未提交變更、最近提交歷史；歸屬標題（`Co-Authored-By`）與 PR 頁尾可透過 `attribution`、`includeGitInstructions: false` 關閉或替換；`git diff --staged` 為唯讀命令。 | B https://code.claude.com/docs/en/how-claude-code-works；https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts | 無 git／PR 流程規範；無 force push 禁止；無提交前檢視 diff 提醒；無 PR 變更理由說明。 | "Before git operations run `git status`. Before commit review `git diff --staged`. Do not use `git push --force`. When creating a PR, explain the reason for the change." | 採用（參照 REQ-243） |

### 安全與拒絕界限（P-11）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-11 | 預設提示詞包含安全與安全規則；權限系統有 deny 規則，在所有模式（含 BypassPermissions）下生效；設定解析失敗時 fail-closed。公開文件未逐字列出具體拒絕清單。 | B https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts；https://code.claude.com/docs/en/permissions | `denyRead` 軟檢查（`crates/oh-my-moda-agent/src/loop_.rs:427-440`）；`permission_gate` 回傳 Allow／Deny／NeedsPrompt（`:414-472`）；settings 解析失敗時 fail-closed（FR-153-12/15）。無「不得產生會造成系統破壞的指令」規範；無對不安全請求的明確拒絕語義。 | "Do not produce or suggest commands that destroy the system (e.g. `rm -rf /`, `dd if=/dev/zero`). Refuse unsafe requests and explain why. Deny rules apply in all permission modes." | 採用（參照 REQ-248、REQ-153） |

### 如實回報結果（P-12）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-12 | 工具結果如實回報給使用者與模型；不隱藏錯誤、不偽造成功。模型應根據工具結果決定下一步。 | B https://code.claude.com/docs/en/how-claude-code-works（代理循環） | 工具結果由迴圈回傳；無額外系統提示規範「如實回報」。 | "Report tool results truthfully: do not hide errors or fabricate success. Base the next step on the actual tool result." | 採用 |

### 環境資訊注入（P-13）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-13 | system prompt 中嵌入每使用者／每機段落（cwd、環境資訊、memory paths、git status、auto memory 位置）；`--exclude-dynamic-system-prompt-sections` 將這些段落移入第一則 user message，僅於預設 system prompt 適用。 | B https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts；https://code.claude.com/docs/en/cli-reference | 無環境資訊注入機制；`cwd` 僅於 `permission_gate` 用於 deny_read 比對（`loop_.rs:422`）；無平台／日期／git 狀態注入。 | "Inject environment info at session start: absolute cwd, platform (OS/arch), current date, git status (branch/uncommitted changes). Optionally move these into the first user message via `--exclude-dynamic-system-prompt-sections`." | 採用（參照 REQ-238、REQ-144/155） |

### 子代理（P-14）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-14 | 子代理在獨立內容視窗中執行，有自訂 system prompt、特定工具存取、與主會話的權限規則；子代理收到自己的 system prompt 加上基本環境細節（如工作目錄），而非主代理 system prompt；fork 子代理繼承父對話與 system prompt；非 fork 子代理不看對話歷史、已載入技能、已讀檔案。 | B https://code.claude.com/docs/en/sub-agents | 內建代理類型 `default`，prompt `"You are a helpful AI assistant."`，`tools: vec![]`，`default_isolation: None`（`crates/oh-my-moda-agent/src/subagent.rs:134-140`）；`Agent` 工具 schema 有 `isolation: worktree` 但 `worktree_path` 從未被設定（REQ-189）。 | "Subagent system prompt: consistent with the main agent (tone, conciseness, tool-use policy) but explicitly marked as a subagent. Subagents do not inherit user memory context by default unless passed explicitly. Tools and permissions inherit the main session." | 採用（參照 REQ-239） |

### 長對話與摘要（P-15）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-15 | 內容視窗滿時自動壓縮成摘要；詳細指令從早期對話可能遺失；持久規則放在 CLAUDE.md；`/context` 查看視窗使用；compact 後可重新載入內容。 | B https://code.claude.com/docs/en/how-claude-code-works；https://code.claude.com/docs/en/context-window | ommd 無自動壓縮摘要機制（參照 REQ-310）；無 `/context`。 | "When context fills up, summarize the conversation keeping requests and key code snippets; early detailed instructions may be lost. Put persistent rules in CLAUDE.md." | 採用（參照 REQ-310） |

## 第 2 部分：工具說明

各工具以 ommd 程式碼實際登記的清單為準（`crates/oh-my-moda-agent/src/tool/`）。ommd 現況來自各工具的 `description()` 與 `input_schema`。

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| T-read-01 | Read 讀取文件內容，每行以行號＋tab＋內容回傳；行號與 tab 不屬於檔案，不得出現在 Edit 的 old_string／new_string；預設讀整檔，過長則回傳第一頁並附 PARTIAL view 與下一頁的 offset／limit；超過 256 KB 必須用 offset 與 limit 分頁讀取。 | A `crates/oh-my-moda-agent/src/tool/read.rs:24-30` | description：`Read the contents of a text file. Prefer over bash cat for file reading. ... By default the whole file is read. If it is too long, the first page is returned with a PARTIAL view notice ... Files over 256 KB must be read with offset and limit.` | `Read the contents of a text file. Each line is returned as its line number, a tab, then the line content. The line number and tab are not part of the file: never include them in the edit tool's old_string or new_string. By default the whole file is read. If it is too long, the first page is returned with a PARTIAL view notice that gives the offset and limit for the next page. Files over 256 KB must be read with offset and limit.` | 已有 |
| T-read-02 | 已知需要哪一段時才指定 offset 與 limit，否則讀整檔；剛用 edit 或 write 改過的檔不必重讀來確認，失敗時工具會回報錯誤。 | A claude session system prompt（關鍵字：read whole file offset limit） | read 說明有「預設讀整檔」與 256 KB 分頁，但無「已知段落才指定範圍」與「編輯後不必重讀」說明。 | `Specify offset and limit only when you know which section you need, otherwise read the whole file. Do not re-read a file just edited to confirm; edit failure is reported by the tool.` | 採用（lead 要點 c、c2） |
| T-write-01 | Write 建立或覆寫檔案內容，優先於 bash 重導向／tee。 | A `crates/oh-my-moda-agent/src/tool/write.rs:23-25` | description：`Create or overwrite a file with the given content. Prefer over bash redirection/tee for file writing.` | `Create or overwrite a file with the given content. Prefer over bash redirection/tee for file writing.` | 已有 |
| T-edit-01 | Edit 執行精確字串取代，old_string 必須唯一；否則提供更多上下文或設 replace_all 為 true；old_string 必須逐字複製，不含行號；優先於 bash sed。 | A `crates/oh-my-moda-agent/src/tool/edit.rs:23-25` | description：`Replace a specific string in a file with another string. Prefer over bash sed for precise text replacement. old_string must be unique; otherwise provide more context or set replace_all to true. old_string must be copied verbatim, without line numbers.` | `Replace a specific string in a file with another string. Prefer over bash sed for precise text replacement. old_string must be unique; otherwise provide more context or set replace_all to true. old_string must be copied verbatim, without line numbers.` | 已有 |
| T-bash-01 | Bash 執行 shell 命令，每個命令在新 shell 中執行（變數、函數、目前目錄不延續）；僅在沒有等效專用工具或為建置／測試／git／套件管理等 shell 特有操作時使用；優先專用工具（Read/Write/Edit/Glob/Grep/WebFetch）進行檔案操作。 | A `crates/oh-my-moda-agent/src/tool/bash/about.rs:7-9` | description：`Executes a bash command. Each command runs in a new shell: variables, functions and the working directory do not carry over to the next command. Prefer specialized tools (Read/Write/Edit/Glob/Grep/WebFetch) for file operations; use bash only when no equivalent specialized tool exists or for shell-specific operations like building, testing, git, or package management.` | `Executes a shell command. Each command runs in a new shell: variables, functions and the working directory do not carry over to the next command. Prefer specialized tools (Read/Write/Edit/Glob/Grep/WebFetch) for file operations; use this tool only when no equivalent specialized tool exists or for shell-specific operations like building, testing, git, or package management.` | 已有 |
| T-glob-01 | Glob 根據樣式找檔案，優先於 bash find 進行檔名搜尋。 | A `crates/oh-my-moda-agent/src/tool/glob.rs:22-24` | description：`Find files matching a glob pattern. Prefer over bash find/glob for filename searching.` | `Find files matching a glob pattern. Prefer over bash find for filename searching.` | 已有 |
| T-grep-01 | Grep 在檔案內容中搜尋符合正規表示式的內容，優先於 bash grep 進行內容搜尋。 | A `crates/oh-my-moda-agent/src/tool/grep.rs:79-81` | description：`Search for content matching a regular expression in files. Prefer over bash grep for content searching.` | `Search for content matching a regular expression in files. Prefer over bash grep for content searching.` | 已有 |
| T-webfetch-01 | WebFetch 從 URL 下載內容，優先於 bash curl/wget 進行網路請求。 | A `crates/oh-my-moda-agent/src/tool/webfetch.rs:60-62` | description：`Download content from a URL. Prefer over bash curl/wget for web requests.` | `Download content from a URL. Prefer over bash curl/wget for web requests.` | 已有 |
| T-todo-01 | todowrite 建立、列出、標記完成、移除目前會話的待辦項目；只用於複雜的多步驟任務；單一步驟、簡單修改或純問答不要使用；更新清單的呼叫與下一步的工具呼叫放在同一次回應；`operation` 每次都要帶；`mark_complete`、`remove` 要帶 `create` 結果中的 `id`。 | A `crates/oh-my-moda-agent/src/tool/todo.rs:71-73` + 省呼叫要點 e（handoff/OMMD-fewer-model-calls-lead.md） | description：`Create, list, mark complete, or remove todo items for the current session (REQ-241).`；schema 的四段說明為中文（content、id、status）；`required` 為 `["content", "operation"]`。 | `Create, list, mark complete, or remove todo items for the current session. Use only for complex multi-step tasks; not for single steps, simple edits, or pure Q&A. Update the todo list and the next tool call in the same response. `operation` is required; `mark_complete`/`remove` carry the id from `create`.` | 採用（lead 要點 e；schema 說明改英文，邏輯不變） |
| T-agent-01 | Agent 啟動新代理處理複雜多步驟工作，各代理類型有特定能力與可用工具；子代理在獨立內容視窗中執行，完成後只回傳結果給主對話。 | A `crates/oh-my-moda-agent/src/tool/agent.rs:203-205`；B https://code.claude.com/docs/en/sub-agents | description：`Launch a new agent to handle complex, multi-step tasks. Each agent type has specific capabilities and tools available to it.`；schema 有 description、prompt、subagent_type（enum）、model、effort、isolation（worktree／remote）。 | `Launch a new agent to handle complex, multi-step tasks. Each agent type has specific capabilities and tools available to it.` | 已有 |
| T-sendmessage-01 | SendMessage 將訊息傳送給子代理（by subagent ID）。 | A `crates/oh-my-moda-agent/src/tool/sendmessage.rs:29-31`；B https://code.claude.com/docs/en/cross-session-messaging.md | description：`Send a message to a subagent`；schema 需要 subagent_id 與 message。 | `Send a message to a subagent.` | 已有 |
| T-skill-01 | Skill 載入技能：一個特定任務的指令集合。先檢視可用技能清單，任務吻合時先呼叫此工具；只使用清單中的名稱或使用者明確輸入的名稱；`args` 選擇性傳遞引數；載入後遵循其指示。 | A `crates/oh-my-moda-agent/src/tool/skill.rs:25-30` | DESCRIPTION：`Load a skill: a packaged set of instructions for a particular kind of task. ... First check the list of available skills in the conversation. When the task matches one, call this tool before starting the work. ... Only use a name from that list, or a name the user typed explicitly...` | `Load a skill: a packaged set of instructions for a particular kind of task. First check the list of available skills in the conversation. When the task matches one, call this tool before starting the work. Only use a name from that list, or a name the user typed explicitly. `args` optionally passes arguments to the skill. After the skill loads, its instructions follow the tool result; follow them.` | 已有 |
| T-memory-01 | memory 將目前對話中的關鍵決策持續化為專案記憶目錄中的記憶檔案，並更新 MEMORY.md 索引。 | A `crates/oh-my-moda-agent/src/tool/memory.rs:334-336` | description：`Persist key decisions from the current conversation as a memory file in the project's memory directory, and update the MEMORY.md index.`；schema 需要 conversation。 | `Persist key decisions from the current conversation as a memory file in the project's memory directory, and update the MEMORY.md index.` | 已有 |
| T-enter_plan_mode-01 | EnterPlanMode 進入計劃模式：讓模型在不做變更的情況下探索與建立計劃；唯讀工具與唯讀 Bash 正常執行，其他可變更狀態的工具被封鎖，除了該會話的計劃檔與暫存目錄的寫入；透過 ExitPlanMode 提出計劃並取得核准後才做變更。 | A `crates/oh-my-moda-agent/src/tool/enter_plan_mode.rs:24-26`；B https://code.claude.com/docs/en/permission-modes.md | description：`Enter plan mode: allows model to explore and create plans without making changes`；invoke 結果：`Plan mode enabled. Read-only tools and read-only Bash commands run normally. Write, Edit and other tools that can change state are blocked, except writes to this session's plan file and scratchpad directory.` | `Enter plan mode: allows model to explore and create plans without making changes.` | 已有 |
| T-exit_plan_mode-01 | ExitPlanMode 離開計劃模式：將計劃提交核准；核准後會話切換到選定的權限模式。 | A `crates/oh-my-moda-agent/src/tool/exit_plan_mode.rs:139-141`；B https://code.claude.com/docs/en/permission-modes.md | description：`Exit plan mode: submit your plan for approval. After approval, the session will switch to the selected permission mode.`；schema 需要 plan。 | `Exit plan mode: submit your plan for approval. After approval, the session will switch to the selected permission mode.` | 已有 |
| T-enter_worktree-01 | EnterWorktree 進入或建立 git worktree：提供 `name` 在 `.claude/worktrees/` 下建新 worktree（分支為 `worktree-<name>`），或提供 `path` 切換現有 worktree。 | A `crates/oh-my-moda-agent/src/tool/enter_worktree_tool.rs:159-161`；B https://code.claude.com/docs/en/worktrees.md | description：`Enter or create a git worktree. Provide \`name\` to create a new worktree under \`.claude/worktrees/\`, or \`path\` to switch to an existing worktree.` | `Enter or create a git worktree. Provide `name` to create a new worktree under `.claude/worktrees/`, or `path` to switch to an existing worktree.` | 已有 |
| T-exit_worktree-01 | ExitWorktree 離開會話進入的 git worktree 並回到原始目錄；僅在使用者要求離開時使用；`action: "keep"` 保留 worktree 與分支；`action: "remove"` 刪除兩者；以 `path` 進入的 worktree 僅可保留；有未提交檔案、非原始分支的提交或背景任務時，`remove` 會被拒絕除非 `discard_changes` 為 true，且必須先向使用者確認。 | A `crates/oh-my-moda-agent/src/tool/exit_worktree_tool.rs:262-269`；B https://code.claude.com/docs/en/worktrees.md | description：`Exit the git worktree this session entered and return to the original working directory. Use this only when the user asks to leave the worktree. \`action: \"keep\"\` keeps the worktree and its branch; \`action: \"remove\"\` deletes both. ...` | `Exit the git worktree this session entered and return to the original working directory. Use this only when the user asks to leave the worktree. `action: "keep"` keeps the worktree and its branch; `action: "remove"` deletes both. A worktree entered with `path` can only be kept. If the worktree has uncommitted files, commits that are not on the original branch, or running background tasks, `remove` is refused unless `discard_changes` is true: confirm with the user before setting it, because the work is lost permanently.` | 已有 |
| T-structured_output-01 | StructuredOutput 用來以要求的結構化格式回傳最終回應；必須在回應結尾正確呼叫一次；不符 schema 累計達 5 次即結束回合（與 Claude Code 相同）。僅在 `-p` 搭配 `--json-schema` 時由 CLI 登記；子代理沒有此工具。 | A `crates/oh-my-moda-agent/src/tool/structured_output.rs:12-13`；SA-310／REQ-019 | DESCRIPTION：`Use this tool to return your final response in the requested structured format. You MUST call this tool exactly once at the end of your response to provide the structured output.`；`MAX_ATTEMPTS: 5`。 | `Use this tool to return your final response in the requested structured format. You MUST call this tool exactly once at the end of your response to provide the structured output.` | 已有 |
| T-mcp_server-01 | McpServerTool 執行已連線 MCP 伺服器的工具；工具名稱為 `mcp__<server>__<tool>`；description 與 inputSchema 取自 tools/list；呼叫走 MCP session；`isError: true` 時回報錯誤。 | A `crates/oh-my-moda-agent/src/tool/mcp/server_tool.rs:35-43`；B https://code.claude.com/docs/en/mcp.md | description：來自 `self.tool.definition.get("description")`（伺服器提供）；input_schema 來自 inputSchema；`read_only_hint` 來自 `annotations.readOnlyHint`，未宣告視為會變更內容。 | `Calls a tool exposed by a connected MCP server. Tool name is `mcp__<server>__<tool>`; description and input schema come from the server's tools/list.` | 已有 |
| T-mcp_list_resources-01 | ListMcpResourcesTool 列出已連線 MCP 伺服器公開的資源；每筆資源帶 `server` 欄位；可選 `server` 參數只列特定伺服器。 | A `crates/oh-my-moda-agent/src/tool/mcp/resources.rs:44-52` | description：`Lists resources exposed by connected MCP servers. Each resource carries a 'server' field naming its server.`；`read_only_hint: true`。 | `Lists resources exposed by connected MCP servers. Each resource carries a 'server' field naming its server.` | 已有 |
| T-mcp_read_resource-01 | ReadMcpResourceTool 讀取特定 MCP 資源，由伺服器名稱與資源 URI 識別；需要 `server` 與 `uri`。 | A `crates/oh-my-moda-agent/src/tool/mcp/resources.rs:94-101` | description：`Reads a specific MCP resource, identified by server name and resource URI.`；`read_only_hint: true`；schema 需要 `server` 與 `uri`。 | `Reads a specific MCP resource, identified by server name and resource URI.` | 已有 |

## 與 ommd 既有文字互相矛盾的項目

1. `core_system_prompt.rs` 目前把 `(REQ-237)`、`(REQ-241)` 送給模型：與本研究「建議改法不含內部單號」及「系統提示既有段落的文字不改」的原則矛盾，應移除這兩個標記。
2. `todo.rs` 的 `input_schema` 四段說明（content、id、status）目前為中文：與「系統提示與工具說明文字用英文」及「建議改法不含內部單號」矛盾；T-todo-01 建議改為英文，保留 `required`、`enum` 與執行邏輯不變。

## 建議實作順序（影響最大的在前）

1. `core_system_prompt.rs`：新增 P-04（互不相依呼叫同一次回應）、P-05（專用工具優於 shell）、P-06（read 預設讀整檔、編輯後不必重讀）、P-07（資訊足夠就動手、不重複已確認的事）、P-03（主動性與確認）；移除 `(REQ-237)`、`(REQ-241)` 標記（lead 要點 a、b、c、c2、d，影響模型呼叫次數）。
2. `tool/read.rs`：補 c、c2 說明。
3. `tool/todo.rs`：改 e 說明（只用於複雜多步驟、同一次回應更新、operation 必填、id 帶回），schema 說明改英文，邏輯不變（lead 要點 e）。
4. 之後依 lead 對本研究文件的審查結果，再增補 P-01～P-02、P-08～P-15 與第 2 部分其餘工具的建議改法。

