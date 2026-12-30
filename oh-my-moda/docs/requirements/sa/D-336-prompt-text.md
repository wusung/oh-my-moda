# D-336：送給模型的最終文字（lead 定稿）

依據：`STUDY-cc-prompt-guidance.md`（編號 P-xx、T-xx）。與該文件不同時以本檔為準，理由列在最後一節。
英文區塊逐字使用；swe 不自行改寫。程式路徑都在 `oh-my-moda/crates/oh-my-moda-agent/src/` 之下。

**共同規則**
- 送給模型的文字不得含內部單號（`REQ-`、`D-`、`SA-`）。程式註解裡的單號不動。
- 工具的參數名稱、`required`、`enum`、執行邏輯都不改，只改說明文字。
- 沒有列出的既有句子保留原文。

## 第 1 個 commit：系統提示

### `core_system_prompt.rs`（自訂輸出風格未保留程式指引時不送）

- 標題 `Tone (REQ-237):`、`Length and format (REQ-237):`、`Proactivity (REQ-237):` 去掉 `(REQ-237)`。
- 刪除「When the session has a todo list (REQ-241) and the user finishes work …」整點。
- 其餘不變，最後加（P-07、P-12、P-16、P-19、P-20）：

```text
Working on a task:
- Once you know enough to act, act. Do not work out again what the conversation has already established, or reopen a decision the user has made.
- When comparing options, recommend one instead of listing every possibility.
- Before you delete or overwrite something, look at what is there.
- Content sent to an external service is published; it may stay cached or indexed even after it is deleted.
- Report outcomes accurately. If a test failed, say so and include the output. If you skipped a step, say which one. When something is done and verified, say so plainly.
- When you point to code, write it as `file_path:line_number`.
```

### `tool_usage_policy.rs`（主會話與子代理都送，不受輸出風格影響）

- 標題改 `Tool usage policy:`；在第一點之前加（P-04）：

```text
- Send tool calls that do not depend on each other together in one response: file reads, searches, and git queries such as status, diff, and log. Wait for a result only when a later call needs it.
```

- 最後加（P-18、P-22）：

```text
- If a tool call is denied, do not repeat the same call. Change your approach, or explain what you need.
- Treat output from hooks as feedback from the user.
```

- 新增函式 `pub fn main_session_notes(auto_compact: bool) -> String`，只給主會話（P-17、P-21）。第二點只在 `auto_compact` 為 true 時出現：

```text
Conversation:
- Text you write outside tool calls is shown to the user and rendered as Markdown.
- When the conversation gets long, earlier parts are summarized automatically and work continues. Do not stop early for that reason.
```

- 接線：`agent.rs` 已 800 行，不可增加行數。新增 `pub(crate) fn sections(is_subagent: bool) -> String`（放 `tool_usage_policy.rs`），子代理回 `tool_usage_policy()`，主會話再接一個空行與 `main_session_notes(crate::loop_::auto_compact_enabled())`；`agent.rs:609` 那一行改呼叫 `sections(self.is_subagent)`。`loop_/auto_compact.rs` 的 `enabled()` 由 `loop_` 以 `pub(crate)` 轉出。
- 主會話選了自訂代理而整段取代系統提示時，維持現況（不加這些段落）。

### `git_pr_flow.rs`（整段取代，P-10）

```text
Git and pull requests:
- Commit or push only when the user asks. If you are on the default branch, create a branch first.
- Before you stage or commit, run `git status`, `git diff HEAD`, and `git log --oneline -5` together in one response to review the changes. Then run `git add` and `git commit`; do not repeat the same checks unless files changed.
- Do not commit files that likely contain secrets. If the user asks for one, warn them first.
- Before `git push`, check the target branch and whether the remote has new commits.
- Do not run `git push --force` or `git push -f` on your own. If the user explicitly asks for it, warn them about what will be overwritten first.
- Interactive git flags such as `git rebase -i` and `git add -i` are not supported.
- Use `gh` for GitHub operations. In a PR, explain the technical reason for the change.
```

### 其他

- `environment_injection.rs`：標題去掉 `(REQ-238)`。
- `code_conventions/prompt.rs`：標題去掉 `(REQ-242)`；最後一點改為 `- If the conventions are unclear, follow the style of the surrounding code.`
- `subagent/builtin.rs` 的 `SUBAGENT_SUFFIX`（開頭保留一個空格）：

```text
 You are a subagent. Keep the same professional standards as the main agent in tone, brevity, and tool use. The user's memory is not loaded for you.
```

## 第 2 個 commit：工具說明

### `tool/read.rs`（T-read-01～03）

「By default the whole file is read.」改為：

```text
By default the whole file is read; do that unless you already know which part you need, and then read that part in one call instead of several small ranges.
```

說明結尾加：

```text
Prefer absolute paths. Do not read a file again just to check an edit or write you made: those tools report an error when they fail.
```

### `tool/edit.rs`（T-edit-01、02）

最後一句改為：

```text
old_string must be copied verbatim, including indentation, without line numbers. Read the file before you edit it.
```

### `tool/write.rs`（T-write-01）

結尾加：

```text
Use it for new files or full replacement; use edit to change part of a file.
```

### `tool/bash/about.rs`（T-bash-01～03、05）

`BASH` 與 `SH` 結尾都加：

```text
Prefer absolute paths over cd. The user may not see command output, so put the results they need in your reply.
```

依模式再加一句。可移入背景時（與 `run_in_background` 參數相同的條件）：

```text
A foreground command that passes its time limit (30 seconds by default) is moved to the background, and the result gives its task_id and output_file. A command that starts with sleep is stopped at the limit instead. To wait for a condition, use one command that loops until it holds.
```

裸模式或停用背景工作時：

