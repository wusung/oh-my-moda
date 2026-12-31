# SA-326／SA-327：合併工具執行路徑、唯讀工具並行

- 日期：2027-01-01　作者：architect　依據：REQ-300、REQ-309、REQ-047、SA-420 設計
- 狀態：設計。**沒有編譯，也沒有執行 `cargo test`。** 對 ommd 的描述來自讀 main（00b661a18）。
- Claude Code（CC）的行為引用 REQ-300 的 C1～C12 與 SA-346 交接單的實測表，本文沒有另外實測。

## 1. 結論

1. **main 沒有任何部分實作。** `run` 與 `run_streaming` 仍各有一份依序執行的迴圈，也沒有 SA-326～328 的分支。
2. **合併以 `run` 為準。** `run_streaming` 只剩遠端控制使用，它多做的判定是重複的，而且造成一個缺陷：**相同的工具呼叫第 2 次就被中止，應為第 3 次**（§3 第 1 項）。
3. **並行在同一個 tokio 工作內進行，不用 `tokio::spawn`。** Esc 丟棄回合時全部一起停止，執行範圍（`task_local`）也不會遺失。
4. **只改迴圈不會變快。** `read`、`glob`、`grep` 是同步讀檔，中途不讓出執行緒；放進同一個工作仍會依序執行。必須先移到阻塞執行緒，Esc 才能在搜尋大目錄時生效。
5. **FR-300-12 與 CC 實測衝突，需要 pm 修改**（§8 第 1 點）。
6. **SA-326 與 SA-420 PR 4 不互為前置。** SA-328 需要 SA-327 與 SA-420 PR 4 都完成。

## 2. ommd 現況

簡寫：`agent/`＝`crates/oh-my-moda-agent/`，`cli/` 相同。

| 項目 | 位置 |
|---|---|
| `run` 的工具迴圈 | `agent/src/loop_.rs:336` |
| `run_streaming` 的工具迴圈 | `agent/src/loop_/streaming.rs:86`，約 75 行，另做一次判定 |
| 使用 `run_streaming` 的產品程式 | 只有 `cli/src/remote_control/session.rs:217` |
| 單一呼叫 | `loop_/tool_call.rs:26` `process_tool_call`、`:137` `exec_single_tool`，都要 `&mut self` |
| 中途出錯時補齊結果 | `loop_/max_turns.rs:179` `stop_after_tool_error` |
| 整批結束 | `loop_/post_tool_hook.rs:185` `finish_tool_batch` |
| 中斷時補齊結果 | `agent/src/history/live_turn.rs:152`，以一個布林值記錄「第一個沒有結果的呼叫正在執行」，前提是依序執行 |
| 唯讀宣告 | `Tool::read_only_hint`，用於 plan 模式。`AskUserQuestion` 也回傳 `true`，**不可拿來判斷能否並行** |
| 同步讀檔 | `tool/read.rs:67`、`tool/glob.rs:52`、`tool/grep.rs:113` |

`process_tool_call` 的 `tool_results` 參數只有寫入，沒有任何地方讀取，合併時刪除。

## 3. 兩條路徑的差異與採用結果

「可達」指產品中是否會發生。遠端控制把模式限制為 `Manual`、`Plan`、`DontAsk`，清空 allow 規則，並設定本機核准者（`remote_control/host_tools.rs` `only_ask`）。

