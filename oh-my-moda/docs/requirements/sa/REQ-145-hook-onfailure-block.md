# REQ-145：Hook `onFailure`（失敗時阻擋或放行）與 PreToolUse 失敗預設改為不阻擋（含 D-075）

## 狀態

已採用（PM 2026-12-20，backlog 4bc15c375、242e28965）。backlog：SA-311（本 REQ）＋ D-075（PreToolUse 預設，見 FR-145-02）。兩列必須同一個 rc 出版（FR-145-10）。
SA-146（REQ-137，同一功能）已改 Superseded，併入 SA-311（OQ-2 裁決）。

## 功能描述

hook 設定可以在**每一個 hook handler** 上加 `onFailure` 欄位，值是 `"continue"` 或 `"block"`：

- `"block"`：hook 失敗（無法啟動、逾時、exit code 不是 0 或 2、JSON 輸出不合 schema）時，阻擋觸發它的動作，效果等同該事件的 exit 2。
- `"continue"` 或不設：hook 失敗不阻擋，動作照常進行。

ommd 現在 PreToolUse hook 失敗一律阻擋（fail-closed），與 CC 相反。這屬於 D-075 的範圍，本 REQ 一併規範（FR-145-02），且要求與 `onFailure` 同一個 rc 上線。

## 現況（main 69ad4f641）

| 項目 | ommd 現況 | 位置 |
|---|---|---|
| 支援的 hook 類型 | 只有 `command`（`sh -c`），沒有 `args` exec form、`http`、`mcp_tool`；其他 `type` 一律當成失敗 | `crates/oh-my-moda-hooks/src/hook.rs:292-301` |
| 支援的事件 | `PreToolUse`、`Stop`、`Interrupt` | `hook.rs:1-30`、`interrupt.rs` |
| `onFailure` 欄位 | 不認得；`HookCommand` 只有 `type`、`command`，未知欄位被 serde 靜默丟掉 | `crates/oh-my-moda-config/src/settings.rs:411-420` |
| PreToolUse 失敗（非 0／2 exit、無法啟動、逾時） | 阻擋（Deny），原因為 `hook failed with exit code N: <stderr>` | `hook.rs:22`、`:141-144`、`:233-239` |
| Stop 失敗 | stderr 印 `warning: Stop hook failed (...); ignoring`，照常停止 | `hook.rs:178-184` |
| 逾時 | 依 REQ-004 FR-004-06：預設值依事件與類型而定，每個 hook 可用 `timeout`（秒）覆寫。D-112（PR #604）合入後生效 | `crates/oh-my-moda-hooks/src/hook/timeout.rs` |

## Claude Code 行為（來源）

### 官方文件原文（2026-12-20 讀取）