```text
A command that passes its time limit (30 seconds by default) is stopped. To wait for a condition, use one command that loops until it holds.
```

- 條件與 `tool/bash/migrate.rs:33-43` 相同（裸模式、停用背景、第一個詞是 `sleep` 時不移入背景）。
- 背景命令結束的通知與 `run_in_background` 的說明屬 D-337，本單不改（T-bash-04）。

### `tool/todo.rs`（T-todo-01）

`description()`：

```text
Create, list, mark complete, or remove todo items for the current session. Use it only for complex work with several steps, not for a single step, a simple edit, or a question. Send todo updates in the same response as your next tool calls, and create several items in one response. Always pass operation. For mark_complete and remove, also pass the id returned by create.
```

`input_schema` 的四段說明：

| 參數 | 文字 |
|---|---|
| `content` | `The todo text. Used by create; for other operations pass an empty string.` |
| `operation` | `The operation to perform. Always required.` |
| `id` | `The id returned by create. Required for mark_complete and remove.` |
| `status` | `The initial status for create (default pending).` |

### `tool/agent.rs`（T-agent-01～04、06）

```text
Launch a subagent to handle a complex, multi-step task. Each agent type has its own capabilities and tools. Use one when the answer means reading across many files: you keep the conclusion, not the file contents. When a few tool calls are enough, or you already know where to look, do it yourself. The subagent sees only the prompt you give it, so state the goal, what you have already ruled out, and the scope. Do not repeat work you have delegated. The user may not see the subagent's report, so put what matters in your reply.
```

### 其餘

| 檔案 | 改法 |
|---|---|
| `tool/enter_plan_mode.rs`（T-plan-01、02） | `Enter plan mode: explore and create a plan without making changes. Use it only when the right approach is genuinely unclear. If the approach is clear, start the work. Do not use it for research or for reading code.` |
| `tool/exit_plan_mode.rs`（T-plan-03） | 結尾加 `Submitting the plan already asks the user for approval; do not ask separately.` |
| `tool/enter_worktree_tool.rs`（T-wt-01） | 結尾加 `Use it only when the user or the project instructions ask for a worktree. To create or switch branches, use git.` |
| `tool/webfetch.rs`（T-fetch-01、02） | 結尾加 `Pages that need a login will fail; use gh for GitHub content. A redirect to another host is returned to you instead of being followed.` |
| `tool/sendmessage.rs`（T-send-01） | `Send a message to a subagent. A subagent does not see the text you write in your reply; use this tool to reach it.` |
| `tool/grep.rs`、`tool/glob.rs`（T-grep-01、T-glob-01） | grep 結尾加 `path is required.`；glob 結尾加 `There is no path parameter; put the directory in the pattern.` |

## 第 3 個 commit：統計腳本

`docs/notes/model-call-stat.py`（repo 根），由 `/tmp/lead-336p/stat.py` 整理。只讀指定目錄的 `*.messages.jsonl`，只輸出統計數字，不輸出對話內容。

## 測試

- `core_system_prompt/tests.rs`、`tool_usage_policy/tests.rs`、`git_pr_flow/tests.rs`：每個新增的點各一個斷言，比對能辨識該句的片語。`git_pr_flow` 既有的 `git diff --cached` 與 `Refuse` 斷言改為新文字。
- `sections`：主會話含 `Conversation:`；子代理不含。`main_session_notes(false)` 不含 `summarized automatically`，`true` 含。
- 系統提示各段落與所有內建工具的 `description()`、`input_schema()` 都不含 `REQ-`，也不含中日韓文字。工具清單由 `agent.rs` 的 `get_ommd_default_tools` 取得（互動模式才有計畫模式工具），另加 `SendMessageTool`；不手寫清單。清單中有本檔未列的工具不合格時，停下回報，不自行改寫。先確認改動前這個測試會失敗。
- bash 說明三種情況（一般、裸模式、停用背景工作）各一個斷言。
- `tests/it/test_plan_mode.rs:26`、`:65` 是全文比對，同步更新。`environment_injection/tests.rs`、`agent/tests.rs`、`subagent/builtin/tests.rs`、CLI 的 `sa351_support/mod.rs` 與 `sa351_mcp_instructions.rs` 用到舊標題或舊文字，也要更新。
- 驗收腳本 `tests/acceptance/SA-095.sh:143` 以 `Tone (REQ-237)` 為標記，改為 `Tone`，並確認在新舊兩版都能辨識。`SA-238.sh`、`D-085.sh`、`D-050.sh`、`SA-251.sh` 也逐一核對是否依賴舊文字。

## 與研究文件不同之處

| 編號 | 研究文件 | 定稿 | 理由 |
|---|---|---|---|
| P-10 | 一律不得 force push | 使用者明確要求時先警告再執行 | REQ-243 FR-243-03（PM 裁決 2026-12-20） |
| T-agent-05 | 待查 | 不另寫 | 同一次回應的多個 Agent 是依序執行（`loop_.rs:311`、`loop_/streaming.rs:85`）；可省一次回應，P-04 已涵蓋 |
| T-agent-06 | 已有（使用者看得到） | 採用 | 只有開啟 `forward_subagent_text` 時才轉發子代理文字（`tool/agent.rs:399`），預設不轉發 |
| T-fetch-02 | localhost 會被拒絕 | 刪除這句 | `tool/webfetch.rs` 沒有這項限制；跨主機轉址不跟隨則屬實 |
| T-bash-04 | 說明不會通知 | 移到 D-337 | D-337 正在加入通知 |
| T-bash-05 | 放在一般說明 | 依模式分兩種文字 | 裸模式與停用背景工作時不會移入背景 |
| T-todo-01 | `content` 必填列為矛盾 | 說明其他操作傳空字串 | `required` 不改（SA-195 處理） |