| # | 差異 | `run` | `run_streaming` | 採用 | 可達 |
|---|---|---|---|---|---|
| 1 | 無進展偵測 | 每次呼叫登記一次 | 登記兩次（`streaming.rs:91` 與 `tool_call.rs:37`）。第一次呼叫計為 2，第二次計為 3 而中止 | `run` | **是，現有缺陷** |
| 2 | 權限判定 | 一次 | 兩次 | `run` | 是，結果相同 |
| 3 | 閘門拒絕 | 記入拒絕清單、顯示標頭 | 都沒有 | `run` | 是；遠端不顯示畫面，沒有事件輸出 |
| 4 | 不顯示提示的模式遇到詢問 | 交給回答流程 | 提早拒絕（`auto_denied_message`） | `run` | 否；`DontAsk` 在閘門就拒絕 |
| 5 | 分類器失敗 | 詢問一次 | 核准後再判定、再詢問；出錯時直接返回，沒有補齊工具結果 | `run` | 否；遠端沒有 `auto` |
| 6 | 工具結果事件 | 送出 | 不送 | `run` | 否；遠端沒有事件輸出 |
| 7 | 結果交給 callback | 沒有 | 每個結果一次，以 `\0` 開頭 | 保留為選用參數 | 是；遠端用它說明如何開放工具 |
| 8 | 重設子代理群組代號 | 不重設，不同回合的子代理共用同一個代號 | 每批重設 | `run_streaming` | 是，`-p` 與互動模式的重試事件 |

**安全核對：** 第 4 項移除提早拒絕後不會放寬。`DontAsk` 在遠端同時設為 `PermissionPrompts::Deny`，`local_approval.rs` `ask_with` 會在詢問之前拒絕。這一點要有測試。

工具執行以外的差異維持不變：即時文字、斷線保留的文字、回傳值前綴、`StopState::streamed()`。本項只合併工具執行。

## 4. SA-326：一份工具執行路徑

### 4.1 新檔 `agent/src/loop_/tool_batch.rs`

```rust
/// 每個工具結果的接收者；只有遠端控制使用。
pub(super) type OnResult<'a> = &'a mut (dyn FnMut(String) -> BoxFuture<'static, ()> + Send + 'a);

/// 一個回合中，各批次共用的狀態。
pub(super) struct TurnState<'a> {
    pub messages: &'a mut Vec<Generation>,
    pub guard: &'a mut LoopGuard,
    pub fallback: &'a mut TurnFallback,
    pub turn: u32,
}

impl AgenticLoop {
    /// 執行一次回覆中的全部工具呼叫，每個呼叫加入一筆結果。`Err` 時結果已補齊。
    pub(super) async fn run_tool_batch(&mut self, generation: &Generation, arguments: Option<&Value>, state: TurnState<'_>, on_result: Option<OnResult<'_>>) -> Result<(), anyhow::Error>;
}
```

- 內容依序為：`reset_agent_group_id`、`record_assistant_tool_calls`、逐一 `process_tool_call`、`push_tool_result`、`on_result`。出錯時呼叫 `stop_after_tool_error`。
- 呼叫處：`loop_.rs` 的 `run` 傳 `None`；`streaming.rs` 的 `run_streaming` 傳 `Some(&mut callback)`。之後兩者各自呼叫 `finish_tool_batch`。
- 呼叫時以 `Box::pin` 放在堆上。巢狀子代理會重複這一層，內嵌在堆疊會讓 debug 版提早溢位（`permission_request.rs:83` 有同樣的說明）。
- `callback` 的文字格式改由 `events::tool_result_message(...).text` 產生，不另外組字串。

刪除：`streaming.rs` 的判定區塊、`should_show_permission_notification`、`auto_denied_message`。`prepared_gate` 只剩測試使用，改為 `#[cfg(test)]`。`process_tool_call` 的 `prepared` 參數刪除，一律自行執行 hook，同一個呼叫只會執行一次。

### 4.2 單一呼叫改為 `&self`

並行時多個呼叫同時借用迴圈，因此 `process_tool_call`、`exec_single_tool`、`refuse`、`classifier_failed_denied`、`run_post_tool_hooks`、`tool_result_text`、`show_hook_output`、`show_system_messages`、`show_permission_hook`、`report_denial`、`emit` 都改為 `&self`。

```rust
/// 一個呼叫的結果。
pub(super) struct Done {
    pub text: String,
    pub is_error: bool,
    /// 進度摘要的一行；由批次依呼叫順序交給 `LoopGuard::record`。
    pub progress: String,
}
pub(super) async fn process_tool_call(&self, call: &ToolCall, arguments: Option<&Value>, render: bool) -> Result<Done, anyhow::Error>;
```

