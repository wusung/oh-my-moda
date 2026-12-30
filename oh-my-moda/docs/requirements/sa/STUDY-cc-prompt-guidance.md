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
- `crates/oh-my-moda-agent/src/core_system_prompt.rs`（REQ-237：身分、語氣、長度、主動性）
- `crates/oh-my-moda-agent/src/tool_usage_policy.rs`（REQ-240：專用工具優於 bash）
- `crates/oh-my-moda-agent/src/git_pr_flow.rs`（REQ-243：git／PR 流程，禁止 force push）
- `crates/oh-my-moda-agent/src/environment_injection.rs`（REQ-238：環境資訊注入）
- `crates/oh-my-moda-agent/src/code_conventions/prompt.rs`（REQ-242：程式碼慣例）
- `crates/oh-my-moda-agent/src/tool/*.rs` 的 `description()` 與 `input_schema`
- 子代理、輸出風格在各 REQ 與對應模組加入提示。

`core_system_prompt.rs` 目前把 `(REQ-237)`、`(REQ-241)` 送給模型；`tool_usage_policy.rs` 有 `(REQ-240)`，`git_pr_flow.rs` 有 `(REQ-243)`，`environment_injection.rs` 有 `(REQ-238)`，`code_conventions/prompt.rs` 有 `(REQ-242)`，以上內部單號皆列為要移除的項目。

## 第 1 部分：系統提示

### 身分與語氣（P-01）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-01 | 身分：與使用者一起達成目標的代理，過程中自行判斷 | A "using your own judgment" | core_system_prompt.rs:21-25：`You are ommd, an AI assistant running in the terminal. You are skilled at programming and at any task that can be done from the command line.` | 無需改動（現況已涵蓋身分指引） | 已有 |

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
| P-04 | 互不相依的工具呼叫全部放在同一次回應；需要前一個結果的呼叫才等待。 | A claude session system prompt（關鍵字：independent tool calls same response） | `agent.rs:601-610`：自訂輸出風格會拿掉 `core_system_prompt()`，`tool_usage_policy()` 仍會送出，子代理也會收到；放在 `tool_usage_policy.rs` 涵蓋最廣。 | "Send independent tool calls together in one response: file reads, searches, and git queries such as status, diff, and log. Wait for a result only when a later call needs it." 放在 `tool_usage_policy.rs`，不重複於 bash 說明。 | 採用 |
| P-05 | 有合適的專用工具時，優於 shell 指令。 | A claude session system prompt（關鍵字：dedicated tool instead of shell） | tool_usage_policy.rs:15-27：`Tool usage policy (REQ-240): - Prefer dedicated tools over bash for file and network operations. - Read a file: use the read tool, not bash cat. ... Build, test, git, and package-management operations may use bash (no equivalent dedicated tool exists).` | 無需改動（現況已涵蓋；不在 bash 說明重複） | 已有 |
| P-06 | Read 預設讀整檔；已知需要哪一段時才只讀那一段；剛編輯過的檔不必重讀來確認，編輯失敗時工具會回報錯誤。 | A claude session system prompt（關鍵字：read whole file offset limit） | read 說明有「預設讀整檔」（read.rs:28）；「編輯後不必重讀」在 T-read-02／T-read-03 與 read 工具說明，不另加系統提示。 | 見 T-read-02（整檔讀一次／已知段落才指定範圍）、T-read-03（編輯後不必重讀確認）。本列不另加系統提示句。 | 併入 T-read-02、T-read-03 |

### 資訊足夠就動手，不重複確認已決定的事（P-07）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-07 | 資訊足夠就動手；不重推對話中已確認的事，不重新討論使用者已決定的事。比較選項時給建議，不列出所有可能。 | A claude session system prompt（關鍵字：already established decision；not an exhaustive survey） | 系統提示無此指引。 | "Once you know enough to act, act. Do not re-litigate what the conversation has already established, or reopen a decision the user has made. When comparing options, give a recommendation instead of listing every possibility." | 採用（lead 要點 d） |

### 任務管理（P-09，T-todo-01 補在第 3 批）

