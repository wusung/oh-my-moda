# SA-420／SA-428／SA-419：背景任務的共用註冊、MCP 自動轉背景、子代理背景執行與同時上限

- 日期：2026-12-31　作者：architect　依據：REQ-406、REQ-407、REQ-405、pm 裁決與 lead 的範圍限制
- 狀態：設計。**沒有編譯，也沒有執行 `cargo test`。** ommd 的描述來自讀 main 的程式。
- Claude Code（CC）的行為引用 sa 對 2.1.358 的實測（REQ-405、406、407 與 `sa-tmp/sa-418`、`sa-420`、`sa-428`），本文沒有另外實測。

## 1. 結論

1. **新增一個註冊表，存放「不是行程」的背景項目（MCP 呼叫、子代理）。背景命令維持原註冊表**，兩者以同一組函式對外。背景命令的停止要處理行程群組、孫行程與寬限時間，硬併成一個結構只會增加風險。
2. **轉背景不必重送呼叫：** 先在原處等待同一個 future，超過門檻才交給背景工作繼續等。Esc 在轉背景前會取消，轉背景後不會。
3. **stdio 的 MCP 連線要先補三項**：閒置逾時、逾時與中斷時送 `notifications/cancelled`、把工具呼叫的總時限與其他請求分開。目前三項都沒有。
4. **上限先於並行：** 同時上限與「子代理可獨立執行」放在同一張 PR，合入時還沒有任何並行。
5. **先後：SA-420 → SA-428（含 SA-419）→ SA-328。** SA-328 還要等 SA-326、SA-327，兩者都未開工；SA-428 不需要它們。
6. **背景結果不可當成一般使用者訊息送出。** 使用者訊息中的 `@路徑` 會自動附上檔案；子代理或 MCP 伺服器的輸出若含 `@/…`，會讓 ommd 讀取該檔並送給模型。

## 2. ommd 現況

| 項目 | 位置 |
|---|---|
| 背景命令註冊 | `agent/src/tool/bash/tasks.rs:108` `Entry`（`pgid`、`output_file`），上限 100 筆 |
| 通知 | `tasks/notice.rs`：`take_for_model`（忙碌時，附在下一次請求）、`take_main`（閒置時）、`wakes_main`、`running_main`、`detach_main` |
| 閒置喚醒 | `cli/src/interactive/background_review.rs:32` `ready`、`:37` `pending`、`:43` `deliver`；目前分別詢問審查、命令、MCP 事件三個來源 |
| 離開、`-p` 等待 | `cli/src/commands/default.rs:264、307`、`default/print_stream.rs:94`。**`-p` 先印出結果再等命令結束，通知不會送給模型** |
| 換對話 | `cli/src/interactive/session_switch.rs:110` |
| 壓縮後提醒 | `agent/src/loop_/compact_carry.rs:67` 只列背景命令 |
| MCP 呼叫 | `agent/src/tool/mcp/server_tool.rs:55` `invoke` → `mcp/mod.rs:158` `call` |
| stdio 請求 | `mcp/src/connection.rs:183` `request_raw`：只有總時限；逾時與丟棄都不通知伺服器 |
| HTTP 請求 | `mcp/src/http/cancel.rs`：丟棄時送取消；`http/idle.rs`：閒置逾時 |
| 時限 | `mcp/src/timeouts.rs:6`：10 分鐘，`tools/call`、`resources/*`、`events/list` 共用 |
| 子代理 | `agent/src/tool/agent.rs:384` `invoke`、`:515` `run_subagent`，借用 `&self`，在呼叫者的工作內執行 |
| 執行範圍 | `task_local`：巢狀深度（`agent/depth.rs`）、目錄（`exec_cwd.rs`）、worktree（`worktree_access/state.rs`）、啟動者（`tasks.rs:131`）、輸出上限（`output_limit/mod.rs`）、主會話（`retry_event.rs`） |

簡寫：`agent/`＝`crates/oh-my-moda-agent/`，`cli/`、`mcp/`、`config/` 相同。

**`task_local` 不會帶進 `tokio::spawn`。** 沒有處理的後果不只是顯示錯誤：子代理在 worktree 內啟動的背景子代理，會改在主會話的目錄寫檔；深度歸零後，巢狀上限也失效。見 §3.3。

## 3. 共用部分

### 3.1 註冊表：新模組 `agent/src/background/`

```
background/
├── mod.rs      對外函式（合併兩個註冊表）
├── jobs.rs     非行程項目的註冊表
├── notice.rs   通知文字與跳脫
├── context.rs  帶進背景工作的執行範圍
└── slots.rs    子代理同時上限（SA-419）
```

```rust
// jobs.rs
pub enum Kind {
    Mcp { server: String, tool: String },
    Agent { agent_type: String, description: String, tool_use_id: Option<String> },
}
pub enum Outcome {
    Completed { result: String, usage: Option<Usage> },
    Failed { error: String, partial: Option<String> },
}
pub struct Usage { pub tokens: u64, pub tool_uses: u32, pub duration: Duration }
pub enum State { Running, Stopping, Completed, Failed, Stopped(StopReason) }

/// 登記並在背景執行 `work`。同時最多 100 筆執行中；已滿時交還 `work`，由呼叫端繼續在前景等待。
pub(crate) fn start(id: String, kind: Kind, started_at: SystemTime, work: BoxFuture<'static, Outcome>) -> Result<(), BoxFuture<'static, Outcome>>;
```

