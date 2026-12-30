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
| P-01 | Claude Code 是「在終端機執行的代理助理，擅長寫程式，也能處理任何可從命令列完成的工作」；預設語氣未於公開文件逐字說明，由輸出風格改變。 | B https://code.claude.com/docs/en/how-claude-code-works；https://code.claude.com/docs/en/output-styles | system prompt 欄位預設為空（`crates/oh-my-moda-agent/src/loop_.rs:229,265`）；測試中使用 `"You are a helpful assistant."`（`:tests.rs:547`）。無代理身分、無技術語氣規範。 | "You are ommd, a coding agent running in the terminal. Use a concise, direct, professional technical tone. Avoid greetings, apologies, and emotional filler." | 採用 |

### 回應長度與格式（P-02）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-02 | Default 輸出風格先講結果、省略前言；沒有固定句數（1–3 句屬 Concise 風格，非預設）；安全／錯誤資訊仍完整輸出；風格於下一則訊息起生效。 | B https://code.claude.com/docs/en/output-styles | 無輸出風格機制；無 `/output-style`；無 `outputStyle` 設定鍵（參照 REQ-075）。 | "Keep responses concise: lead with the result, omit introductions. Do not promise a fixed sentence count; that belongs to a chosen output style. Output safety and error information in full." | 採用（移除未經來源證實的「1–3 句」） |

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
| P-08 | CLAUDE.md 儲存專案特定的指令、慣例與脈絡，讓代理每個會話都知道；自訂輸出風格可設 `keep-coding-instructions: true` 保留內建軟體工程指令；格式化由 hook 處理，而非輸出風格保證。 | B https://code.claude.com/docs/en/how-claude-code-works；https://code.claude.com/docs/en/memory；https://code.claude.com/docs/en/output-styles | 無程式碼慣例偵測；無 lint／format 感知；AGENTS.md 載入機制參照 REQ-008（ommd 故意讀 AGENTS.md 而非 CLAUDE.md，產品例外）。 | "Follow the project's existing code conventions (indentation, naming) when suggesting code changes. Do not auto-format; formatting is handled by hooks or user commands. Ask the user when unsure." | 另案（需要改程式：程式碼慣例偵測與 lint/format 感知，非純提示文字；對應 REQ-242） |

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
| P-11 | 預設提示詞包含安全規則；權限系統的 deny 規則在所有模式（含 BypassPermissions）下生效；設定解析失敗時 fail-closed。公開文件未逐字列出具體拒絕清單，不得自行編列命令黑名單。 | B https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts；https://code.claude.com/docs/en/permissions | `denyRead` 軟檢查（`crates/oh-my-moda-agent/src/loop_.rs:427-440`，行號需重新 rg 確認）；`permission_gate` 回傳 Allow／Deny／NeedsPrompt；settings 解析失敗時 fail-closed（FR-153-12/15）。無「不得產生會造成系統破壞的指令」規範；無對不安全請求的明確拒絕語義。 | "Refuse unsafe requests and explain why. Deny rules apply in all permission modes, including BypassPermissions. Do not invent a command blacklist not present in the documented deny rules." | 採用（移除未經來源證實的具體指令黑名單） |

### 如實回報結果（P-12）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-12 | 工具結果如實回報給使用者與模型；不隱藏錯誤、不偽造成功。模型應根據工具結果決定下一步。 | B https://code.claude.com/docs/en/how-claude-code-works（代理循環） | 工具結果由迴圈回傳；無額外系統提示規範「如實回報」。 | "Report tool results truthfully: do not hide errors or fabricate success. Base the next step on the actual tool result." | 採用 |

### 環境資訊注入（P-13）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-13 | system prompt 中嵌入每使用者／每機段落（cwd、環境資訊、memory paths、git status、auto memory 位置）；`--exclude-dynamic-system-prompt-sections` 將這些段落移入第一則 user message，僅於預設 system prompt 適用。 | B https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts；https://code.claude.com/docs/en/cli-reference | 無環境資訊注入機制；`cwd` 僅於 `permission_gate` 用於 deny_read 比對（`loop_.rs:422`）；無平台／日期／git 狀態注入。 | "Inject environment info at session start: absolute cwd, platform (OS/arch), current date, git status (branch/uncommitted changes). Optionally move these into the first user message via `--exclude-dynamic-system-prompt-sections`." | 另案（需要改程式：環境資訊注入機制，非純提示文字；對應 REQ-238） |