| 目前改寫的狀態 | 改法 |
|---|---|
| `guard`、`tool_results` 參數 | 移除。無進展登記移到批次；摘要由 `Done.progress` 帶回 |
| `event_sink` | 型別改為 `Mutex<Option<…>>`，與 `Agent::event_sink` 相同。每個事件鎖一次，不跨 `await` 持有 |
| `hook_contexts`、`pending_amend`、`touched_files` | 元素加上呼叫 id，取出時依呼叫順序排序 |
| `hook_stop` | `Mutex<Vec<(呼叫 id, HookStop)>>`；取呼叫順序最前者 |
| `skill_launches` | `Mutex<Vec<…>>` |

- `Heartbeat::during` 改收 `&Mutex<Option<…>>`，不再把接收者整個取走。否則同時執行的其他呼叫送不出事件。
- 直接設定 `loop_.event_sink` 的測試要改寫法，目前有 agent `tests/it` 四個檔與 `src` 兩個測試檔。

## 5. SA-327：並行

### 5.1 讀取工具移到阻塞執行緒：新檔 `agent/src/tool/blocking.rs`

```rust
/// 在阻塞執行緒執行 `work`。future 被丟棄時 `Cancelled` 變為真；`work` 逐檔檢查後提早結束。
pub(super) async fn run<T: Send + 'static>(work: impl FnOnce(&Cancelled) -> anyhow::Result<T> + Send + 'static) -> anyhow::Result<T>;
```

- 呼叫處：`read.rs` `invoke`、`glob.rs` 與 `grep.rs` 的 `invoke_filtered`。`grep`、`glob` 每處理一個檔案檢查一次 `Cancelled`。
- **必須帶入兩個執行範圍：** `read_fence` 的圍欄與 `output_limit` 的上限。**`read_fence::allows` 在沒有範圍時一律放行**，漏帶就會列出圍欄外的檔案。`run` 在呼叫端先取值，再於阻塞執行緒內以 `sync_scope` 還原；`read_fence.rs` 需加 `current()`。
- `Tool::invoke_filtered` 的參數由 `&HiddenPaths` 改為 `&Arc<HiddenPaths>`，才能帶進執行緒。
- 工作 panic 時回傳工具錯誤，不結束行程。
- `webfetch` 與 MCP 已經是非同步，不必改。

### 5.2 可並行的宣告

```rust
// tool/mod.rs，trait Tool
/// 以 `args` 執行時，可與同一回覆的其他唯讀呼叫同時進行。預設 `false`。
fn parallel_safe(&self, _args: &Value) -> bool { false }
```

覆寫處：`ReadTool`、`GlobTool`、`GrepTool`、`WebFetchTool` 回 `true`；`McpServerTool` 回 `self.read_only_hint()`，非布林值已視為 `false`。REQ-300 的 `fs` 工具已在 D-182 移除。其他工具不改，包括讀取 MCP 資源的工具。

此宣告不影響權限。SA-327 的宣告都與參數無關，hook 改寫參數後不會變成不可並行；FR-300-02 (f) 由 SA-328 實作。

### 5.3 分批與執行：`loop_/tool_batch/plan.rs`、`loop_/tool_batch/parallel.rs`

```rust
// plan.rs
/// 依呼叫順序切成區段；連續的可並行呼叫為一段，其他各自一段。
pub(super) fn split(calls: &[ToolCall], safe: impl Fn(&ToolCall) -> bool) -> Vec<Range<usize>>;
/// `CLAUDE_CODE_MAX_TOOL_USE_CONCURRENCY`；無效值警告一次並視為未設。
pub(super) fn limit() -> Option<NonZeroUsize>;

// parallel.rs
pub(super) struct GroupEnd { pub done: Vec<Option<Done>>, pub stopped: Option<(usize, anyhow::Error)> }
impl AgenticLoop {
    pub(super) async fn run_group(&self, calls: &[ToolCall], arguments: Option<&Value>, limit: Option<NonZeroUsize>) -> GroupEnd;
}
```