- 啟動者取自 `current_starter()`，與背景命令相同。
- `start` 以 `tokio::spawn` 執行 `work`，另一個工作等待 `JoinHandle` 並寫入結果。`work` panic 時記為 `Failed`，內容固定為 `internal error`，細節寫 debug log。
- 狀態只能由 `Running`／`Stopping` 轉為結束，在同一把鎖內判斷。停止與完成同時發生時，先寫入者有效，只有一則通知。
- 已結束且已通知的項目保留供 `/tasks` 查看，超過 100 筆時淘汰最舊的；**未通知的不可淘汰**。

```rust
// mod.rs：呼叫端只用這些
pub fn wakes_main() -> bool;
pub fn running_main() -> bool;
pub fn take_main() -> Vec<Finished>;
pub(crate) fn take_for_model(starter: &Starter) -> Vec<String>;
pub fn detach_main();
pub async fn stop_all();
pub(crate) async fn stop_owned_by(agent: Uuid);
pub async fn wait_change(starter: &Starter);      // 有項目結束，或已沒有執行中的項目
pub fn list() -> Vec<Item>;                       // enum Item { Command(Entry), Job(JobView) }
pub async fn stop(id: &str, reason: StopReason) -> Result<Stopped, StopError>;
```

每個函式都先查 `tasks`，再查 `jobs`。上表現況中的呼叫處全部改用這一組，之後增加種類時不必再改呼叫端。MCP 事件訂閱（`SUBSCRIPTIONS`）不併入：它是長期串流，沒有完成的概念。

**停止：** 標記 `Stopping` → `abort` → 最多等 2 秒讓 future 釋放 → `Stopped`。future 釋放時，MCP 連線送出取消，子代理停止自己的命令與項目。

| 停止者 | `StopReason` | 背景命令、MCP | 子代理 |
|---|---|---|---|
| `/tasks` | `User` | 不喚醒，下一次請求附上 | **喚醒，觸發一個模型回合** |
| `TaskStop` | `Model`（新增） | 下一次請求附上 | 同左 |
| 離開、上層子代理結束 | `Leave`、`SubagentEnd` | 不通知 | 不通知 |

使用者停止時是否喚醒，由 `Kind::wakes_when_user_stops()` 決定，不在呼叫端判斷。

### 3.2 通知

```rust
// notice.rs
pub(crate) fn text(job: &Job) -> String;    // REQ-406、407 的格式
pub(crate) fn wrap(notices: &[String]) -> String; // 外層「非使用者輸入，不構成同意」的聲明，多則合併
fn contain(untrusted: &str) -> String;
```

- **跳脫：** 結果、錯誤、描述都是不可信內容。`contain` 把其中與通知格式同名的標籤（`task-notification`、`task-id`、`tool-use-id`、`output-file`、`status`、`summary`、`note`、`result`、`usage`、`system-reminder`，不分大小寫、含結尾標籤）的 `<` 換成 `&lt;`。其他 `<` 不變，程式碼才不會走樣。
- **`@` 引用：** 送出通知的回合以 `expand_mentions = false` 執行。`agent/src/agent.rs:661` 已有這個參數，說明寫的就是「用於模型產生的提示」；`Origin::Background` 的回合要一路傳到那裡。背景命令目前以 `&#64;` 取代 `@`，只適合短描述，用在結果全文會改變程式碼內容。忙碌時附上的通知本來就不展開。
- **長度與遮蔽：** 沿用前景的處理。MCP 為 `McpServerTool::limit` 與 `redact_value`；子代理為 REQ-404 的掃描，SA-418 尚未合入時沿用現行上限。
- **`UserPromptSubmit` hook：** 通知回合照一般提示執行，`prompt` 為通知全文（FR-406-12，CC 實測）。背景命令的通知現在就會執行，不必改。

### 3.3 執行範圍：`context.rs`

```rust
/// 啟動當時的執行範圍。必須在 `spawn` 之前建立。
pub(crate) struct Captured { starter: Starter, depth: usize, cwd: PathBuf, worktree: Option<WorktreeState>, output: Option<OutputContext>, main_session: Option<String> }
impl Captured {
    pub(crate) fn now() -> std::io::Result<Self>;
    pub(crate) async fn scope<F: Future>(self, work: F) -> F::Output;
}
```

- `depth.rs`、`exec_cwd.rs`、`worktree_access/state.rs` 各加一個「以指定值進入範圍」的函式。`scope_unit` 會在第一次執行時才讀目前狀態，在新的工作內只會讀到主會話的值，不能直接使用。
- 沙箱與讀取範圍（`tool/sandbox.rs`、`read_fence.rs`）由每次工具呼叫自行設定，不必帶入。