### 子代理（P-14）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-14 | 子代理在獨立內容視窗中執行，有自訂 system prompt、特定工具存取、與主會話的權限規則；子代理收到自己的 system prompt 加上基本環境細節（如工作目錄），而非主代理 system prompt；fork 子代理繼承父對話與 system prompt；非 fork 子代理不看對話歷史、已載入技能、已讀檔案。 | B https://code.claude.com/docs/en/sub-agents | 內建代理類型 `default`，prompt `"You are a helpful AI assistant."`，`tools: vec![]`，`default_isolation: None`（`crates/oh-my-moda-agent/src/subagent.rs:134-140`）；`Agent` 工具 schema 有 `isolation: worktree` 但 `worktree_path` 從未被設定（REQ-189）。 | "Subagent system prompt: consistent with the main agent (tone, conciseness, tool-use policy) but explicitly marked as a subagent. Subagents do not inherit user memory context by default unless passed explicitly. Tools and permissions inherit the main session." | 另案（需要改程式：子代理提示與工具存取，非純提示文字；對應 REQ-239） |

### 長對話與摘要（P-15）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-15 | 內容視窗滿時自動壓縮成摘要；詳細指令從早期對話可能遺失；持久規則放在 CLAUDE.md；`/context` 查看視窗使用；compact 後可重新載入內容。 | B https://code.claude.com/docs/en/how-claude-code-works；https://code.claude.com/docs/en/context-window | ommd 無自動壓縮摘要機制（參照 REQ-310）；無 `/context`。 | "When context fills up, summarize the conversation keeping requests and key code snippets; early detailed instructions may be lost. Put persistent rules in CLAUDE.md." | 另案（需要改程式：自動壓縮摘要／context 使用，非純提示文字；對應 REQ-310） |

## 第 2 部分：工具說明

Session 內實際可見的 Claude Code 內建工具名稱（來自官方文件 tools-reference，2026-12-30 讀取，即 source A 的工具說明來源）：Read、Write、Edit、Bash、Glob、Grep、WebFetch、TodoWrite、Agent、SendMessage、Skill、EnterPlanMode、ExitPlanMode、EnterWorktree、ExitWorktree、ListMcpResourcesTool、ReadMcpResourceTool，以及 MCP 伺服器動態工具 `mcp__<server>__<tool>`。ommd 尚有 memory、StructuredOutput、create/list/get/terminate_subagent 等 ommd 專屬工具，Claude Code 中無直接對應（判「不適用」）。