- `run_group` 使用 `FuturesUnordered`，執行數低於上限時依呼叫順序補入下一個。上限涵蓋 hook、詢問與執行。
- 一段只有一個呼叫時，走原本的依序路徑，畫面與順序不變。
- 整段完成後，依呼叫順序執行 `push_tool_result`、`guard.record` 與 `on_result`。會話檔、請求與 `stream-json` 的 `tool_result` 都是呼叫順序。

**無進展偵測：** 整批開始前依序登記全部呼叫。第 N 個觸發時，先完整執行它前面的呼叫，再中止。結果與依序執行相同，不受完成先後影響。

**批次中途結束：**

| 原因 | 行為 |
|---|---|
| hook 的 `continue: false` | 同批其他呼叫照常完成，之後結束回合。與 CC 實測及現行相同（§8 第 1 點） |
| `PermissionRequest` hook 要求中斷、費用上限、詢問時發生錯誤 | 不再補入新的呼叫，丟棄執行中的呼叫。已完成者保留真正的結果；被丟棄者為 `Not completed: the turn was stopped by another tool call`；沒有開始的沿用 `stop_after_tool_error` 現有文字 |
| 多個呼叫同時出錯 | 先取完所有已就緒的結果，再採用呼叫順序最前者 |

`stop_after_tool_error` 目前假設「一個目前的呼叫＋其後全部未執行」。改為接收 `GroupEnd`，已有結果的呼叫不可再補一筆。

### 5.4 詢問與畫面：新檔 `loop_/tool_batch/display.rs`

```rust
/// 終端的使用權；標頭、詢問與結果在同一次持有內印出。
pub(super) struct Terminal(tokio::sync::Mutex<()>);
```

| 情況 | 順序 |
|---|---|
| 一段只有一個呼叫 | 先印標頭 → 詢問 → 執行 → 結果，與現在相同 |
| 並行，不需詢問 | 執行 → PostToolUse hook → 取得使用權 → 標頭、結果、hook 訊息 |
| 並行，需要詢問 | 取得使用權 → **重新判定權限** → 標頭 → 詢問 → 執行 → 結果 |

- **取得使用權後要重新判定。** 等待期間，使用者可能在前一個詢問選了「不再詢問」；依序執行時，第二個呼叫不會再問。重新判定只執行規則，不再送分類器。
- 持有使用權的呼叫執行時，其他已放行的呼叫繼續執行，只是延後印出。
- 需要詢問的呼叫等於依序執行。例如 Manual 模式的三個 WebFetch 仍逐一詢問、執行，與現在相同。
- `run_post_tool_hooks` 拆成「執行」與「顯示」，hook 才能同時執行。
- 並行期間只有一個動畫列，由 `run_group` 啟動，標籤為工具名稱與數量，例如 `Read ×3`。個別呼叫不啟動動畫；印出內容前先呼叫 `progress_line::erase()`。
- 本機核准者（遠端控制）的詢問也要先取得使用權。

### 5.5 中斷

`live_turn.rs` 的 `tool_running: bool` 改為：

```rust
running: HashSet<String>,
finished: HashMap<String, (String, bool)>,   // 已完成、尚未寫入歷史
```

- `tool_started(id)`：呼叫處 `interrupted.rs:86` `mark_tool_started`，加上呼叫 id 參數。
- `tool_finished(id, text, is_error)`：`run_group` 收到每個結果時呼叫。
- `finish_interrupted` 對缺少結果的呼叫，依序採用：`finished` 的真正結果、`RUNNING`、`SKIPPED`。
- `recorded` 寫入工具結果時，移除該 id。

## 6. PR 與 commit

| PR | 任務 | commit | 前置 |
|---|---|---|---|
| 1 | SA-327 | ① 讀取工具移到阻塞執行緒 ② 中斷紀錄改為逐一呼叫 | 無，可先派 |
| 2 | SA-326 | ① `run_tool_batch`，`run` 改用（行為不變）② `run_streaming` 改用並刪除重複判定（§3）③ 單一呼叫改為 `&self`（行為不變） | SA-415 合入 |
| 3 | SA-327 | ① `parallel_safe`、`split`、`limit`（沒有呼叫端）② `Terminal` 與顯示順序 ③ `run_group` 啟用並行 ④ 使用說明與 changelog | PR 1、2；§8 第 1 點 |