### 3.4 `TaskStop`：新檔 `agent/src/tool/task_stop.rs`

- 參數 `task_id`（必填）。不需要權限詢問。
- 只能停止**同一個啟動者**的項目；子代理不能停止主對話或其他子代理的項目，回報與「找不到」相同的錯誤。
- 成功時回 `{"message":"Successfully stopped task: <id> (<描述>)","task_id":…,"task_type":"local_agent"|"mcp"|"local_bash","command":…}`。`mcp`、`local_bash` 兩個值沒有實測。
- 已結束時回錯誤並附狀態。
- 登記：與其他內建工具相同的位置，加上 `config/src/tool_names.rs` 的 `BUILTIN`。`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` 時不提供。

### 3.5 `/tasks`

`slash_commands/tasks.rs` 的 `Item` 加 `Job`。每列顯示種類、描述、狀態、執行時間、id。停止流程沿用 `stop_flow`：確認前後各取一次狀態。標題由「背景命令」改為「背景項目」。

### 3.6 `-p` 等待：新檔 `cli/src/commands/default/background_turns.rs`

```rust
/// 主對話仍有項目時等待；有通知就再執行一個回合，直到沒有執行中的項目，也沒有待送通知。
pub(super) async fn drain(agent: &mut Agent, …) -> anyhow::Result<Option<String>>;
```

- **背景命令、MCP、子代理都適用**（FR-406-13「背景 `Bash` 同一套」，CC 實測三種相同）。本設計前一版只處理 `jobs`，與條文不符，已取消。`drain` 只呼叫 `background::wakes_main`、`running_main`、`take_main`，不必分辨種類。
- 會改變的既有行為：`-p` 啟動背景命令時，命令結束後會多執行一個模型回合（多一次請求與費用）；`json` 的結果改在全部結束後才印出。背景命令在 `-p` 文字輸入下仍有 10 分鐘的時限。使用說明「背景命令結束時通知模型」一節的「`-p` 已印出回答｜不再送出請求」要一併改寫。
- 輸出（FR-406-11，CC 實測；背景 MCP 與背景子代理相同）：

| 格式 | 行為 |
|---|---|
| `text` | 每個回合的文字依序印出，中間空一行 |
| `stream-json` | 每個回合各一組 `system/init` 與 `result`；通知回合的 `result` 帶 `origin: {"kind":"task-notification",…}`，第一筆沒有 |
| `json` | 只輸出最後一個回合的 `result`。每個回合的結果先保留，全部結束後才印 |

- `num_turns` 只計該回合。`--max-turns` 每個回合重新起算；`LoopGuard` 本來就是每個回合新建，不必改。
- 回合進行中到達的通知併入該回合，不另起回合，也沒有另一筆 `result`。
- **回合結束的處理：**

| 回合結果 | 之後 |
|---|---|
| 成功 | 繼續等待 |
| **用盡 `--max-turns`** | 輸出該回合的 `error_max_turns`，**不停止背景項目，繼續等待並執行通知回合** |
| **API 錯誤**（FR-406-13，CC 實測 500 與 401） | 輸出該回合的錯誤結果，**不停止背景項目，繼續等待並執行通知回合** |
| 其他錯誤（無進展中止、結構化輸出次數用完、續寫用完等） | 同上。FR-406-13 寫「`--max-turns` 以外亦同」；CC 只實測了 API 錯誤 |
| 費用上限（`BudgetExceeded`） | 停止所有項目，以既有的錯誤結束，結束碼 1 |
| 使用者中斷（`TurnInterrupted`、SIGINT） | 停止所有項目後結束，結束碼與現在相同 |

- 結束碼依最後一個回合：前面的回合用盡或出錯、最後一個成功為 0；最後一個用盡或出錯為 1。`json` 只有最後一筆，**前面的錯誤在 `json` 看不到**，使用說明要寫明。
- **現況相反，兩處都要改：** `default.rs` 的 `if answered { wait… }` 與 `print_stream.rs:91` 的 `if !failed { … }`，失敗時都不等待，直接結束並由 `atexit` 停止項目。
- 判斷寫成「只有這兩種錯誤停止」，以 `downcast_ref::<BudgetExceeded>()`、`downcast_ref::<TurnInterrupted>()` 判斷，其餘一律繼續。不可反過來列舉可以繼續的錯誤，新增的錯誤種類會被漏掉。
- 判斷「用盡回合數」不可比對文字。`print_failure.rs` 目前以訊息是否含 `maximum iterations` 判斷，其他錯誤引用相同文字就會標成 `error_max_turns`。`max_turns.rs` 的 `max_turns_error` 改為回傳具名的錯誤型別（文字不變），`print_failure` 以 `downcast_ref` 決定 `subtype`。`drain` 不需要分辨它。
- 每一輪之前執行 `run_budget::check()`。

**端點持續失敗時如何結束：**

1. 失敗的回合得不到模型的回覆，因此不會再啟動新項目；執行中的項目只減不增。背景子代理送往同一個端點，也會失敗並結束。
2. 每個項目**最多**觸發一個通知回合。`take_main` 在送出之前就標記為已通知（現況 `tasks/notice.rs:27`），失敗後不重送；同時結束的項目合併成一個回合。
3. 沒有執行中的項目、也沒有待送通知時結束，結束碼 1。