P-09 對應 todowrite 工具說明（只用於複雜多步驟任務、同一次回應更新、operation 必填、mark_complete/remove 帶 create id），該列在第 3 批補上（見 D、T-todo-01），此處不另列。

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-10 | commit 與 PR：執行 git 時先讀狀態、檢視變更，再 commit；禁止 force push；推送前確認目標分支與遠端變更；建立 PR 時說明具體技術理由。 | A claude session system prompt（關鍵字：git status；git diff；force push） | git_pr_flow.rs 需整段改寫，見 B。 | "Git and pull requests: Commit or push only when the user asks. If you are on the default branch, create a branch first. Before a commit, run git status, git diff HEAD, and git log --oneline -5 together in one response. Then stage and commit; do not run the same checks again unless files changed. Do not commit files that likely contain secrets. If the user asks for one, warn them first. Before a push, check the target branch and whether the remote has new commits. Never run git push --force or git push -f. Interactive git flags such as git rebase -i and git add -i are not supported. Use gh for GitHub operations. In a pull request, explain the technical reason for the change." 放入 git_pr_flow.rs；不在 bash 說明重複（見 T-bash-06～09）。 | 採用（改寫） |

### 如實回報結果（P-12）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-12 | 如實回報：測試失敗就附輸出說明，略過的步驟要說，已驗證的直接說完成。 | A claude session system prompt（關鍵字：if a step was skipped） | 工具結果由迴圈回傳；無額外系統提示規範「如實回報」。 | "Report outcomes accurately. If a test failed, say so and include the output. If you skipped a step, say which one. When something is done and verified, say so plainly." | 採用，重寫句子 |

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
| P-15 | 內容視窗滿時自動壓縮成摘要；詳細指令從早期對話可能遺失；持久規則放在 CLAUDE.md；`/context` 查看視窗使用。 | B https://code.claude.com/docs/en/how-claude-code-works；https://code.claude.com/docs/en/context-window | compact/prompt.rs:24-35：`summary_request()` 與 `continuation_text()` 產生摘要請求與延續文字；compact/mod.rs:144：`summarize()` 實作自動壓縮；loop_/auto_compact.rs 自動壓縮（主迴圈，子代理不會自動壓縮）。 | 無需改動（現況已涵蓋主迴圈自動壓縮；子代理不自動壓縮，句子不可對子代理成立） | 已有（主迴圈） |

### 引用程式位置與使用者可見性（P-16～P-17）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-16 | 引用程式位置用 `檔案:行號`。 | A "file_path:line_number" | ommd 未見於系統提示句。迴圈回覆不帶行號（read/page.rs 處理讀取，不產行號前綴）。 | "When you point to code, write it as `file_path:line_number`." | 採用（新增） |
| P-17 | 工具以外的文字會顯示給使用者，格式是 Markdown。 | A "Github-flavored markdown" | ommd tool_render.rs:126：REQ-315 markdown，model text rendered with prefix；無「工具以外的文字顯示給使用者」的系統提示句。 | "Text you write outside tool calls is shown to the user and rendered as Markdown." | 採用（新增） |

### 工具拒絕後與變更前確認（P-18～P-19）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-18 | 使用者拒絕工具呼叫時調整做法，不原樣重試。 | A "don't retry verbatim" | 只有部分拒絕訊息寫了 `do not retry it`（`loop_/local_approval.rs:44`、`prompt_answer.rs:62`）；`pre_tool_hook.rs:203`、`prompt_answer.rs:46`、`:137`、`tool_call.rs:214` 都沒有。 | "If a tool call is denied, do not repeat the same call. Change your approach, or explain what you need." | 採用（新增系統提示句） |
| P-19 | 刪除或覆寫前先看目標內容。 | A "look at the target" | core_system_prompt.rs:33-34 已有「Before deleting data or modifying shared or production systems, ask the user for confirmation」；無「look at the target」句。 | "Before you delete or overwrite something, look at what is there." 與現有「刪除資料前確認」並存，不取代。 | 採用（新增，並存） |

