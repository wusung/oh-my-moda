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
- **不執行 `UserPromptSubmit` hook 是另一件事：** 目前背景命令的通知會執行該 hook。本設計不改，見 §8 第 6 點。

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

- 只處理 `jobs`。只有背景命令時維持現行行為：先印結果、再等待、不送模型。改變它不在本項範圍。
- text 輸出：每個回合的文字依序印出，中間空一行（CC 實測）。`json`、`stream-json` 的結果筆數與內容沒有實測，見 §8 第 3 點。
- 每一輪之前執行 `run_budget::check()`，超過費用上限時停止所有項目並以既有的錯誤結束。
- 回合失敗時不再等待，停止所有項目後結束。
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

主對話閒置時，輸入列正在讀取鍵盤；背景子代理不可自行開啟詢問畫面，兩者會搶按鍵。

**新檔 `agent/src/background/questions.rs`：** 背景子代理把詢問（代理類型、內容、選項）放入佇列並等待回覆，不碰終端。

- 閒置：`background_review.rs` `ready` 多檢查佇列；取出後由主執行緒以既有的 `Dialog` 顯示。輸入列的草稿要保留。
- 主回合進行中：由主迴圈在兩次工具呼叫之間取出並顯示。長時間的工具執行期間要等它結束，見 §8 第 5 點。
- 同時只顯示一個。`Esc` 只拒絕該次呼叫；目前的 Esc 處理會中斷整個回合（`terminal_prompt.rs:41` `refuse`），這條路徑必須分開。
- 子代理被停止時，佇列中的詢問一併移除；已顯示的畫面關閉。
- 沙箱網路同意、MCP 對話框也會詢問使用者，要經過同一個佇列。

**這是整份設計中風險最高的部分。** 開工前需要另外一份逐檔設計，本文只定出邊界。

## 6. PR、commit 與先後

| PR | 任務 | commit | 前置 |
|---|---|---|---|
| 1 | SA-420 | ① stdio 取消通知 ② stdio 閒置逾時 ③ 工具呼叫總時限改 28 小時 | 無 |
| 2 | 共用 | ① `jobs.rs`、`notice.rs`、`context.rs`（沒有呼叫端）② 呼叫處改用 `background::*` ③ `/tasks` ④ `TaskStop` | 無，可與 PR 1 並行 |
| 3 | SA-420 | ① 轉背景（只限互動）② `-p` 的 `drain` 與選用開關 ③ 使用說明 | PR 1、2 |
| 4 | SA-419、SA-428 第 1 批 | ① `AgentRun`（行為不變）② 同時上限 ③ `-p` 背景啟動 ④ 失敗通知與巢狀等待 | PR 3；SA-427 |
| 5 | SA-428 第 2、3 批 | ① 詢問佇列 ② 閒置與回合中的顯示 ③ 互動模式改為背景 | PR 4；另寫設計 |
| 6 | SA-428 | `/code-review` 佇列併入 `jobs` | PR 4 |
| — | SA-328 | 前景並行 | SA-326、SA-327、PR 4 |

- PR 1 的 commit ③ 必須在 ② 之後。
- PR 4 的 commit ② 必須在 ③ 之前；PR 5 的 commit ③ 必須是最後一個。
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
| `budget_ends_the_wait` | 等待期間超過費用上限 → 結束，伺服器收到取消 | 未超過時等到完成 |

建議另跑（`cargo test -p oh-my-moda-cli --test it <過濾字串>`）：`sa191_`、`d337_background_notice`、`d124_`、`d138_print_code_review`、`d331_nested_agents`、`sa381_`、`sa392_`、`sa393_`、`sa394_`；另跑 `cargo test -p oh-my-moda-mcp` 與 `-p oh-my-moda-agent`。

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
| 3 | `-p` 有背景回合時，`json`、`stream-json` 的結果筆數、`num_turns` 與 `--max-turns` 的計算 | 請 sa 實測；PR 3 commit ② 之前需要 | pm |
| 4 | 子代理仍在等自己的項目時，不送暫時通知，只送最後一則 | 照本設計 | pm |
| 5 | 主回合正在執行長時間的工具時，背景子代理的詢問何時出現 | 工具結束後；請 sa 實測 CC | pm |
| 6 | 背景通知是否執行 `UserPromptSubmit` hook | 維持現行（執行）；請 sa 實測 CC | pm |
| 7 | 子代理只能停止自己啟動的項目 | 照本設計 | pm |
| 8 | PR 5 另寫逐檔設計 | PR 4 開工後由 architect 進行 | lead |

## 9. 排除的方案

- **把背景命令也改成通用項目：** 436 行的行程群組邏輯要全部重寫，而且沒有新的使用者功能。
- **一開始就以 `tokio::spawn` 執行每個 MCP 呼叫：** Esc 不再自動取消，要在每條中斷路徑補上 `abort`；漏掉一處就會留下仍在執行的呼叫。
- **轉背景時重送呼叫：** 工具可能有副作用，會執行兩次。
- **超過上限時排隊：** CC 立即回錯誤；排隊也會讓巢狀子代理互相等待而卡住。
- **以 `Semaphore` 計數：** 恢復的子代理要「計入但不受限」，信號量無法超額借出。
- **先做 SA-328：** 需先完成 SA-326、SA-327，而且前景並行不能解決主對話被長工作占用的問題。