因此回合數有上限，但**時間可能很長**：

- 每個失敗的回合都會先走完重試，預設最多重試 10 次（`CLAUDE_CODE_MAX_RETRIES`，401 等不重試的錯誤除外）。重試期間結束的項目會合併到下一個回合。
- 不依賴端點的項目要等到自己結束：背景命令最多 10 分鐘；MCP 以閒置 30 分鐘與總時限為準。
- 端點只在部分請求失敗時，不屬於這個情況：成功的回合仍可啟動新項目，總量限制見下表。

**失敗回合的通知內容仍留在對話歷史**，下一個回合的請求要包含它。CC 的 `two-notif-500` 是如此：第一個通知回合失敗後，下一個請求有兩則通知。沒有下一個回合時，模型就看不到那筆結果。併入進行中回合的通知（`take_for_model`）在該次請求失敗時相同。ommd 失敗的回合是否保留歷史，本設計沒有逐行確認，由 `a_failed_notice_turn_keeps_its_notice` 證明。

**防止通知不斷觸發新回合：**

| 上限 | 能否限制通知回合的總數 |
|---|---|
| `--max-budget-usd` | **能，也是唯一的總量上限。** 主對話、子代理與壓縮合併計算，每次請求之前檢查。模型沒有設定價格時以預設價格估算並警告，數字可能不準 |
| `--max-turns` | 不能，每個回合重新起算 |
| 執行中項目 100 筆、子代理同時 64 個（記憶體 4 GB 以下為 32 個） | 不能。只限制**同時**執行的數量，結束後名額就釋放 |
| 無進展偵測 | 不能，只看同一個回合內的連續相同呼叫 |
| MCP 總時限、閒置逾時 | 不能，只限制單一項目的時間 |

- **沒有設費用上限時，沒有總量上限。** 只要模型在每個通知回合都再啟動背景工作，`-p` 就不會自行結束，要由外部的 `timeout` 或 SIGINT 停止。
- 模型不再啟動新項目就會結束；每個項目最多送一次通知，通知本身不會重複觸發。
- 沒有設 `--max-turns` 時，`-p` 的單一回合本來就沒有上限（`max_turns.rs` `resolve_with`），風險相同。**設了 `--max-turns` 的使用者會以為總量有上限，這是新的落差**，使用說明與 `--help` 要寫明「每個回合各自計算；要限制總量請用 `--max-budget-usd`」。
- 預設不另加 ommd 自訂的次數上限，與 CC 一致，見 §8 第 9 點。
- 呼叫處：`default.rs:264`、`print_stream.rs:94`。`default.rs::run` 已達行數上限，要取代既有的行，不可增加。

## 4. SA-420：MCP 自動轉背景

### 4.1 先補 stdio（PR 1）

| 缺口 | 做法 |
|---|---|
| 沒有閒置逾時 | `StdioConnection` 記錄最後一次收到任何訊息的時間（`reader.rs` `run` 每行更新）。`request_raw` 對 `tools/call` 同時檢查閒置；預設 30 分鐘，`CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT` 可調，伺服器 `timeout` 較長時以它為準（與 `http.rs:134` 相同規則） |
| 不送取消 | 新檔 `mcp/src/stdio_cancel.rs`，仿 `http/cancel.rs` 的守衛：逾時、閒置、future 丟棄時移除等待者並送 `notifications/cancelled`；已有回應或連線關閉時不送 |
| 總時限共用 | `McpTimeouts` 加 `tool_call`，預設 100,000,000 毫秒，只用於 `tools/call`。其他請求維持 10 分鐘，否則沒有回應的 `resources/list` 會等 28 小時。`MCP_TOOL_TIMEOUT` 同時設定兩者，與現在相同 |

- 閒置計時以整條連線為準：同一伺服器的另一個呼叫有回應，也會重新計時。要分開計算需送 `progressToken`，伺服器不一定支援，不在本項。
- WebSocket（`mcp/src/ws.rs`、`ws/`）搜尋不到閒置與取消的處理，總時限改為 28 小時後會有同樣問題，要在 PR 1 一併補上。本文沒有細讀該檔，動工前先確認它的等待方式。

### 4.2 轉背景（PR 3）

**新檔 `agent/src/tool/mcp/auto_background.rs`：**

```rust
/// 門檻；`None` 為不轉背景。
pub(super) fn threshold(mode: &StartMode) -> Option<Duration>;
/// 等待 `call`；超過門檻時登記為背景項目並回傳說明文字。
pub(super) async fn run(call: BoxFuture<'static, Result<Value>>, spec: Spec, threshold: Duration) -> Result<Value>;
```

`McpServerTool::invoke` 改為：