### 外部服務、對話變長、hook 回饋（P-20～P-22）

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字／B URL） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| P-20 | 送到外部服務等於公開，刪除後仍可能留存（快取或索引）。 | A "may be cached or indexed" | ommd webfetch.rs:60-62 只說「Download content from a URL」，無外部服務公開／留存警告。 | "Sending content to an external service publishes it; it may be cached or indexed even if later deleted." 放入 `core_system_prompt.rs`。 | 採用（新增） |
| P-21 | 對話變長時會自動摘要並繼續，不必提早收尾。 | A "wrap up early" | compact/mod.rs:144 `summarize()`；loop_/auto_compact.rs 自動壓縮（主迴圈）；子代理不會自動壓縮。現況沒有告訴模型「會自動摘要」。 | "When the conversation gets long, earlier parts are summarized automatically and work continues. Do not stop early for that reason." 只在主會話且自動壓縮開啟時送出（條件同 `loop_/auto_compact.rs:33` 的 `enabled()`）；子代理不送。 | 採用（只限主會話） |
| P-22 | hook 的輸出視為使用者的回饋。 | A "treat hook output as user feedback" | loop_/stop_hook.rs:48：hook 回饋加入 messages，要再請求一次；loop_/denial/：拒絕回饋模型。無「treat hook output as user feedback」系統提示句。 | "Treat output from hooks as feedback from the user." | 採用（新增） |

## 第 2 部分：工具說明