hooks 文件 [Block the action when a hook fails](https://code.claude.com/docs/en/hooks#block-the-action-when-a-hook-fails)：

> On most events, when a hook fails or times out, Claude Code still carries out the action. A policy hook with a wrong path or a crashing script then lets everything through. To block the action instead, set `"onFailure": "block"` on a `command`, `http`, or `mcp_tool` hook. Requires Claude Code v2.1.295 or later. On `mcp_tool` hooks, `onFailure` requires v2.1.328 or later.

> Each of these counts as a failure:
> * **Can't start**: a command hook fails to start, for example because the script or executable doesn't exist
> * **Exit code other than 0 or 2**: counts for a command hook even if it printed JSON that allows the action, such as `permissionDecision: "allow"`. To return a JSON decision, exit 0
> * **HTTP error**: an HTTP hook's connection fails, or the response status isn't 2xx
> * **MCP failure**: an `mcp_tool` hook's server isn't connected, or its tool returns an error. …
> * **Timeout**: the hook reaches its `timeout`
> * **Invalid output**: the JSON output can't be parsed or fails schema validation. For an HTTP hook, a 2xx body that is neither empty nor a JSON object also counts. Plain-text stdout from a command hook isn't a failure

> With `"block"` set, a failure does what exit code 2 does on that event, except on `PermissionRequest`, where it denies the request. For example, a `PreToolUse` failure blocks the tool call and a `UserPromptSubmit` failure blocks the prompt.

> The field has no effect on these hooks:
> * **`Stop`, `SubagentStop`, `TaskCompleted`, and `TeammateIdle` hooks**: exit code 2 on these events sends Claude back to keep working, and Claude can't repair a hook that won't run
> * **Background command hooks**: command hooks that set `async` or `asyncRewake`

欄位表（command hook fields）：

> | `onFailure` | no | Whether the action that triggered the hook goes ahead when the hook fails: `"continue"` or `"block"`. … Requires Claude Code v2.1.295 or later |

未設時的預設（Exit code output 節）：

> **Non-blocking error**: your hook exits with any other code, or fails in some other way, such as failing to start or printing invalid JSON. The action proceeds unless the hook is one whose failure blocks the action, such as a hook with its `onFailure` field set to `"block"`. When a `PreToolUse` hook fails and the call proceeds, look for a `<hook name> hook failed` notice in the terminal transcript.

逾時（Timeouts 節）：

> On `PreToolUse`, a timed-out `command`, `http`, or `mcp_tool` hook doesn't block the tool call, except for hooks whose failure blocks the action. The call continues through the normal permission flow, so don't count on a stalled hook to act as a gate.

Agent SDK（[agent-sdk/hooks](https://code.claude.com/docs/en/agent-sdk/hooks#block-the-action-when-a-callback-fails)）：`onFailure` 寫在 **matcher** 上，不是 callback 上：

> | `onFailure` | `"continue" \| "block"` | `undefined` | What a failed callback does. …

> To block the action instead, set `onFailure: "block"` in TypeScript or `on_failure="block"` in Python on the matcher.

settings 文件（settings.md）沒有任何全域的 `onFailure` 預設值設定鍵。CC 只有在少數特殊情況下，未設也會阻擋：

- `CLAUDE_CODE_RESTRICT_PERSONAL_CONFIG` 下使用者自己的 hook；
- Windows 沒有 Git Bash 時的 shell-form hook；
- 2.1.353 起 `mcp_tool` hook 的 server 連線中斷（可設 `"continue"` 放行）；
- SDK callback 逾時。

ommd 目前都沒有這些情況。

### changelog

- 2.1.295：Added `onFailure: "block"` for command and HTTP hooks: a hook that can't start, times out, or exits with an unexpected code blocks the action instead of letting it through
- 2.1.317：Added `onFailure: "block"` for Agent SDK hook callbacks, so a callback that fails blocks the action instead of letting it run
- 2.1.328：Added `"onFailure": "block"` for `mcp_tool` hooks, as for command and HTTP hooks: a hook whose call fails blocks the action
- 2.1.329：Changed Code Mode so a PreToolUse hook that errors no longer refuses a script's tool call, as outside Code Mode; set `"onFailure": "block"` on a command, HTTP or MCP tool hook that must refuse
- 2.1.353：Changed `mcp_tool` hooks to block the action they guard in some cases when their server's connection or session is lost; set `"onFailure": "continue"` on the hook to let the action go ahead

### 黑箱實測（CC 2.1.353，2026-12-20）

**環境：**
- 指令：`claude -p go --output-format stream-json --verbose`。
- 假 Messages API：模型第一輪呼叫 `Bash {"command":"touch probe.txt"}`。
- 專案設定：`.claude/settings.json` 內含 `permissions.allow:["Bash"]` 與受測 hook。
- 證據：`/tmp/cc145/out/<編號>/`（暫存，不進 repo）。

**測試用 hook：**
- `e1.sh`：stderr 印 `E1-stderr`，以 exit 1 結束。
- `e2.sh`：以 exit 2 結束。
- `slow.sh`：sleep 5 秒，並設定 `timeout:1`。

| # | 設定 | Bash 是否執行 | 回給模型的 tool_result／結果 | `claude` exit |
|---|---|---|---|---|
| T01 | PreToolUse，exit 1，未設 onFailure | 執行 | `(Bash completed with no output)`；stderr 與 stdout 都沒有失敗訊息 | 0 |
| T01b | 同 T01，加 `--include-hook-events` | 執行 | stream-json 有 `hook_response`，內含 `"exit_code":1,"outcome":"error","stderr":"E1-stderr\n"` | 0 |
| T02 | exit 1，`"block"` | 不執行 | is_error=true：`PreToolUse:Bash hook error: [/tmp/cc145/h/e1.sh]: failed; blocking because onFailure is "block"`＋換行＋`E1-stderr` | 0 |
| T03 | exit 1，`"continue"` | 執行 | 同 T01 | 0 |
| T04 | exec form（`args:[]`）程式不存在，`"block"` | 不執行 | `…[/tmp/cc145/h/nope]: failed; blocking because onFailure is "block"`＋`Error occurred while executing hook command: ENOENT: no such file or directory, posix_spawn '/tmp/cc145/h/nope'` | 0 |
| T05 | 同 T04，未設 | 執行 | 同 T01 | 0 |
| T06 | shell form 腳本不存在（sh exit 127），`"block"` | 不執行 | `…failed; blocking because onFailure is "block"`＋`/bin/sh: 1: /tmp/cc145/h/nope.sh: not found` | 0 |
| T07 | 逾時（timeout 1 秒），`"block"` | 不執行 | `PreToolUse:Bash hook error: [/tmp/cc145/h/slow.sh]: timed out; blocking because onFailure is "block"` | 0 |
| T08 | 逾時，未設 | 執行 | 同 T01 | 0 |
| T09 | exit 2，`"continue"` | 不執行 | `PreToolUse:Bash hook error: [/tmp/cc145/h/e2.sh]: E2-stderr`（exit 2 是決策，不是失敗；`continue` 不影響） | 0 |
| T10／T11 | stdout `{not json`、exit 0，`"block"`／未設 | 執行 | 同 T01（當成純文字，不算失敗） | 0 |
| T12 | stdout 是 JSON 但 `permissionDecision:"maybe"`，`"block"` | 不執行 | `…failed; blocking because onFailure is "block"`＋`Hook JSON output validation failed — hookSpecificOutput.permissionDecision: Invalid option: expected one of "allow"\|"deny"\|"ask"\|"defer"`＋原輸出與 schema | 0 |
| T13 | `onFailure:"block"` 寫在 **matcher 群組**層，handler 沒寫 | 執行 | 同 T01（群組層的欄位被忽略） | 0 |
| T14 | `onFailure:"fail"`（非法值） | 不執行（因同檔 `permissions.allow` 失效，Bash 需核准） | `touch in '…/probe.txt' needs approval…`；stderr 無訊息 | 0 |
| T14b | 同 T14，permissions 改由 `--settings` 給，加 `--debug-file` | 執行；hook 沒有執行（無 hook 事件） | debug log：`[ERROR] Invalid setting skipped without dialog (automated session): …/.claude/settings.json: hooks.PreToolUse.0.hooks.0: Invalid command hook (onFailure: Invalid option: expected one of "continue"\|"block") — a PreToolUse/PermissionRequest hook that cannot be loaded may be what guards the permissions declared beside it, so nothing it sits in is applie[d]` | 0 |
| T15 | `http` hook 連線被拒，`"block"` | 不執行 | `PreToolUse:Bash hook error: [http://127.0.0.1:9/h]: failed; blocking because onFailure is "block"`＋`connect ECONNREFUSED 127.0.0.1:9` | 0 |
| T16 | 同 T15，未設 | 執行 | 同 T01 | 0 |
| T24 | `http` hook 回 HTTP 500，`"block"` | 不執行 | `…failed; blocking because onFailure is "block"`＋`HTTP 500 from http://127.0.0.1:18399/h` | 0 |
| T25 | 同 T24，未設 | 執行 | 同 T01 | 0 |
| T22 | `mcp_tool` hook，server `ghost` 未設定，`"block"` | 不執行 | `PreToolUse:Bash hook error: [ghost/check]: failed; blocking because onFailure is "block" and the hook got no usable answer from its MCP server. The user needs to fix the cause (in a session, /mcp shows the server's state) or ask whoever manages the hook; Claude should not change the hook or work around it.`＋`MCP server 'ghost' not connected` | 0 |
| T23 | 同 T22，未設 | 執行 | 同 T01 | 0 |
| T17 | `UserPromptSubmit` exit 1，`"block"` | prompt 未送出（API 請求 0 次） | result `subtype=success`、`is_error=false`、`result="UserPromptSubmit operation blocked by hook:\n[/tmp/cc145/h/e1.sh]: failed; blocking because onFailure is \"block\"\nE1-stderr"` | 0 |
| T18 | 同 T17，未設 | prompt 照送 | 正常完成 | 0 |
| T19 | `Stop` exit 1，`"block"` | — | 正常結束，沒有多送請求（onFailure 對 Stop 無效） | 0 |
| T20 | `PostToolUse` exit 1，`"block"` | 執行（工具已跑完） | 下一輪送模型的訊息多一段文字：`PostToolUse:Bash hook blocking error from command: "/tmp/cc145/h/e1.sh": [/tmp/cc145/h/e1.sh]: failed; blocking because onFailure is "block"\nE1-stderr`（等同 exit 2：stderr 給模型看） | 0 |
| T20b | 同 T20，未設 | 執行 | 模型只看到 tool_result，沒有 hook 訊息 | 0 |
| T21 | `async:true`，exit 1，`"block"` | 執行 | 同 T01（背景 hook 不受 onFailure 影響） | 0 |

**結論（回答 PM 的問題）：**

1. **寫在哪一層：** 寫在每個 hook handler（`hooks[].hooks[]` 的元素）上；matcher 群組層的同名欄位會被忽略（T13）。Agent SDK callback 例外，寫在 matcher 上。
2. **適用哪些類型與事件：**
   - 類型：`command`（shell form 與 exec form）、`http`、`mcp_tool`、Agent SDK callback。背景 hook（`async`／`asyncRewake`）不適用。
   - 事件：凡是 exit 2 有效果的事件都適用，效果等同 exit 2；`PermissionRequest` 改為拒絕。`Stop`、`SubagentStop`、`TaskCompleted`、`TeammateIdle` 無效。
3. **阻擋時的訊息與 exit 行為：**
   - 訊息格式是 `<事件>:<工具> hook error: [<command 或 URL 或 server/tool>]: failed|timed out; blocking because onFailure is "block"`，後面換行接失敗細節（stderr、spawn 錯誤、HTTP 狀態、schema 錯誤）。
   - PreToolUse 的訊息會成為 is_error 的 tool_result，送回模型，對話繼續。
   - UserPromptSubmit 的 prompt 不送出，result 為上面那段文字。
   - `claude -p` 一律 exit 0。
4. **沒設時的預設：** 不阻擋，動作照常。在 `-p` 下 stderr 也沒有任何提示，只有加 `--include-hook-events` 時，stream-json 會出現 `hook_response outcome:"error"`。互動模式依文件會在 transcript 顯示 `<hook name> hook failed`。
5. **全域預設值：** CC 沒有。settings 文件沒有這個鍵，binary 也沒有對應設定，只有 handler 層級的欄位。
6. **非法值：** 那個 hook 不載入。如果是 PreToolUse 或 PermissionRequest hook，同一個設定檔裡的 permissions 也一起不套用。`-p` 下只寫 debug log，互動模式會跳設定錯誤對話框（文件 settings 錯誤處理，本次未在互動模式實測）。

## 使用者故事

- 我設了一個 PreToolUse 安全檢查 hook，希望腳本壞掉或逾時就擋下工具呼叫，不要默默放行。所以我在那個 hook 上寫 `"onFailure": "block"`。
- 我設了一個只用來提示的 hook，偶爾失敗不想卡住工作。所以我不設 `onFailure`，行為和 CC 一樣照常執行。
- 我從 CC 搬來的 `settings.json` 在 ommd 要有相同效果，不需要改寫。

## 功能需求（FR）

- **FR-145-01 欄位：**
  - hook handler 接受選填欄位 `onFailure`，值只能是 `"continue"` 或 `"block"`。
  - matcher 群組層的 `onFailure` 不起作用（CC T13）。
  - ommd 目前只有 `command` 類型，先做 `command`。
  - 日後新增 `http`、`mcp_tool` 類型或 SDK callback（由各自的 REQ 實作）時，必須同時支援本欄位，語義相同。SDK callback 寫在 matcher 上。
- **FR-145-02 未設或設 `"continue"` 時不阻擋（D-075）：**
  - PreToolUse hook 失敗時照常執行工具。失敗包括：無法啟動、逾時、exit code 不是 0 或 2、JSON 輸出不合 schema。
  - 失敗細節不送給模型。
  - 要取代現行 fail-closed 行為（`hook.rs:22`、`:141-144`）。
  - 使用者提示（OQ-1＝A，對標 CC）：
    - `-p` 不在 stderr 印任何提示（CC T01）。
    - 互動模式在 transcript 顯示 `<hook name> hook failed` 提示，例如 `PreToolUse:Bash hook failed`，下面接失敗細節。
- **FR-145-03 設 `"block"` 時視同 exit 2：**
  - 失敗時，該事件依 exit 2 的效果處理。ommd 現有事件中只有 PreToolUse 適用：不執行工具，回給模型一個 is_error 的 tool_result。
  - 日後新增的事件依 CC「Exit code 2 behavior per event」表處理，例如：UserPromptSubmit 不送出 prompt；PostToolUse 把訊息送給模型；PermissionRequest 拒絕。
- **FR-145-04 失敗的定義：**
  - 無法啟動：exec form 找不到程式；shell form 的 `sh` 以 127 或 126 結束也算，因為 sh 啟動成功但腳本不存在時以 127 結束（CC T06）。
  - 逾時。
  - exit code 不是 0 或 2：即使 stdout 有 allow 的 JSON 也算。未設 `"block"` 時，stdout 若是合法的決策 JSON，PreToolUse 仍採用該決策（CC 2.1.357 實測，REQ-004 FR-004-08）。
  - stdout 可解析成 JSON 但不合該事件 schema：例如 `permissionDecision` 不是 `allow`、`deny`、`ask`、`defer`（CC T12）。
  - 不算失敗：exit 0 而 stdout 是純文字或無法解析的文字（CC T10）。
  - exit 2 是阻擋決策，不是失敗，不受 `onFailure` 影響：`"continue"` 也照樣擋（CC T09）。
- **FR-145-05 阻擋訊息格式：**
  - 第一行：`<事件>:<CC 工具名> hook error: [<command>]: failed; blocking because onFailure is "block"`。逾時時把 `failed` 換成 `timed out`。
  - 第二行起：失敗細節，例如 hook 的 stderr、spawn 錯誤、schema 驗證錯誤。
  - `<command>` 是設定裡的 `command` 原字串；exec form 只放 `command`，與 CC T04 相同。
- **FR-145-06 不適用的事件：**
  - `Stop` hook 設 `"block"` 時，失敗行為不變：照常允許停止，維持現有 warning。
  - `Interrupt` hook 的 exit code 本來就被忽略，`onFailure` 不起作用。
- **FR-145-07 非法值：** `onFailure` 不是 `"continue"` 或 `"block"`（含非字串）時：
  - 該 hook 不載入。
  - stderr 印一行警告，內容包含設定檔路徑、欄位路徑（例：`hooks.PreToolUse.0.hooks.0.onFailure`）與允許值 `"continue"|"block"`。
  - 若是 PreToolUse hook，同一個設定檔的 `permissions` 也不套用（CC T14／T14b）。
- **FR-145-08 不提供全域預設值：** 不新增 settings 層級的預設 `onFailure`，與 CC 相同。需要阻擋的 hook 要逐一設 `"block"`。
- **FR-145-09 `-p` 結束碼：** 因 `onFailure:"block"` 被擋時，ommd `-p` 依然 exit 0，不另設錯誤 exit code（CC T02、T17）。
- **FR-145-10 同一個 rc 出版：**
  - FR-145-02（D-075）與 FR-145-01、03～08（SA-311）必須在同一個 rc 上線。
  - changelog 列為「行為變更」，說明 PreToolUse hook 失敗改為放行，要阻擋請設 `"onFailure": "block"`。
  - 出版該 rc 前，ommd 自己會讀的防護 hook（例如 git-guard）要先加上 `"onFailure": "block"`，避免出現「hook 壞了就放行」的空窗。這些設定不在 repo 內，由 coordinator 負責改，lead 在出版單核對。

## 非功能需求（NFR）

- **NFR-145-01：** 成功的 hook（exit 0／2、未逾時）行為與現在完全相同，`onFailure` 不改變任何成功路徑。
- **NFR-145-02：** 阻擋訊息必須包含 hook 的 command 和失敗類型（failed 或 timed out），使用者不需開 debug 就能找出是哪個 hook。
- **NFR-145-03：** 不新增網路請求，不改變 hook 的啟動方式（仍用 `sh -c`）與環境變數過濾（`SENSITIVE_ENV_VARS`）。
- **NFR-145-04：** `HookCommand` 加欄位時，要一併更新所有結構字面值（swe-ommd 交接單列有 6 處），測試放 `hook/tests.rs`，不放實作檔（AGENTS.md 模組化規則）。

## 驗收條件（AC）

一律用 `ommd -p` 實測已部署的執行檔，搭配假 API 或真模型誘發一次 Bash 呼叫。

- **AC-145-01：**
  - 設定：PreToolUse hook 以 exit 1 結束，並設 `"onFailure":"block"`。
  - 結果：Bash 沒有執行；tool_result 為 is_error，第一行是 `PreToolUse:Bash hook error: [<command>]: failed; blocking because onFailure is "block"`，第二行是 hook 的 stderr。
  - ommd exit 0。
- **AC-145-02：**
  - 設定：PreToolUse hook 執行超過逾時上限，並設 `"block"`。
  - 結果：Bash 沒有執行；第一行含 `timed out; blocking because onFailure is "block"`。
  - 以 `timeout: 1` 做短逾時測試（D-112，規格見 REQ-004 FR-004-06）；D-112 合入前無法用短逾時驗證。
- **AC-145-03：**
  - 設定：PreToolUse hook 的 command 指向不存在的腳本，並設 `"block"`。
  - 結果：Bash 沒有執行；細節行含 `not found`。
- **AC-145-04：**
  - 設定：hook 以 exit 0 結束，stdout 為 `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"maybe"}}`，並設 `"block"`。
  - 結果：Bash 沒有執行。
  - 對照組：stdout 改成純文字 `{not json` 時，Bash 執行。
- **AC-145-05：**
  - 設定：hook 以 exit 2 結束，並設 `"continue"`。
  - 結果：Bash 沒有執行（exit 2 仍然阻擋）。
- **AC-145-06（D-075）：**
  - 設定：AC-145-01～03 的失敗情境，`onFailure` 未設或設為 `"continue"`。
  - 結果：Bash 都會執行；下一輪送給模型的請求中沒有 hook 的 stderr。
  - `ommd -p` 的 stderr 不含任何 hook 失敗提示（OQ-1＝A）。
  - 互動模式（ommd 已部署執行檔，herdr pane 實測）：transcript 出現 `PreToolUse:Bash hook failed`。
- **AC-145-07：**
  - 設定：`"onFailure":"block"` 只寫在 matcher 群組層，hook 以 exit 1 結束。
  - 結果：Bash 會執行。
- **AC-145-08：**
  - 設定：`"onFailure":"fail"`。
  - 結果：stderr 有含 `"continue"|"block"` 的警告；該 hook 沒有執行；同檔 `permissions.allow` 不生效。
- **AC-145-09：**
  - 設定：Stop hook 以 exit 1 結束，並設 `"block"`。
  - 結果：照常結束，沒有多送模型請求；stderr 仍有現有的 `warning: Stop hook failed`。
- **AC-145-10：**
  - rc 出版單同時列出 D-075 與 SA-311，`task_in_tag` 兩者都在同一個 tag。
  - changelog 有「行為變更」條目。
  - coordinator 確認防護 hook 已設 `"onFailure":"block"`，並附設定檔 `jq` 輸出。
- **AC-145-11（條件式）：** 日後實作 `http`、`mcp_tool`、UserPromptSubmit、PostToolUse 時，各自的 REQ 要比照 CC T15～T25、T17、T20 補驗收。本 REQ 不驗。

## 相依

- REQ-004-hooks（hooks 主體；`timeout` 欄位、exec form `args`、`http`／`mcp_tool` 類型與其他事件都歸它或各自的 REQ）。
- D-075（backlog；FR-145-02 的任務列）。
- REQ-137-hook-onfailure-block（同一功能的舊 REQ，已在開頭註明併入本 REQ；處置見 OQ-2）。
- REQ-114（Code Mode hook 失敗語義；CC 2.1.329 已改成與一般模式相同，Code Mode 若實作就沿用本 REQ）。
- REQ-288-prompt-hook（prompt hook 類型已裁決 fail-open，不在 `onFailure` 適用類型內，與 CC 相同）。

## 建議里程碑

v0.9.0（backlog 已歸線）；SPRINT-FOCUS 期間不派。

## 優先序與規模

- **優先序：** Medium。規模：S～M。
  - 改動：`HookCommand` 加欄位與驗證、`run_pre_tool_use` 分流、訊息格式、測試約 10 個；外加非法值時的設定檔處理。
- **風險：** 預設由阻擋改為放行。只要 FR-145-10 的同 rc 出版與防護 hook 遷移有做到，就不會有空窗。

## 依賴關係圖

```mermaid
flowchart LR
  R004[REQ-004 hooks 主體] --> R145[REQ-145 onFailure]
  D075[D-075 PreToolUse 預設不阻擋] --> RC[同一個 rc 出版]
  R145 --> RC
  RC --> MIG[coordinator：防護 hook 加 onFailure block]
  R137[REQ-137 舊 REQ] -. 併入 .-> R145
  R145 -. 日後類型 .-> HTTP[http 與 mcp_tool hook]
```

## 開放問題

- **OQ-1（PM）：`-p` 下 PreToolUse hook 失敗而放行時，是否在 stderr 提示。**
  - CC 2.1.353 在 `-p` 下完全不提示：stderr 空白，只有 `--include-hook-events` 才看得到（T01／T01b）；互動模式在 transcript 顯示 `<hook name> hook failed`。
  - D-075 的裁決寫的是「stderr 印出 hook 名稱、原因與 exit code（不送模型）」，與 CC 的 `-p` 不同。
  - 選項 A：對標 CC，`-p` 不印；互動模式顯示 `<hook name> hook failed` 提示。
  - 選項 B：維持 D-075 的寫法，在 stderr 印一行，列為 moda 例外。
  - **SA 建議 A。** 需要可見性的 hook 應設 `"block"`；CC 只有 managed hook 才在 `-p` 印警告（2.1.348），ommd 沒有 managed hook。
  - **PM 裁決（2026-12-20，backlog 4bc15c375、242e28965）：A。** 對標 CC：`-p` 不在 stderr 印提示；互動模式顯示 `<hook name> hook failed`。D-075 原裁決中「stderr 印出」一句由本裁決取代。已寫入 FR-145-02、AC-145-06。
- **OQ-2（PM）：SA-146 與 SA-311 重複。**
  - backlog 第 217 列 SA-146（REQ-137，2026-12-06）就是同一功能，D-075 備註所稱「REQ-145 沒有任務列」不成立。
  - OMMD-WATCH 在 cb5202669 把 SA-146 派給 swe-ommd 試跑，範圍是「Stop 失敗加 `onFailure=block` 時改 Block」。這與 CC 文件和實測 T19 相反（onFailure 對 Stop 無效），也與本 REQ 的 FR-145-06 衝突。
  - 建議：SA-146 標成「併入 SA-311」並關閉；試跑成果不採用。請 PM 通知 OMMD-WATCH 或 lead。
  - **PM 裁決（2026-12-20）：** SA-146 已改 Superseded，併入 SA-311。OMMD-WATCH 的試跑成果（Stop 失敗加 block 改成 Block）不採用；Stop 行為以 FR-145-06 為準。REQ-137 的併入註記維持現狀。
- **OQ-3（Lead）：** 非法值時「同檔 permissions 不套用」要擋在哪一層，是設定載入（`oh-my-moda-config`）還是 hooks crate。由 Lead 決定；行為以 FR-145-07 為準。
  - **Lead 裁決（2026-12-20）：擋在設定載入層（`oh-my-moda-config`）。** 理由：「同一個設定檔的 `permissions` 不套用」是以檔案為單位的合併決策，只有逐檔解析、合併 settings 的 config 層知道某個 hook 來自哪個檔，也知道該檔的 permissions 是否要略過。config 已有逐檔 fail-closed 的機制（`settings.rs` 的 `permissions_fail_closed`／`fail_closed_source`）可以沿用。hooks crate（`oh-my-moda-hooks`）只接收驗證過的 hook，不重複驗證，也不碰 permissions。做法：`onFailure` 的型別與驗證放在 config 的 hooks 設定解析（新檔，例如 `settings/hook_on_failure.rs`，依模組化規則）。遇到非法值時：
    - 移除該 hook。
    - stderr 印出 FR-145-07 規定的警告（設定檔路徑、欄位路徑、允許值）。
    - 若該 hook 屬於 PreToolUse，標記「該檔 permissions 不套用」，合併時略過該檔的 `permissions` 區塊。

## 變更紀錄

- 2026-12-06：初版，只依 changelog 撰寫。
- 2026-12-20：依 CC 2.1.353 重核（PM 派工，SA-311）。
  - 全文改寫成繁中。
  - 補官方文件原文與黑箱 T01～T25：欄位層級、適用類型與事件、訊息格式、exit 行為、預設、沒有全域預設、非法值。
  - 併入 D-075（FR-145-02），新增同 rc 出版條件（FR-145-10）。
  - 舊開放問題四項都已由 CC 行為回答。
  - 新增 OQ-1～3。
- 2026-12-20：PM 採用（backlog 4bc15c375、242e28965）。
  - 狀態改為「已採用」。
  - 寫回裁決：OQ-1＝A（`-p` 不印、互動模式顯示 `<hook name> hook failed`，寫入 FR-145-02 與 AC-145-06）；OQ-2 SA-146 Superseded，試跑成果不採用。
  - 一併收錄 Lead 的 OQ-3 裁決：擋在 config 載入層。
- 2026-12-22：逾時的現況與測試方式改指 D-112／REQ-004 FR-004-06（PM 指示）。FR 未變更，`onFailure` 語意不變。
- 2026-12-22（SA；PM 指示）：現況表的逾時改為引用 REQ-004 FR-004-06（D-112）。