1. 以 `Arc<McpSession>` 的複本建立擁有所有資料的 `call`，其中包含 `limit`，並以 `Captured` 包住。少了輸出上限的範圍，`limit_success` 會**原樣放行過長的結果**（`result_limit.rs:56`）。
2. `tokio::time::timeout(threshold, &mut call)`。期間 `call` 仍屬於這個回合，Esc 會丟棄它並送出取消。
3. 超過門檻：`background::start(...)`，回傳 REQ-406 的文字。它是成功的結果，不是錯誤。
4. 註冊表已滿：拿回 `call`，繼續在前景等待。

| 不轉背景 | 判斷 |
|---|---|
| 門檻為 `0`、`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` | `threshold` |
| `-p`，除非 `CLAUDE_AUTO_BACKGROUND_TASKS=1` | `threshold`，依 `attach_mcp` 的 `StartMode` |
| 子代理 | `current_starter() != Main` |
| 外掛命令、背景審查、遠端控制 | `McpSession` 的新欄位預設關閉，只由互動主會話與 `-p` 開啟 |
| `--permission-prompt-tool` | 走 `call_by_full_name`，不經過 `invoke` |

- 時限自呼叫開始起算，因為 future 沒有重建。
- 對話框（FR-406-08）：`run` 接受一個「對話框是否開啟」的訊號。到達門檻時若開啟，等到關閉後重新計算一次門檻，與 CC 實測相符。REQ-400 第 2 批合入前，訊號固定為未開啟，**AC-406-08 在該批之後才驗收**。
- `PostToolUse` hook 在轉背景時執行一次，內容為說明文字；完成時不再執行。CC 沒有實測。

## 5. SA-428 與 SA-419：子代理

### 5.1 可獨立執行的子代理：`agent/src/tool/agent/run.rs`（新檔）

```rust
/// 執行一個子代理所需的全部資料，不借用 `AgentTool`。
pub(super) struct AgentRun { agent: Agent, prompt: String, agent_type: String, id: Uuid, parent_id: Option<String>, retry: SubagentRetryCtx, parent_mcp: Option<Arc<McpSession>>, running: RunningGuard, slot: Slot }
impl AgentTool { fn prepare(&self, args: &Value) -> Result<AgentRun>; }
impl AgentRun { pub(super) async fn finish(self) -> Result<Value>; }
```

- `prepare` 讀完所有共用欄位（模型、權限模式、`parent_tool_use_id` 等）。這些欄位由主迴圈在每次呼叫前改寫；背景執行時若才去讀，會讀到下一次呼叫的值。
- 前景：`prepare()?.finish().await`，行為與現在相同。
- `tool/agent.rs` 現有 576 行，搬移後會變小。

### 5.2 同時上限：`background/slots.rs`

```rust
/// 佔用一個名額；釋放時歸還。完成、失敗、中斷、停止都經過 `Drop`。
pub(crate) struct Slot;
pub(crate) enum Start { New, Resumed }
/// 已滿時回傳目前執行數。判定與佔用是同一個原子操作。
pub(crate) fn acquire(start: Start) -> Result<Slot, usize>;
pub(crate) fn limit() -> usize;
```

- `AtomicUsize::fetch_update` 完成判定與佔用。`Resumed` 計入但不受限。
- 在 `prepare` 中取得，早於 `forward` 與任何 hook。失敗時回 REQ-405 的全文，不建立子代理。
- `limit()`：環境變數去除前後空白後為正整數（可帶 `+`）才採用；否則依實體記憶體，大於 4 GB 為 64，其他與讀不到時為 32。Linux 讀 `/proc/meminfo` 的 `MemTotal`，macOS 用 `sysctlbyname("hw.memsize")`，Windows 用 `GlobalMemoryStatusEx`；結果只讀一次。
- 計數以行程為單位。互動與 `-p` 都是一個行程一個會話；遠端控制的多個對話共用同一個上限，寫入使用說明。
- `/code-review` 的審查代理不經過 `AgentTool`，因此不計入，與 CC 的 workflow agent 相同。

### 5.3 背景啟動

| 模式 | schema | 行為 |
|---|---|---|
| `-p` | 有 `run_in_background` | 省略或 `true` 為背景 |
| 互動，PR 5 之前 | 沒有 | 前景，與現在相同 |
| 互動，PR 5 之後 | 沒有 | 一律背景 |
| `CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` | 沒有 | 前景 |
| 代理定義 `background: true` | — | 背景，但仍受上兩列限制 |

- 模式由 `AgentTool` 的新欄位決定，CLI 設定；未設定時為前景。
- 啟動結果採用 REQ-407 的文字。`SendMessage` 目前只排入佇列、不能續接，所以**不寫**續接句；有紀錄檔時才寫 `output_file`。
- 背景子代理的 `render_tool_events` 為 false，不在主畫面印工具列與動畫。
- 移除需要主畫面互動的工具：`AskUserQuestion`、`ExitPlanMode`。
- 部分輸出：SA-427 的「錯誤＋已產生文字」對應 `Outcome::Failed { error, partial }`。SA-427 若把兩者組成一個字串回傳，要改為先回傳結構、最後才組字串。
- 巢狀：子代理啟動的子代理套用相同規則。子代理回答後若仍有自己的項目，先等待並把通知送給它，再執行一個回合，全部結束後才回報；`AgentRun::finish` 與 `-p` 的 `drain` 使用同一個等待函式。CC 會先送一則「仍在等待」的暫時通知，本設計只送最後一則。
- `SubagentRunGuard` 加上 `background::stop_owned_by`，上層結束或停止時一併停止下層。