第 1 批（Bash、Read、Edit、Write）：來源 A 為 lead session 收到的 Claude Code 工具定義，關鍵字由 lead 核對；ommd 現況由 sa 查證。每列一句指引；關鍵字從 Claude Code 工具定義原樣複製（≤10 個英文字）；「ommd 現況」讀 ommd 檔案並貼目前英文句子與檔案:行號；ommd 沒有等同句子則判「採用」並補英文句子，無該功能則判「不適用」。這一批的判定不應該全部相同。

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| T-bash-01 | 用絕對路徑，不靠 `cd`。 | A "Prefer absolute paths" | ommd bash/about.rs:7 只說「Each command runs in a new shell...working directory do not carry over」，未提絕對路徑。 | "Use absolute paths for file operations; do not rely on `cd` carrying over between commands." | 採用 |
| T-bash-02 | 命令輸出是給模型看的，使用者不一定看得到；需要的結果要寫在回覆。 | A "not reliably to the user" | ommd bash/about.rs:7 未提輸出對象。 | "Bash command output goes to the model, not reliably to the user; write needed results in your response." | 採用 |
| T-bash-03 | 說明前景逾時的預設與上限。 | A "for a foreground command" | ommd bash.rs:92-105：前景預設 30 秒；bash/migrate.rs:116：逾時會移入背景，不會終止。 | "A command that runs longer than 30 seconds by default (OMMD_BASH_TIMEOUT_SECS) is moved to the background; the result then gives its task_id and output file." 裸模式與停用背景工作時會直接停止，實作時依模式選擇說明。 | 採用 |
| T-bash-04 | 背景命令結束時會通知，不要反覆讀輸出檔。 | A "do not poll its output file" | ommd loop_.rs 的 inject_stopped_background_messages 只在 Stopped 時告知模型，正常結束（Exited）沒有通知。 | "There is no notice when a background command finishes. Continue with other work and read its output file when you need the result." 通知功能由 pm 另立代號，完成後再改這句。 | 另案（功能缺口） |
| T-bash-05 | 不用長時間的前景 `sleep` 等待。 | A "not a long foreground" | ommd bash/about.rs:7 未提 sleep。 | "To wait for a condition, use one command that loops until it holds, instead of checking again in separate calls. A command that starts with `sleep` is stopped at the timeout." | 採用 |
| T-bash-06 | 不用 git 的互動式旗標（`-i`）。 | A "Interactive flags" | ommd bash/about.rs:7 未提互動式旗標；內容已併入 `git_pr_flow.rs`（B 節）。 | "Interactive git flags such as `git rebase -i` and `git add -i` are not supported." 放入 `git_pr_flow.rs`，不在 bash 說明重複。 | 採用（併入 P-10） |
| T-bash-07 | GitHub 操作用 `gh`。 | A "for GitHub operations" | ommd bash/about.rs:7 未提 `gh`；內容已併入 `git_pr_flow.rs`（B 節）。 | "Use `gh` for GitHub operations. In a pull request, explain the technical reason for the change." 放入 `git_pr_flow.rs`。 | 採用（併入 P-10） |
| T-bash-08 | 使用者要求時才 commit 或 push；在預設分支時先開分支。 | A "only when the user asks" | ommd bash/about.rs:7 未提 commit/push；內容已併入 `git_pr_flow.rs`（B 節）。 | "Commit or push only when the user asks. If you are on the default branch, create a branch first." 放入 `git_pr_flow.rs`。 | 採用（併入 P-10） |
| T-bash-09 | 不 commit 可能含機密的檔案；使用者指定時先警告。 | A "likely contain secrets" | ommd bash/about.rs:7 未提機密檔案；內容已併入 `git_pr_flow.rs`（B 節）。 | "Do not commit files that likely contain secrets. If the user asks for one, warn them first." 放入 `git_pr_flow.rs`。 | 採用（併入 P-10） |
| T-bash-10 | `description` 參數：用白話說明命令。 | A "in active voice" | 不適用（ommd 沒有此參數）。ommd bash.rs:220-223 只有 `command` 參數，無 `description` 參數。 | N/A（ommd 無此參數） | 不適用（ommd 沒有此參數），列為另案 |
| T-read-01 | 路徑用絕對路徑。 | A "must be an absolute path" | ommd read.rs:44：`"description": "The file path to read"`；read.rs:71 用 `Path::new(path)` 直接開啟，相對路徑可用。 | "Prefer absolute paths for read; relative paths are resolved against the current working directory." | 採用，寫「prefer」 |
| T-read-02 | 已知需要哪一段時只讀那一段。 | A "only read that part" | ommd read.rs:49-54 有 offset/limit 參數。 | "Read the whole file in one call. When you already know which section you need, read that section in one call instead of many small ranges." | 採用 |
| T-read-03 | 剛編輯過的檔案不必重讀確認。 | A "Do NOT re-read a file" | ommd read.rs:24-30 未提編輯後不必重讀。 | "Do not re-read a file just edited to confirm; edit failure is reported by the tool." | 採用；Edit 失敗確實會回錯誤（edit.rs:56-74） |
| T-read-04 | 圖片、PDF、notebook 的讀法。 | A "presents them visually" | ommd read.rs:24-30 只提文字檔，未提圖片／PDF／筆記本。 | N/A（ommd 不支援） | 不適用（ommd 不支援圖片／PDF／筆記本讀取） |
| T-read-05 | 讀目錄、不存在或空的檔案時得到錯誤或提示。 | A "an error or system reminder" | ommd read/page.rs:46-47 目錄回錯誤、:116 空檔有提示、read.rs:71 不存在回錯誤。 | N/A（行為已有：目錄錯誤、空檔提示、不存在錯誤都有回報） | 已有 |
| T-edit-01 | 編輯前必須先讀過該檔。 | A "must Read the file" | ommd edit.rs 無強制讀檔。read_fence.rs 是 blockReads 圍欄，與「先讀再改」無關，已刪除該引用。 | "Read the file before editing it." | 採用（只加文字）；「強制先讀」與 T-write-02 合併為一個另案，不在 D-336 做 |
| T-edit-02 | `old_string` 要完全相符，含縮排。 | A "including indentation" | ommd edit.rs:24-25 只說「copied verbatim, without line numbers」，未提縮排。 | "old_string must match exactly, including indentation." | 採用；ommd 只寫 verbatim，沒有提縮排 |
| T-edit-03 | 不唯一時會失敗；用 `replace_all` 取代每一處。 | A "replaces every occurrence" | ommd edit.rs:45：`"description": "Replace all occurrences of old_string (default false)"`。 | N/A（現況已涵蓋） | 已有 |
| T-edit-04 | 去掉讀檔結果的行號前綴。 | A "Strip the Read line prefix" | ommd read.rs:26-27：`never include them in the edit tool's old_string or new_string`。 | N/A（現況已涵蓋：不得在 edit old_string／new_string 中包含行號） | 已有 |
| T-write-01 | 用於新檔或整份取代；部分修改用 Edit。 | A "For partial changes" | ommd write.rs:23-25：`Create or overwrite a file with the given content.` | "Use write for new files or full replacement; use edit for partial changes." | 採用 |
| T-write-02 | 覆寫沒讀過的既有檔案會失敗。 | A "Overwriting an existing file" | ommd write.rs:48-64 直接 `fs::write`，無讀檔檢查。 | N/A（ommd 不強制） | 先查 ommd 是否強制 → 不強制，列為另案 |