- PR 2 ② 完成後，以 `--write-baseline` 移除 `scripts/module-baseline.json` 中 `run_streaming` 的 180 行，並刪除 `loop_.rs` 對應的行。
- SA-415、SA-427、SA-414 PR A、SA-420 PR 3 也可能改 `loop_/tool_call.rs` 附近。派 PR 2 前核對進行中的分支，**不要與它們同時進行**。

### 與 SA-420 PR 4 的分工

| 範圍 | 負責 |
|---|---|
| `loop_/tool_batch*`、`loop_/tool_call.rs`、`streaming.rs` | SA-326、SA-327 |
| `tool/agent.rs`、`tool/agent/run.rs`、`background/slots.rs` | SA-420 PR 4 |
| `reset_agent_group_id` 移到批次開頭 | SA-326。PR 4 不要改 `loop_forward.rs` |
| `tag_agent_tool_call` 以共用欄位傳遞每次呼叫的資料 | 兩者都不改。子代理仍依序啟動，`prepare` 在下一次呼叫之前就讀完 |
| 上述欄位改為每次呼叫各自傳入 | SA-328 |
| 同時上限 | SA-420 PR 4；與 `CLAUDE_CODE_MAX_TOOL_USE_CONCURRENCY` 無關，兩者各自計算 |

兩邊沒有共同修改的檔案，可以同時進行，先後不限。

**SA-328 開工前還要處理：**
1. 子代理呼叫的資料改為各自傳入。
2. Bash 的 `parallel_safe` 使用 REQ-304 的判定函式，並實作 FR-300-02 (f)。
3. 子代理有自己的迴圈與自己的 `Terminal`；並行時要共用同一個。直接共用會讓外層持有、內層等待而卡住，需另外設計。

## 7. 測試

agent 測試沿用 `d065_missing_tool_message`、`sa346_streaming_stop` 的假模型；端到端沿用 `cli/tests/it/d217_support`（`Sandbox`、`Stub`、PTY）。以 hook 記錄的起訖時間判斷是否重疊。

| 測試 | 斷言 | 對照 |
|---|---|---|
| `streaming_stops_at_the_third_repeat`（PR 2） | `run_streaming` 相同呼叫執行 2 次，第 3 次中止 | `run` 相同；main 只執行 1 次 |
| `gate_runs_once`（PR 2） | 兩條路徑對一個呼叫各只執行一次 hook、只問核准者一次 | — |
| `remote_dont_ask_never_asks`（PR 2） | `DontAsk`＋核准者：核准者收到 0 次詢問，工具沒有執行 | `Manual`：收到 1 次 |
| `agent_group_changes_per_batch`（PR 2） | 兩個回合的子代理代號不同 | 同一批的兩個相同 |
| `fence_applies_in_the_blocking_thread`（PR 1） | 有圍欄時，`grep`、`glob` 結果不含指向外部的連結 | 沒有圍欄時包含 |
| `long_read_is_still_saved`（PR 1） | 過長的讀取存檔並附摘錄 | 短的為原文 |
| `escape_stops_a_search`（PR 1，PTY） | 搜尋大目錄時按 Esc，2 秒內回到輸入 | 不按時會完成 |
| `interrupted_batch_keeps_finished_results`（PR 1，單元） | 已完成者為真正結果，執行中與未開始者各為對應文字 | — |
| `split`（單元） | C3 的四個呼叫切成 1、1、2 | 全部唯讀為一段 |
| AC-300-01、02、03、10 | 如條文，`-p` 與互動模式都測 | 02、03 即為對照 |
| AC-300-04、05、06、07、15 | 如條文 | 如條文 |
| `reads_really_overlap` | 兩個 MCP 唯讀呼叫由伺服器互相等待，都能完成 | 上限設 `1` 時，第一個等到逾時 |
| AC-300-09 | Esc 後沒有殘留子程序，下一個請求合法，已完成的 Read 保留內容 | — |
| AC-300-11 | 三個相同的 Read：執行 2 個，第 3 個中止 | 兩個相同的不中止 |
| AC-300-13（前半） | 改寫為另一個路徑後仍重疊 | — |
| AC-300-14 | 依 §8 第 1 點修改後的條文 | — |
| `only_one_question_at_a_time`（PTY） | 兩個 WebFetch 逐一詢問；同批的 Read 在回答之前已完成 | — |
| `do_not_ask_again_covers_the_next_call`（PTY） | 第一個選「不再詢問」，同網域的第二個不再詢問 | 選「只這一次」時仍詢問 |
| `headers_stay_with_results`（PTY） | 每個標頭的下一列是自己的結果 | — |
| `interrupt_from_a_permission_hook` | 執行中的呼叫為 FR-300-12 文字，已完成者保留，結束碼 1 | 沒有 `interrupt` 時全部完成 |