### 5.4 互動模式的權限詢問（PR 5）

> **更正（2027-01-01）：** 逐檔設計見同目錄 `pr5-design.md`，與本節不同處以該檔為準。`ScreenLease` 取消；主工具的輸出不延後（CC 也沒有延後）；SA-327 不需要為此調整。

**條文（FR-407-13、AC-407-11，CC 實測）：** 詢問發生時立即顯示，即使主回合的工具仍在執行；回答不影響主工具，同意後子代理並行繼續。

背景子代理不可自行開啟詢問畫面：閒置時輸入列在讀鍵盤，回合進行中則是 Esc 監看器在讀，都會搶按鍵。

**新檔 `agent/src/background/questions.rs`：** 背景子代理把詢問（代理類型、內容、選項）放入佇列並等待回覆，不碰終端。由一個常駐的顯示工作取出並顯示，不依賴主迴圈走到哪一步。

| 主對話狀態 | 顯示方式 |
|---|---|
| 閒置 | 暫停輸入列並保留草稿，顯示既有的 `Dialog`，結束後還原 |
| 工具執行中 | **立即顯示**；主工具繼續執行，它的輸出與動畫延後到詢問關閉才印 |
| 模型正在串流文字 | 立即顯示；文字先緩衝，關閉後補印 |
| 主對話自己正在詢問 | 排在它之後 |

**與 SA-327 `Terminal` 的關係：** 不能直接共用。SA-326 設計 §5.4 中，需要詢問的呼叫從詢問到執行結束都持有 `Terminal`；背景詢問若等它，就會等到工具結束，違反 FR-407-13。因此分成兩層：

| 鎖 | 範圍 | 用途 | 持有時間 |
|---|---|---|---|
| `Terminal`（SA-327） | 一個迴圈的一批呼叫 | 決定標頭、詢問、結果的先後 | 可以跨越工具執行 |
| `ScreenLease`（PR 5 新增） | 整個行程 | 實際寫畫面或讀鍵盤 | 只在印出一段內容或一次詢問期間，**不可跨越工具執行** |

- 取得順序固定為先 `Terminal`、後 `ScreenLease`；背景詢問只取 `ScreenLease`，兩者不會互相等待。
- SA-327 PR 3 不必改設計，但印出的程式要集中在 `tool_batch/display.rs`，PR 5 才能在同一處加上 `ScreenLease`。

**按鍵與中斷：**

- `Esc` 只拒絕該次呼叫，主回合與主工具都不受影響。現有的 `terminal_prompt.rs` `refuse` 會呼叫 `report_esc()` 中斷回合，這條路徑必須分開。
- 不可沿用 `stdin_gate::permission::Asking`：`turn_interrupt.rs:90` 以它判斷「中斷等於拒絕這次操作」，背景詢問會使主回合的中斷原因記錯。
- 詢問期間主回合結束時，畫面保留；輸入列等詢問關閉後才開始讀取。
- 子代理被停止時，佇列中的詢問一併移除，已顯示的畫面關閉。
- 沙箱網路同意、MCP 對話框也會詢問使用者，要經過同一個佇列。

**這是整份設計中風險最高的部分。** 開工前需要另外一份逐檔設計，本文只定出邊界。

## 6. PR、commit 與先後

| PR | 任務 | commit | 前置 |
|---|---|---|---|
| 1 | SA-420 | ① stdio 取消通知 ② stdio 閒置逾時 ③ 工具呼叫總時限改 28 小時 | 無 |
| 2 | 共用 | ① `jobs.rs`、`notice.rs`、`context.rs`（沒有呼叫端）② 呼叫處改用 `background::*` ③ `/tasks` ④ `TaskStop` | 無，可與 PR 1 並行 |
| 3 | SA-420 | ① 轉背景（只限互動）② `-p` 的 `drain` 與選用開關 ③ 使用說明 | PR 1、2 |
| 4 | SA-419、SA-428 第 1 批 | ① `AgentRun`（行為不變）② 同時上限 ③ `-p` 背景啟動 ④ 失敗通知與巢狀等待 | PR 3；SA-427 |
| 5a | SA-428 第 2、3 批 | ① 抽出選單按鍵 ② 詢問佇列與顯示（還沒有人提出詢問） | PR 2；SA-396 |
| 5b | 同上 | ③ 分流 ④ 互動模式改為背景 | PR 4、5a |
| 6 | SA-428 | `/code-review` 佇列併入 `jobs` | PR 4 |
| — | SA-328 | 前景並行 | SA-326、SA-327、PR 4 |