## 第 3 批：其餘工具（Agent、SendMessage、Skill、計畫模式、worktree、WebFetch、todo、grep／glob、缺失工具）

第 3 批（其餘工具）：來源 A 關鍵字由 lead 從自己 session 的工具定義取出；ommd 現況由 sa 查證（檔案:行號）。每列一句指引，寫自己的英文句子、判定。

| 編號 | Claude Code 指引（摘要） | 來源（A 關鍵字） | ommd 現況（檔案:行號） | 建議改法（ommd 英文文字） | 判定 |
|---|---|---|---|---|---|
| T-agent-01 | 需要跨多個檔案閱讀時交給子代理，主對話只留結論 | `keep the conclusion, not the file dumps` | agent.rs:25-26：`Tool for launching a new agent to handle complex, multi-step tasks.`；agent.rs:394-396：`run_subagent` 會 `await` 子代理執行完成後才回傳，父對話拿到最終結果，中間工具呼叫不直接顯示。 | "For work spanning many files, delegate to a subagent; keep only the conclusion in the main conversation." | 採用 |
| T-agent-02 | 幾次工具呼叫就能完成、或目標已知的查詢自己做 | `a lookup whose target you already know` | agent.rs:361-364：`prompt` 參數為交給子代理的指令；沒有「自己先查」的強制。 | "Do a lookup yourself when the target is already known or only a few tool calls are needed." | 採用；省呼叫重點 |
| T-agent-03 | 子代理只看得到 prompt，要寫清楚目標、已排除的事與範圍 | `the only context it will have` | agent.rs:374-377：`ForwardTarget::AgentType { agent_type, prompt, task_id: None, metadata: None }`；子代理只拿到 prompt。 | "A subagent only sees the prompt you give it: state the goal, what has been ruled out, and the scope clearly." | 採用 |
| T-agent-04 | 已交出去的工作不要自己再做一次 | `don't also run it yourself` | agent.rs:422-428：`run_subagent` 執行完後 `return` 結果，父代理不重複執行。 | "Once a task is delegated to a subagent, do not run it again yourself." | 採用 |
| T-agent-05 | 多個獨立子代理在同一次回應啟動 | `send them in a single message` | agent.rs:422：`return self.run_subagent(...).await`，單一 Agent 呼叫會阻塞到子代理結束；多個 Agent 呼叫在同一次回應是否同時執行，取決於執行階段行程行為，未明文寫在說明。 | "Launch independent subagents in the same response when they do not depend on each other." | 先查：ommd 單一 Agent 呼叫會 `await` 完成；多個同時啟動行為未明文，現況欄已寫出查到結果 |
| T-agent-06 | 子代理的報告使用者看不到，重點要轉述 | `relay what matters` | agent.rs:399-417：`forward_subagent_text` 會把子代理事件轉發到主 sink，加上 `parent_tool_use_id`；使用者可看到子代理輸出，與「看不到」不符。 | 現況：子代理輸出會轉發到主對話顯示，無須額外轉述；若需強調重點，由模型在回覆中說明。 | 已有（行為與指引相反，以 ommd 現況為準） |
| T-agent-07 | 不編造還沒回來的結果 | `Never fabricate or predict` | agent.rs:349-364：`invoke` 會 `await run_subagent` 取得實際結果後才回傳，不編造未回來的結果；無背景執行 Agent。 | "Never fabricate or predict results that have not come back yet." | 不適用（只有前景，無背景 Agent） |
| T-skill-01 | 任務符合清單中的技能時先載入；不猜名稱 | `call this tool first` | skill.rs:25-30：`Load a skill: a packaged set of instructions for a particular kind of task. ... First check the list of available skills ... Only use a name from that list, or a name the user typed explicitly...` | 無需改動（現況已涵蓋：先檢視技能清單，只用清單名稱或使用者輸入名稱） | 已有 |
| T-send-01 | 純文字輸出其他代理看不到，要用工具傳送 | `NOT visible to other agents` | sendmessage.rs:29-31：`Send a message to a subagent`；schema 需要 `subagent_id` 與 `message`；無 `input_schema` 的參數說明文字（只有 `required`）。 | "Use the tool to send a message to another agent; plain text output is not visible to other agents." schema 的 `description` 補上 `subagent_id`、`message` 的參數說明。 | 採用；schema 參數說明待補 |
| T-plan-01 | 做法真的不明確時才進計畫模式；做法清楚就直接動手 | `genuine ambiguity about the right approach` | enter_plan_mode.rs:24-26：`Enter plan mode: allows model to explore and create plans without making changes`。 | "Enter plan mode only when the approach is genuinely ambiguous; if it is clear, act directly." | 採用；省呼叫重點 |
| T-plan-02 | 純研究、讀程式的任務不用計畫模式 | `Research/exploration tasks` | enter_plan_mode.rs:24-26：僅說「explore and create plans without making changes」，未提研究/讀程式免計畫模式。 | 與 T-plan-01 合併成一段文字：「純研究、讀程式的任務不用計畫模式；做法清楚就直接動手。」 | 採用，與 T-plan-01 合併 |
| T-plan-03 | 提交計畫就是請求核准，不要另外問「可以嗎」 | `inherently requests user approval` | exit_plan_mode.rs:139-141：`Exit plan mode: submit your plan for approval. After approval, the session will switch to the selected permission mode.`；schema 需要 `plan`。 | "Submitting a plan is itself a request for approval; do not ask separately whether you may proceed." 放入 `exit_plan_mode.rs` 說明。 | 採用 |
| T-wt-01 | 只有使用者或專案指示明確要求 worktree 時才用；開分支用 git | `ONLY when explicitly instructed` | enter_worktree_tool.rs:159-161：`Enter or create a git worktree. Provide name to create a new worktree under .claude/worktrees/, or path to switch to an existing worktree.` | "Use a worktree only when explicitly instructed by the user or project; create branches with git instead." 放入 `enter_worktree_tool.rs`。 | 採用 |
| T-wt-02 | 使用者要求時才離開；丟棄改動前先確認 | `Do NOT call this proactively` | exit_worktree_tool.rs:262-268：`Exit the git worktree ... Use this only when the user asks to leave the worktree. ... confirm with the user ... because the work is lost permanently.` | 無需改動（現況已涵蓋：只在使用者要求時離開，丟棄改動前先確認） | 已有 |
| T-fetch-01 | 需要登入的網址會失敗，GitHub 內容改用 `gh` | `Fails on authenticated/private URLs` | webfetch.rs:60-62：`Download content from a URL. Prefer over bash curl/wget for web requests.`；invoke 會跟隨重定向，跨主機時不連線並回傳目標網址；未提登入/認證失敗。 | "URLs requiring login will fail; fetch GitHub content with `gh` instead." 放入 `webfetch.rs` 說明。 | 採用 |
| T-fetch-02 | 跨主機轉址、本機網址的處理 | `Cross-host redirects are returned` | webfetch.rs:87-91：跨主機重定向時不連線，回傳 `redirect` 網址與提示，由模型重新呼叫；本機網址（localhost、無點主機名）會被拒絕。 | "Cross-host redirects are returned to you rather than followed; localhost and hostnames without a dot are refused." 只寫 ommd 真的會做的事。 | 採用；現況欄已寫出查到結果 |
| T-todo-01 | 只用於多步驟任務；更新與其他工具同一次送出 | 無（lead session 沒有 TodoWrite），依設計單要點 e 與來源 B | todo.rs:71-73：`Create, list, mark complete, or remove todo items for the current session (REQ-241).`；schema `required: ["content", "operation"]`，`content` 對 `list`/`mark_complete`/`remove` 也是必填，與「只在 create 時填 content」不符。 | `Create, list, mark complete, or remove todo items for the current session. Use only for complex multi-step tasks; not for single steps, simple edits, or pure Q&A. Update the todo list and the next tool call in the same response. `operation` 每次必填；`mark_complete`／`remove` 要帶 `create` 回傳的 `id`。`content` 對所有 operation 皆為必填，列入矛盾項目。 | 採用；schema `required` 含 `content` 讓 list/mark_complete/remove 也得填 content，列入矛盾項目 |
| T-grep-01、T-glob-01 | 搜尋與找檔 | 無（lead session 沒有這兩個工具），用來源 B 的 tools-reference | grep.rs:79-81：`Search for content matching a regular expression...`，`required: ["pattern", "path"]`；glob.rs:22-24：`Find files matching a glob pattern...`，`required: ["pattern"]`，沒有 `path` 參數。 | `grep` 的 `path` 必填、`glob` 沒有 `path` 參數，說明要寫清楚。 | 先查完成；現況欄已寫出查到結果 |

ommd 沒有對應工具的（Monitor、TaskStop、AskUserQuestion、WebSearch、NotebookEdit、排程類），已以 `rg` 確認確實沒有，合併成一列「不適用」，不逐一展開。


1. 系統提示把 `(REQ-237)`、`(REQ-241)`、`(REQ-238)`、`(REQ-240)`、`(REQ-242)`、`(REQ-243)` 送給模型：與本研究「建議改法不含內部單號」及「系統提示既有段落的文字不改」的原則矛盾，應逐一移除；對應檔案：`core_system_prompt.rs`（REQ-237、REQ-241）、`environment_injection.rs`（REQ-238）、`tool_usage_policy.rs`（REQ-240）、`code_conventions/prompt.rs`（REQ-242）、`git_pr_flow.rs`（REQ-243）。
2. `todo.rs` 的 `input_schema` 四段說明（content、id、status）目前為中文：與「系統提示與工具說明文字用英文」及「建議改法不含內部單號」矛盾；T-todo-01 建議改為英文，保留 `required`、`enum` 與執行邏輯不變。

## 建議實作順序（影響最大的在前）

1. `core_system_prompt.rs`：新增 P-04（互不相依呼叫同一次回應、另開區塊）、P-07（資訊足夠就動手、不重複已確認的事）、P-03（主動性與確認）；移除 `(REQ-237)`、`(REQ-241)` 標記；刪除「proactively suggest marking that todo completed」行（C2，由 todowrite 說明規範）；P-20 放入此檔（外部服務公開）。P-06 不另加系統提示句，內容併入 read 工具說明。
2. `tool_usage_policy.rs`：P-04 放在此處（agent.rs:601-610 顯示 child agents 也會收到，涵蓋最廣）；P-05 已涵蓋，無須改動。
3. `git_pr_flow.rs`：P-10 整段改寫（B 節內容），T-bash-06～09 併入此檔，不在 bash 說明重複。
4. `tool/read.rs`：補 c、c2 說明（T-read-02 整檔讀一次／已知段落才指定範圍；T-read-03 編輯後不必重讀確認）。
5. `tool/todo.rs`：改 e 說明（只用於複雜多步驟、同一次回應更新、operation 必填、mark_complete/remove 帶 create id），schema 說明改英文，邏輯不變。
6. `code_conventions/prompt.rs`：第 3 點改為「If the conventions are unclear, follow the style of the surrounding code.」（C3，REQ-242 FR-242-03 一起修訂）。
7. `subagent/builtin.rs`：SUBAGENT_SUFFIX 改英文，意思不變（C4）。
8. 新增系統提示句子：P-16（file_path:line_number）、P-17（Markdown 顯示給使用者）、P-18（工具被拒絕不重複）、P-19（刪除或覆寫前先看內容）、P-21（對話變長自動摘要，只限主會話且 auto_compact enabled()）、P-22（hook 輸出視為使用者回饋）。
9. 之後依 lead 對本研究文件的審查結果，再增補第 2 部分其餘工具的建議改法。