各列的「Claude Code 指引」摘自該工具在 Claude Code 中的實際說明（source A；關鍵字為該說明中可原樣找到的英文片語，≤10 個字）；「ommd 現況」為 ommd 程式碼中該工具的 `description()` 與 `input_schema`（以目前 main `rg -n 'fn description'` 確認的檔案:行號）。一個工具通常會有多列；只有一列時表示該工具說明只有一句。

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| T-read-01 | Reads the contents of files; takes a file path and returns the contents with line numbers. | A "Reads the contents of files", "line numbers" | read.rs:24-30：`Read the contents of a text file. ... Each line is returned as its line number, a tab, then the line content.` | 無需改動（現況已涵蓋：回傳內容與行號） | 已有 |
| T-read-02 | One Read call returns up to a token limit; larger files are read in pages with `offset` and `limit`; a PARTIAL view notice tells how much was received and how to read more. | A "offset and limit", "PARTIAL view" | read.rs:24-30：`By default the whole file is read. If it is too long, the first page is returned with a PARTIAL view notice that gives the offset and limit for the next page.` | 無需改動（現況已涵蓋：預設讀整檔、PARTIAL view 與 offset/limit） | 已有 |
| T-read-03 | Whole file over 256 KB, or an `offset`/`limit` read over the token limit → error telling it to read a portion with `offset` and `limit`, or search specific content with Grep instead. | A "256 KB", "offset and limit" | read.rs:24-30：`Files over 256 KB must be read with offset and limit.` | 無需改動（現況已涵蓋：256 KB 必須用 offset/limit） | 已有 |
| T-read-04 | Read also reads images (PNG/JPEG/GIF/WebP up to 128 MB), short PDFs whole, PDFs over 10 pages via `pages` param, Jupyter notebooks; refuses binary files such as .xlsx/.parquet/.zip. | A "images", "PDFs", "notebooks" | read.rs:24-30：description 僅提文字檔，未提圖片／PDF／筆記本／二進位拒絕。 | 補充說明可讀圖片、PDF、Jupyter 筆記本，以及拒絕二進位檔案。 | 另案（ommd read 行為差異，需 SA 評估） |
| T-write-01 | Creates or overwrites files; the Write tool creates a new file or overwrites an existing one with the full content provided. Some models/files require reading an existing file before overwriting. | A "Creates or overwrites files", "full content provided" | write.rs:23-25：`Create or overwrite a file with the given content. Prefer over bash redirection/tee for file writing.` | 無需改動（現況已涵蓋：建立或覆寫，並優先於 shell 重導向） | 已有 |
| T-edit-01 | The Edit tool performs exact string replacement: takes `old_string` and `new_string` and replaces the first with the second. `old_string` must appear exactly once (uniqueness); when it appears more than once, supply a longer string with more context or set `replace_all: true`. Read-before-edit check applies. | A "exact string replacement", "uniqueness", "replace_all" | edit.rs:23-25：`Replace a specific string in a file with another string. Prefer over bash sed ... old_string must be unique; otherwise provide more context or set replace_all to true. old_string must be copied verbatim, without line numbers.` | 無需改動（現況已涵蓋：精確取代、唯一性、replace_all、逐字複製不含行號） | 已有 |
| T-bash-01 | Executes shell commands in your environment. Separate commands don't share a shell process, so only some state persists between them: `cd` carries over only from a foreground command exiting 0 inside the project directory (otherwise reset to project dir); environment variables don't persist; non-interactive shell. Timeout: `BASH_DEFAULT_TIMEOUT_MS` (2 min default), `BASH_MAX_TIMEOUT_MS` (10 min ceiling). | A "Separate commands don't share a shell process", "BASH_DEFAULT_TIMEOUT_MS", "working directory do not carry over" | bash/about.rs:7-9 + bash.rs:209-216：`Executes a bash command. Each command runs in a new shell: variables, functions and the working directory do not carry over... Prefer specialized tools ... use bash only when no equivalent specialized tool exists ... building, testing, git, or package management.` | 無需改動（現況已涵蓋：新 shell、狀態不延續、專用工具優先、shell 特有操作） | 已有 |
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



## 與 ommd 既有文字互相矛盾的項目

1. `core_system_prompt.rs` 目前把 `(REQ-237)`、`(REQ-241)` 送給模型：與本研究「建議改法不含內部單號」及「系統提示既有段落的文字不改」的原則矛盾，應移除這兩個標記。
2. `todo.rs` 的 `input_schema` 四段說明（content、id、status）目前為中文：與「系統提示與工具說明文字用英文」及「建議改法不含內部單號」矛盾；T-todo-01 建議改為英文，保留 `required`、`enum` 與執行邏輯不變。

## 建議實作順序（影響最大的在前）

1. `core_system_prompt.rs`：新增 P-04（互不相依呼叫同一次回應）、P-05（專用工具優於 shell）、P-06（read 預設讀整檔、編輯後不必重讀）、P-07（資訊足夠就動手、不重複已確認的事）、P-03（主動性與確認）；移除 `(REQ-237)`、`(REQ-241)` 標記（lead 要點 a、b、c、c2、d，影響模型呼叫次數）。
2. `tool/read.rs`：補 c、c2 說明。
3. `tool/todo.rs`：改 e 說明（只用於複雜多步驟、同一次回應更新、operation 必填、id 帶回），schema 說明改英文，邏輯不變（lead 要點 e）。
4. 之後依 lead 對本研究文件的審查結果，再增補 P-01～P-02、P-08～P-15 與第 2 部分其餘工具的建議改法。