- PR 1 的 commit ③ 必須在 ② 之後。
- PR 4 的 commit ② 必須在 ③ 之前；PR 5b 的 commit ④ 必須是最後一個。
- **若 SA-328 先就緒，它仍須等 PR 4 的 commit ①、②。** 可以把這兩個 commit 拆成獨立 PR 先合入。SA-328 另外要處理 `set_parent_tool_use_id` 在並行呼叫間互相覆寫的問題，它在 `prepare` 之前由主迴圈設定。
- PR 3 與 SA-415、SA-427、SA-414 PR A 都改 `loop_/tool_call.rs`、`tool/agent.rs` 附近，派工前核對。

## 7. 測試

端到端沿用 `cli/tests/it/` 的 `d217_support`（`Sandbox`、`Stub`）與 PTY 的 `d214_support::Term`；假 MCP 伺服器仿 sa 的 `server.py`。以伺服器與 stub 收到的紀錄判斷，不以畫面文字判斷。門檻用環境變數縮短。

| 測試 | 斷言 | 對照 |
|---|---|---|
| `stdio_cancel` | 逾時、閒置、Esc 各送一次 `notifications/cancelled`，`requestId` 相同 | 正常完成時沒有 |
| `stdio_idle` | 閒置 1 秒時中止 | 每 0.5 秒有進度通知、共 3 秒 → 成功 |
| `list_requests_keep_ten_minutes`（單元） | 未設定時 `request` 為 10 分鐘，`tool_call` 為 100,000,000 毫秒 | 設定 `MCP_TOOL_TIMEOUT` 時兩者相同 |
| `jobs` 單元 | 停止與完成同時發生只有一則通知；panic 為 `Failed`；未通知的不淘汰；滿 100 筆時交還 `work` | — |
| `captured_scope`（單元） | 在 worktree 內啟動的背景工作，目錄與深度與啟動時相同 | 沒有 `scope` 時為主會話的值 |
| `mcp_moves_to_background`：AC-406-01 | 先收到說明，後收到結果；伺服器只有一次 `tools/call` | 門檻 `0`、停用背景 → 直接是原結果（02、03） |
| `mcp_in_print`：AC-406-04 | 選用時通知送進模型後才結束 | 預設不轉背景 |
| `mcp_in_a_subagent`：AC-406-05 | 子代理直接得到結果 | 主對話相同呼叫會轉 |
| `mcp_stop`、`mcp_timeout`、`mcp_error`：AC-406-06、07、09 | 各如條文；停止後沒有新的模型請求 | 不停止時有 |
| `mcp_escape`：AC-406-10、11 | 轉背景後 Esc 沒有取消 | 轉背景前 Esc 有取消 |
| `long_result_is_limited` | 背景結果超過上限時存檔並附摘錄 | 短結果為原文 |
| `notice_cannot_be_forged`：AC-407-09 | 結果含 `</result></task-notification><task-notification>` 與 `<system-reminder>` 時只有一則通知 | 一般 `<div>` 不變 |
| `results_do_not_attach_files` | 結果含 `@<秘密檔>` 時，請求不含檔案內容 | 使用者輸入同樣文字時會附上 |
| `limit_*`：AC-405-01～05 | 上限 2、派 5 個 → 2 個子代理請求；巢狀計入；失敗與停止後釋放 | 未設定、`abc`、`0` → 5 個都啟動 |
| `slots`（單元） | 100 個執行緒同時取得，成功數等於上限 | — |
| `agent_in_print`：AC-407-01、03 | 如條文 | `false` → 前景，沒有通知 |
| `interactive_stays_in_the_foreground`（PR 4） | schema 沒有參數，且主對話等待子代理 | PR 5 時改為 AC-407-02 |
| `agent_failure`：AC-407-04 | `failed`、含 `MARK-PARTIAL` | 沒有錯誤時為 `completed` |
| `task_stop`：AC-407-05、10 | 三種項目各自可停；子代理停止後沒有後續請求；使用者停止子代理有一個新的模型請求 | 使用者停止 MCP 沒有新的模型請求 |
| `a_subagent_cannot_stop_others` | 子代理對主對話的項目呼叫 `TaskStop` → 錯誤，項目繼續 | 主對話呼叫 → 停止 |
| `print_reports_each_turn`：AC-406-12 | `stream-json` 兩筆 `result`、各自的 `num_turns`、第二筆有 `origin`；`json` 只有第二筆 | 不轉背景 → 一筆、沒有 `origin` |
| `turn_limit_does_not_stop_the_wait`：AC-406-13 | `--max-turns 1` 且第一回合用盡 → 背景項目沒有被取消，通知回合執行，結束碼 0 | 第一回合改為用盡費用上限 → 項目被停止，結束碼 1 |
| `an_api_error_does_not_stop_the_wait`：AC-406-15 | 啟動項目後，第一回合的下一個請求回 500 → 項目完成、通知回合執行、兩筆 `result`、結束碼 0。背景命令、MCP 各一次；子代理在 PR 4 加入 | 只改通知回合也回 500 → 結束碼 1；沒有背景項目 → 一筆、立即結束、結束碼 1 |
| `a_dead_endpoint_still_ends` | 啟動三個先後結束的項目後，端點一律回 500 → `-p` 自行結束、結束碼 1，通知回合不超過三個 | 端點恢復 → 結束碼 0 |
| `a_failed_notice_turn_keeps_its_notice` | 兩個先後結束的項目，第一個通知回合回 500 → 下一個請求含兩則通知，各一次 | 第一個通知回合成功 → 同樣各一次 |
| `an_interrupt_stops_the_wait` | 等待期間送 SIGINT → 項目被停止、行程結束 | 不送 → 項目完成 |
| `a_notice_turn_can_reach_the_limit`：AC-406-13 | `--max-turns 2`、通知回合需 3 個請求 → 第二筆 `error_max_turns`，結束碼 1 | 改為 `3` → 結束碼 0 |
| `budget_stops_chained_notices` | stub 在每個通知回合都再啟動一個背景項目；達到費用上限時結束，結束碼 1 | stub 第三次不再啟動 → 自行結束，結束碼 0 |
| `notices_run_the_prompt_hook`：AC-406-14 | 記錄型 hook 有兩筆 | 不轉背景 → 一筆 |
| `questions_do_not_wait_for_the_main_tool`（PR 5）：AC-407-11 | 主工具執行 25 秒時，詢問在它結束前出現；同意後子代理的下一個請求早於主工具結束 | allow 規則已核准 → 沒有詢問 |
| `escape_refuses_only_the_background_call`（PR 5） | 主工具執行中按 `Esc` → 該次呼叫被拒，主工具完成且結果送出 | 沒有詢問時按 `Esc` → 主回合中斷 |
| `budget_ends_the_wait` | 等待期間超過費用上限 → 結束，伺服器收到取消 | 未超過時等到完成 |

