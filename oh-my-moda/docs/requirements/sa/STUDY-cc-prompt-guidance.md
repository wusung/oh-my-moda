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

第 1 批（Bash、Read、Edit、Write）：來源 A 為我 session 內收到的 Claude Code 工具定義（`description` 與參數說明），不在 repo 檔案中，不引用官方網頁。每列一句指引；關鍵字從 Claude Code 工具定義原樣複製（≤10 個英文字）；「ommd 現況」讀 ommd 檔案並貼目前英文句子與檔案:行號；ommd 沒有等同句子則判「採用」並補英文句子，無該功能則判「不適用」。這一批的判定不應該全部相同。

Session 內實際可見的工具名稱（來自我收到的工具清單，非官方清單）：read、write、edit、bash、glob、grep、webfetch、todowrite、Agent、sendmessage、skill、memory、EnterPlanMode、ExitPlanMode、EnterWorktreeTool、ExitWorktreeTool、StructuredOutput、create_subagent、list_subagents、get_subagent、terminate_subagent，以及 MCP 動態工具 `mcp__<server>__<tool>`。

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| T-bash-01 | 用絕對路徑，不靠 `cd`。 | A "Prefer absolute paths" | sa session 未見，lead session 有。ommd bash/about.rs:7 只說「Each command runs in a new shell...working directory do not carry over」，未提絕對路徑。 | "Use absolute paths for file operations; do not rely on `cd` carrying over between commands." | 採用 |
| T-bash-02 | 命令輸出是給模型看的，使用者不一定看得到；需要的結果要寫在回覆。 | A "not reliably to the user" | sa session 未見，lead session 有。ommd bash/about.rs:7 未提輸出對象。 | "Bash command output goes to the model, not reliably to the user; write needed results in your response." | 採用 |
| T-bash-03 | 說明前景逾時的預設與上限。 | A "for a foreground command" | sa session 未見，lead session 有。ommd bash.rs:249-250：`"description": "Background timeout in milliseconds (maximum 2 hours). Only applies when \`run_in_background\` is true. Foreground timeout is unchanged (OMMD_BASH_TIMEOUT_SECS)."` | "Foreground timeout uses OMMD_BASH_TIMEOUT_SECS; state the default and ceiling." | 採用，寫實際值 |
| T-bash-04 | 背景命令結束時會通知，不要反覆讀輸出檔。 | A "do not poll its output file" | sa session 未見，lead session 有。ommd bash.rs:242-243：`"description": "...the model can read the output file to check progress."` 反而鼓勵讀輸出檔。 | "Background command completion is notified; do not poll its output file." | 採用，並改掉現有「can read the output file to check progress」 |
| T-bash-05 | 不用長時間的前景 `sleep` 等待。 | A "not a long foreground" | sa session 未見，lead session 有。ommd bash/about.rs:7 未提 sleep。 | "Do not use a long foreground `sleep` to wait." | 採用 |
| T-bash-06 | 不用 git 的互動式旗標（`-i`）。 | A "Interactive flags" | sa session 未見，lead session 有。ommd bash/about.rs:7 未提互動式旗標。 | "Do not use interactive flags such as `git -i`." | 採用 |
| T-bash-07 | GitHub 操作用 `gh`。 | A "for GitHub operations" | sa session 未見，lead session 有。ommd bash/about.rs:7 未提 `gh`。 | "Use `gh` for GitHub operations." | 採用 |
| T-bash-08 | 使用者要求時才 commit 或 push；在預設分支時先開分支。 | A "only when the user asks" | sa session 未見，lead session 有。ommd bash/about.rs:7 未提 commit/push。 | "Commit or push only when the user asks; on the default branch, create a branch first." | 採用 |
| T-bash-09 | 不 commit 可能含機密的檔案；使用者指定時先警告。 | A "likely contain secrets" | sa session 未見，lead session 有。ommd bash/about.rs:7 未提機密檔案。 | "Do not commit files that likely contain secrets; warn the user when specified." | 採用 |
| T-bash-10 | `description` 參數：用白話說明命令。 | A "in active voice" | 不適用（ommd 沒有此參數）。ommd bash.rs:220-223 只有 `command` 參數，無 `description` 參數。 | N/A（ommd 無此參數） | 不適用（ommd 沒有此參數），列為另案 |
| T-read-01 | 路徑用絕對路徑。 | A "must be an absolute path" | sa session 未見，lead session 有。ommd read.rs:44：`"description": "The file path to read"`；read.rs:71 用 `Path::new(path)` 直接開啟，相對路徑可用。 | "Prefer absolute paths for read; relative paths are resolved against the current working directory." | 採用，寫「prefer」 |
| T-read-02 | 已知需要哪一段時只讀那一段。 | A "only read that part" | sa session 未見，lead session 有。ommd read.rs:49-54 有 offset/limit 參數。 | "Only read the part you need when you know which section. Read the whole file at once; do not split into many small segments." | 採用，同時寫「一次讀足，不要分成許多小段」 |
| T-read-03 | 剛編輯過的檔案不必重讀確認。 | A "Do NOT re-read a file" | sa session 未見，lead session 有。ommd read.rs:24-30 未提編輯後不必重讀。 | "Do not re-read a file just edited to confirm; edit failure is reported by the tool." | 採用；Edit 失敗確實會回錯誤（edit.rs:56-74） |
| T-read-04 | 圖片、PDF、notebook 的讀法。 | A "presents them visually" | sa session 未見，lead session 有。ommd read.rs:24-30 只提文字檔，未提圖片／PDF／筆記本。 | N/A（ommd 不支援） | 不適用（ommd 不支援圖片／PDF／筆記本讀取） |
| T-read-05 | 讀目錄、不存在或空的檔案時得到錯誤或提示。 | A "an error or system reminder" | sa session 未見，lead session 有。ommd read.rs:71-73：`File does not exist: {}`。 | "Reading a directory, non-existent, or empty file returns an error or system reminder." | 採用（已有錯誤回報） |
| T-edit-01 | 編輯前必須先讀過該檔。 | A "must Read the file" | sa session 未見，lead session 有。ommd edit.rs 無強制讀檔；read_fence.rs:18-20 預設放行。 | "Read the file before editing it." | 採用（ommd 未強制讀檔，需補強制） |
| T-edit-02 | `old_string` 要完全相符，含縮排。 | A "including indentation" | sa session 未見，lead session 有。ommd edit.rs:24-25 只說「copied verbatim, without line numbers」，未提縮排。 | "old_string must match exactly, including indentation." | 採用；ommd 只寫 verbatim，沒有提縮排 |
| T-edit-03 | 不唯一時會失敗；用 `replace_all` 取代每一處。 | A "replaces every occurrence" | sa session 未見，lead session 有。ommd edit.rs:45：`"description": "Replace all occurrences of old_string (default false)"`。 | N/A（現況已涵蓋） | 已有 |
| T-edit-04 | 去掉讀檔結果的行號前綴。 | A "Strip the Read line prefix" | sa session 未見，lead session 有。ommd read.rs:26-27：`never include them in the edit tool's old_string or new_string`。 | N/A（現況已涵蓋：不得在 edit old_string／new_string 中包含行號） | 已有 |
| T-write-01 | 用於新檔或整份取代；部分修改用 Edit。 | A "For partial changes" | sa session 未見，lead session 有。ommd write.rs:23-25：`Create or overwrite a file with the given content.` | "Use Write for new files or full replacement; use Edit for partial changes." | 採用 |
| T-write-02 | 覆寫沒讀過的既有檔案會失敗。 | A "Overwriting an existing file" | sa session 未見，lead session 有。ommd write.rs:48-64 直接 `fs::write`，無讀檔檢查。 | N/A（ommd 不強制） | 先查 ommd 是否強制 → 不強制，列為另案 |