建議另跑：
- `cargo test -p oh-my-moda-agent`。
- `cargo test -p oh-my-moda-cli --test it <過濾字串>`：`sa346_`、`d196_`、`d217_`、`d163_`、`d176_`、`d188_`、`d111_`、`d148_`、`d314_`、`sa172_`、`sa348_`、`sa355_`、`sa395_`、`remote_control`。

### 會改變的既有行為（寫入 changelog）

- 遠端控制：相同的工具呼叫由第 2 次中止改為第 3 次中止。
- 同一回覆的唯讀工具同時執行；畫面在各自完成後才顯示標頭與結果。
- 同批的 PreToolUse、PostToolUse hook 可能同時執行。**寫入同一個檔案的 hook 要自行處理並行**，使用說明需註明。
- 不同回合的子代理重試事件使用不同的 `tool_use_id`。

## 8. 待決事項

| # | 問題 | 預設 | 決定者 |
|---|---|---|---|
| 1 | FR-300-12 要求 `continue: false` 時停止同批其他呼叫；SA-346 實測 CC 為「同一批兩個工具都執行完才結束」，main 也是如此 | 照 CC：從 FR-300-12 移除 `continue: false`，AC-300-14 改為「其他呼叫完成後結束，三筆都是真正結果」 | pm |
| 2 | FR-300-12 要求無進展偵測中止時停止執行中的呼叫；AC-300-11 要求與依序執行相同 | 先完成前面的呼叫，再中止 | pm |
| 3 | 沒有開始的呼叫沿用現有文字，不用 FR-300-12 的統一文字 | 沿用；現有文字寫明原因 | pm |
| 4 | 整段完成後才送出 `tool_result` 事件；CC 依完成先後 | 照 FR-300-06 的呼叫順序 | pm |
| 5 | 遠端控制第 2 次就中止的缺陷，是否另登錄並先修 | 不另修，由 PR 2 ② 一併處理 | lead |

CC 的兩件事沒有實測，不擋開工：並行中多個詢問的順序、Esc 中斷並行批次時的結果文字。可請 sa 排入下一輪。

## 9. 排除的方案

- **保留兩條路徑，只抽出共用函式：** 重複判定仍在，並行要接兩次，不符合 NFR-300-02。
- **把整個 `run_streaming` 併入 `run`：** 即時文字、斷線文字與回傳值都不同，屬於遠端控制的行為改動，不在本項範圍。
- **以 `tokio::spawn` 執行每個呼叫：** Esc 要逐一中止，並需重建所有執行範圍；迴圈也要改成可共享的擁有型別。
- **以 `block_in_place` 包住讀檔：** 它會卡住整個工作，同一工作內的其他呼叫不會前進。
- **用 `read_only_hint` 判斷能否並行：** `AskUserQuestion` 也是唯讀，會變成同時詢問。
- **依完成先後寫入結果：** PM 已裁決依呼叫順序（OQ-1）。