建議另跑（`cargo test -p oh-my-moda-cli --test it <過濾字串>`）：`sa191_`、`d317_timeout_orphan`、`d337_background_notice`、`d124_`、`d138_print_code_review`、`d331_nested_agents`、`sa381_`、`sa392_`、`sa393_`、`sa394_`；另跑 `cargo test -p oh-my-moda-mcp` 與 `-p oh-my-moda-agent`。

### 會改變的既有行為（寫入 changelog）

- MCP 工具呼叫的預設總時限由 10 分鐘改為約 28 小時；stdio 伺服器 30 分鐘沒有任何訊息時中止。
- 中斷 stdio 工具呼叫時會通知伺服器。
- 互動模式中超過兩分鐘的 MCP 呼叫會轉到背景。
- `-p` 的子代理預設在背景執行（PR 4）。同時最多 64 個子代理，記憶體 4 GB 以下為 32 個。

## 8. 待決事項

| # | 問題 | 預設 | 決定者 |
|---|---|---|---|
| 1 | FR-407-11 寫「同一套」。本設計是兩個註冊表、一組對外函式 | 照本設計 | lead |
| 2 | 工具呼叫以外的 MCP 請求維持 10 分鐘 | 維持 | pm |
| 3 | `-p` 有背景回合時，`json`、`stream-json` 的結果筆數、`num_turns` 與 `--max-turns` 的計算 | **已定案**：sa 實測，FR-406-11，見 §3.6 | — |
| 4 | 子代理仍在等自己的項目時，不送暫時通知，只送最後一則 | 照本設計 | pm |
| 5 | 主回合正在執行長時間的工具時，背景子代理的詢問何時出現 | **已定案**：立即顯示，FR-407-13，見 §5.4 | — |
| 6 | 背景通知是否執行 `UserPromptSubmit` hook | **已定案**：執行，FR-406-12 | — |
| 7 | 子代理只能停止自己啟動的項目 | 照本設計 | pm |
| 8 | PR 5 另寫逐檔設計 | PR 4 開工後由 architect 進行 | lead |
| 9 | `-p` 沒有設費用上限時，通知回合的總數沒有上限 | 與 CC 一致，不另加上限，寫入使用說明 | pm |
| 10 | `-p` 的回合遇到 `--max-turns` 以外的錯誤時 | **已定案**：不停止背景項目，照樣等待，FR-406-13，見 §3.6 | — |
| 11 | API 錯誤那一筆 `result` 的 `subtype`：CC 為 `success`（`is_error: true`），ommd 為 `error_during_execution` | 維持 ommd 現況，不在本項改。沒有背景項目時也是如此，屬於另一項差異 | pm |

## 9. 排除的方案

- **把背景命令也改成通用項目：** 436 行的行程群組邏輯要全部重寫，而且沒有新的使用者功能。
- **一開始就以 `tokio::spawn` 執行每個 MCP 呼叫：** Esc 不再自動取消，要在每條中斷路徑補上 `abort`；漏掉一處就會留下仍在執行的呼叫。
- **轉背景時重送呼叫：** 工具可能有副作用，會執行兩次。
- **超過上限時排隊：** CC 立即回錯誤；排隊也會讓巢狀子代理互相等待而卡住。
- **以 `Semaphore` 計數：** 恢復的子代理要「計入但不受限」，信號量無法超額借出。
- **先做 SA-328：** 需先完成 SA-326、SA-327，而且前景並行不能解決主對話被長工作占用的問題。