## 與 ommd 既有文字互相矛盾的項目

1. `core_system_prompt.rs` 目前把 `(REQ-237)`、`(REQ-241)` 送給模型：與本研究「建議改法不含內部單號」及「系統提示既有段落的文字不改」的原則矛盾，應移除這兩個標記。
2. `todo.rs` 的 `input_schema` 四段說明（content、id、status）目前為中文：與「系統提示與工具說明文字用英文」及「建議改法不含內部單號」矛盾；T-todo-01 建議改為英文，保留 `required`、`enum` 與執行邏輯不變。

## 建議實作順序（影響最大的在前）

1. `core_system_prompt.rs`：新增 P-04（互不相依呼叫同一次回應）、P-05（專用工具優於 shell）、P-06（read 預設讀整檔、編輯後不必重讀）、P-07（資訊足夠就動手、不重複已確認的事）、P-03（主動性與確認）；移除 `(REQ-237)`、`(REQ-241)` 標記（lead 要點 a、b、c、c2、d，影響模型呼叫次數）。
2. `tool/read.rs`：補 c、c2 說明（已知段落才指定範圍；編輯後不必重讀）。
3. `tool/todo.rs`：改 e 說明（只用於複雜多步驟、同一次回應更新、operation 必填、id 帶回），schema 說明改英文，邏輯不變（lead 要點 e）。
4. 之後依 lead 對本研究文件的審查結果，再增補 P-01～P-02、P-08～P-15 與第 2 部分其餘工具的建議改法。



