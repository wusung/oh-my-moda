# SA-420 PR 5：背景子代理的詢問立即顯示（逐檔設計）

- 條文：REQ-407 FR-407-01、07、08、13～16；AC-407-02、06、07、11～14。
- 2027-01-01 更新：依 FR-407-14～16（d66473482，CC 2.1.358 實測）改 `Ctrl+C`、詢問順序、`1 of 2` 與 `Shift+Tab`；證據在 `oh-my-moda/docs/architecture/SA-420/probes-pr5b/`。
- 上層設計：同目錄 `design.md` §5.4。**本文取代 §5.4 的顯示方式與 `ScreenLease`**，其餘不變。
- 基準：main `bd6f5879b`；SA-396 分支 `f3687421f`；SA-420 PR 1 分支 `ce174a4e1`。PR 2～4 還沒有分支，介面以 `design.md` 為準。
- 依據是讀程式與既有的 CC 擷取。**沒有編譯，沒有跑 `cargo test`。**

## 1. 結論

1. **不做 `ScreenLease`。** 背景詢問整個畫在固定底部區（內容加選單），對話區照常捲動。主工具的輸出、動畫、串流文字都不必延後，也不必在印出的地方加鎖。SA-327 不受影響。
2. **背景詢問不讀 stdin。** 讀鍵的仍是現有的兩處：回合中的 Esc 監看器、閒置時的輸入列。它們讀到按鍵後先交給詢問，詢問不要的才照原路處理。因此不經過 `Prompt`、`report_esc`、`cancel_prompts`、`permission::Asking`，主回合中斷不會誤取消背景詢問，背景詢問的 Esc 也不會中斷主回合。`Ctrl+C` 是訊號，不經過讀鍵者，另由 §4.9 攔截。
3. **一次只有一個詢問在畫面上，依提出先後顯示**，不分主對話或背景子代理；兩個以上時標示 `1 of 2`。只有前面的背景詢問無法顯示時（終端太小、沒有讀鍵者），主對話才先問。
4. 拆成兩張 PR。**PR 5a（commit ①②，使用者看不到差異）只需要 PR 2 與 SA-396，不必等 PR 4；** PR 5b（commit ③④）等 PR 4。

結論 1 的依據：CC 2.1.358 在詢問顯示期間，主工具的計時持續前進（`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-428/out/turns3.txt`，`perm-during-tool`：6s → 12s → 17s）。`design.md` 原寫「輸出與動畫延後到詢問關閉」，與 CC 不同，更正。

## 2. ommd 現況

| 位置（main） | 現況 | 對本項的影響 |
|---|---|---|
| `agent/src/loop_/terminal_prompt.rs:20` `ask` | 權限詢問唯一的終端入口；內容印在對話區，選單在底部區 | 在這裡分流 |
| 同檔 `refuse`、`ui/src/stdin_gate/menu.rs` 的 Esc | 呼叫 `report_esc()`，中斷主回合 | 背景詢問不可走到 |
| `ui/src/stdin_gate.rs` `cancel_prompts` | 主回合中斷時取消**全部** `Prompt` | 背景詢問不使用 `Prompt` |
| `cli/src/turn_interrupt.rs:90` | 以 `permission::asking()` 判斷中斷原因 | 背景詢問不可設定它 |
| `cli/src/turn_interrupt/esc_watch.rs` | 回合中的讀鍵者，每週期約 100 ms；主對話詢問時不讀 | 接點一 |
| `cli/src/interactive/bar_input.rs` `Waiter::run` | 閒置的讀鍵者，每 100 ms 一次；`network_consent::Asking` 已有「先給詢問，不要再照常處理」的做法 | 接點二，照同一做法 |
| `cli/src/bottom_bar.rs:524` `Turn::drop` | 清掉 `menu`、`asking` | 背景詢問用新欄位，不受影響 |
| `cli/src/bottom_bar/menu.rs` `usable` | 只在回合中能畫選單 | 背景詢問另有函式 |
| `agent/src/tool/agent/parent_mode.rs:17` | 子代理沒有 `AskUserQuestion`、`EnterPlanMode`、`ExitPlanMode` | 背景子代理只剩權限詢問 |

- **沙箱網路同意不必改。** 它不等待回答（連線先拒絕），只在閒置時顯示，並由共用的 `SessionRules` 收集，子代理的主機也在內。背景詢問顯示時它讓位，之後再出現。
- **MCP 對話框不必處理。** ommd 沒有實作 elicitation（只有 hook 事件名稱）。

## 3. 畫面與按鍵

```
（對話區：主工具輸出、串流文字照常捲動）
 Bash command · from the general-purpose agent                1 of 2
    touch kidfile
 Do you want to proceed?
 ❯ 1. Yes
   2. No
 tab to amend · esc to cancel
────────────────────────────
❯ 草稿
```

- 右上角的 `1 of 2` 只在有兩個以上的詢問時出現。回答第一個之後，下一個顯示 `2 of 2`；全部回答完才重新計數。
- 詢問取代進度列，按鍵提示緊貼上分隔線。這符合 FR-316-08，既有的「等待核准」判讀腳本也能沿用。
- **內容必須在底部區**：印在對話區的話，會被主工具的輸出捲走，使用者會核准看不到的內容。
- **內容放不下時：** 全文以 `terminal_output::print` 在對話區印一次，底部區顯示開頭幾列，最後一列為 `    … N more lines — scroll up to review`。
- **高度：** 標題 1 列、內容或提示至少 2 列、選單至少 3 列，合計 6 列，終端至少 12 列。不足時底部區只顯示 `Enlarge the terminal to answer the <代理> agent`，不接受回答，子代理繼續等。

| 按鍵 | 詢問完整顯示且沒有草稿 | 有草稿 |
|---|---|---|
| `↑` `↓`、數字、`Enter`、`Tab`、規則文字；有對應選項時的 `Shift+Tab` | 與主對話的選單相同 | 進草稿；`Enter` 送出或排隊草稿 |
| `Esc`、`Ctrl+D` | **只拒絕這一次** | `Esc` 只拒絕這一次，草稿保留；`Ctrl+D` 編輯草稿 |
| 選 `No`、沒有附說明 | **只拒絕這一次**（主對話的選單會中斷回合） | — |
| `Ctrl+C` 一次 | 沒有作用：不拒絕、不中斷主回合、不結束程式 | 閒置時清空草稿；回合中沒有作用 |
| `Ctrl+C` 兩次（800 ms 內） | 只拒絕這一次，程式不結束 | 同左；閒置時清空草稿的那一次不計 |
| `Shift+Tab`，沒有「切換 accept edits」選項時 | 游標移到第 1 項並開始輸入附加說明；不切換權限模式 | 進草稿 |
| 選「切換 auto」 | 核准這一次，整個會話（含主對話）切為 auto | — |
| 貼上、一次多個字 | 進草稿 | 進草稿 |

| 主對話狀態 | 行為 |
|---|---|
| 工具執行中、串流中 | 最慢約 100 ms 後顯示 |
| 閒置 | 同上 |
| 主對話正在詢問，或比它先提出詢問 | 等它結束再顯示 |
| 回合結束回到輸入列、通知觸發新回合 | 先收起、再由下一個讀鍵者畫出；游標與已輸入的說明保留。空檔中的按鍵進草稿，不會成為回答 |
| `/` 或 `!` 命令執行中 | 沒有讀鍵者，不顯示，結束後顯示 |

CC 只實測了間隔 0.3 秒的兩次 `Ctrl+C`；800 ms 沿用 ommd 既有的 `Ctrl+D` 時限。

**避免誤答（沿用 D-149、D-300）：** 每次從「未顯示」變成「顯示」，先畫沒有游標的選單，把已送達的按鍵照原路處理（`Esc` 仍中斷主回合），再顯示游標。縮放期間視為未顯示。

## 4. 逐檔改法

### 4.1 `ui/src/stdin_gate/menu/keys.rs`（新檔，commit ①）

把 `menu.rs` 的 `Asking`、`start_editing`、`Press`、`classify`、`moves`、`one_sequence` 搬來，去掉對 `Host`、`report_esc`、pending 的依賴。

```rust
/// 一個選單的按鍵狀態；不碰終端與 stdin。
#[derive(Default)]
pub struct Keys { cursor: usize, editor: Option<Editor>, drafting: bool, cleared: Option<Instant> }

pub enum Step {
    Stay,
    Chosen(Chosen),
    /// Esc；`rest` 是同時送達、屬於草稿的位元組。
    Escape { rest: Vec<u8> },
    Eof,
    /// 不是回答：交給草稿。
    Draft(Vec<u8>),
}

impl Keys {
    /// 每次畫出或按鍵之前更新；由有變成沒有時開始 COOLDOWN。
    pub fn set_draft(&mut self, draft: bool);
    pub fn shown(&self) -> Shown;
    pub fn press(&mut self, bytes: &[u8], menu: &mut Menu, check: &RuleCheck) -> Step;
}
```

- `ask_menu` 改用 `Keys`：`Escape` → 草稿處理後 `report_esc()` 並回 `cancelled()`；`Eof` → 原本的錯誤；`Draft` → 原本的 `draft()`，再 `set_draft(has_pending())`。**行為不變。**
- `Ctrl+D` 的既有特例（輸入列為空時略過、清空後移除）留在 `ask_menu` 的 `draft()`。
- SA-357 改 `Enter` 判讀時只需改 `classify` 一處，兩種詢問同時生效。

### 4.2 `agent/src/approval_prompt/dialog.rs`（commit ①）

- `title: &'static str` 改為 `String`。`heading` 不變；`self.title == TOOL_USE` 的判斷改存成 `lists_tool: bool`，否則加上代理名稱後會失效。
- 抽出 `fn body(&self, label, request, width) -> Body`，`render` 改為呼叫它。
- 新增：

```rust
/// 標題加上 ` · from the <名稱> agent`。名稱來自代理檔，不可信：經 `visible_inline`，最長 40 欄。
pub fn from_agent(self, name: &str) -> Self;
/// 折好的內容，標題為第一列；第二個值表示內容有省略。
pub fn lines(&self, label: &str, request: &Request, width: usize) -> (Vec<String>, bool);
```

### 4.3 `agent/src/background/questions.rs`（新檔，commit ②）

```rust
struct Question { id: u64, agent: String, lines: Vec<String>, menu: Menu, keys: Keys, reply: Option<Reply> }
enum Reply { Chosen(Chosen), Refused }
#[derive(Default)]
enum Entry { Main { id: u64 }, Agent(Question) }
struct Board {
    entries: VecDeque<Entry>,   // 依提出先後
    showing: Option<u64>,       // 顯示中的背景詢問，或已輪到的主對話詢問
    can_show: bool,             // 讀鍵者能畫出背景詢問
    answered: usize,            // 這一批已回答幾個；entries 清空時歸零
    next: u64,
}
static BOARD: Mutex<Board>;

// 代理端
/// 詢問並等待。future 被丟棄時（子代理停止、離開）由 guard 移除該項。
pub(crate) async fn ask(agent: &str, label: &str, request: &Request<'_>, offers: &Offers, cancel: Option<CancelToken>) -> (Answer, Option<String>);
/// 主對話詢問之前呼叫，輪到時返回；回傳值保留到詢問結束。
pub(crate) async fn main_turn() -> MainAsk;

// CLI 端：只有讀鍵者可以呼叫
pub struct Front { pub id: u64, pub agent: String, pub lines: Vec<String>, pub menu: Menu, pub shown: Shown }
/// 顯示中的是第幾個、共幾個；只有一個時為 `None`。
pub fn position() -> Option<(usize, usize)>;
/// 取得要顯示的詢問並標為顯示中。沒有詢問，或輪到主對話時為 `None`。
pub fn front(draft: bool) -> Option<Front>;
/// 沒有畫出、收起或讀鍵者結束時呼叫。
pub fn hidden();
pub enum Pressed { Pass, Used, Draft(Vec<u8>) }
pub fn press(id: u64, bytes: &[u8]) -> Pressed;
```

規則：

- `front`、`press`、`main_turn` 的判斷都在同一把鎖內。**持鎖期間不印出、不畫底部區、不等待。**
- `front`：`showing` 已有背景詢問時一律回同一項，不換題。否則最前面的一項是 `Agent` 才回它；是 `Main` 時回 `None`。呼叫時設 `can_show = true`。
- `hidden`：清除背景的 `showing`，並設 `can_show = false`。
- `press`：`id` 必須等於 `showing`，否則 `Pass`。`Escape`、`Eof` → `Refused`；`Escape` 的 `rest` 非空時回 `Draft(rest)`，否則 `Used`。
- `ask` 每 50 ms 檢查回答、`cancel` 與終端寬度。寬度改變時重新折行並更新 `lines`。折行留在這裡，`Request` 才不必複製（`FileChange` 沒有 `Clone`）。
- 內容有省略時改用 `Offers::default()`（FR-316-11），與 `terminal_prompt::ask` 相同。
- `main_turn` 把 `Main` 排到隊尾，每 20 ms 檢查一次。`showing` 為空，而且它在最前面，**或** `can_show` 為假時，把 `showing` 設為自己並返回。`MainAsk` 的 `Drop` 移除該項；先建立 guard 再等待，等待中被丟棄時才不會留下。
- `position`：`m = answered + entries.len()`，`n = answered + 1`；`m` 為 1 時回 `None`。回答後 `answered += 1`；因代理停止或回合中斷而消失的不計入。
- **不會互相卡住：** 主對話只等「正在顯示或能夠顯示」的背景詢問，那時一定有讀鍵者。縮放途中 `can_show` 會短暫為假，主對話可能插到還沒顯示的背景詢問之前；結果仍正確，只是順序改變。

### 4.4 `cli/src/bottom_bar/pane.rs`（新檔，commit ②）

```rust
pub(super) struct View { pub lines: Vec<String>, pub menu: menu::View, pub agent: String }
/// 更新或移除；回傳畫面上是否完整顯示著它（做法同 `question::set_question`）。
pub(crate) fn set_pane(view: Option<View>) -> bool;
/// 最多 `max` 列；第二個值表示可以回答，第三個值是沒有顯示的列數。
pub(super) fn rows(view: &View, width: usize, max: usize, depth: ColorDepth) -> (Vec<String>, bool, usize);
```

- `layout.rs`：`Content` 加 `pane: Option<pane::View>`；`compose` 在 `menu` 為 `None` 時把它放在選單的位置，沿用同一套空間計算。`Layout` 加 `pane: Option<PaneShown>`（可否回答、隱藏列數）。`menu` 或 `pane` 存在時都不顯示 `question`。
- 空間不足時先縮短內容，再縮短選單；選單由既有的 `menu::View::rows` 畫。
- `bottom_bar.rs`：只加 `mod pane` 與欄位初值；`refresh_mode` 的條件加上 `pane.is_none()`，因為此時 `Esc` 不會中斷。`Turn::drop`、`on_prompt` 不改。
- 縮放中（`hide_while_resizing`）與 `paused` 時不畫，回 `false`。
- `position()` 靠右畫在標題列；寬度不足時省略它，不縮短標題。
- 主對話的標題印在對話區，之後不能更新，因此改畫在 `menu::View` 問題的第一列右側。`bottom_bar/menu.rs` 的 `idle`（每 20 ms 呼叫一次）發現 `position()` 改變時重畫。`AskUserQuestion` 與 `ExitPlanMode` 會排隊，但它們的畫面不標示位置。

### 4.5 `cli/src/question_pane.rs`（新檔，commit ②）

兩個讀鍵者共用，避免規則寫兩份。

```rust
#[derive(Default)]
pub struct Reader { shown: Option<u64>, opening: bool, printed: Option<u64> }
impl Reader {
    /// 每週期讀鍵之前呼叫。
    pub fn show(&mut self, draft: bool);
    /// 剛畫出：這個週期只取已送達的位元組（等待 0 ms），且不當成回答。
    pub fn opening(&self) -> bool;
    /// 讀完該週期後呼叫，之後顯示游標。
    pub fn opened(&mut self);
    pub fn press(&mut self, bytes: &[u8]) -> Pressed;
    pub fn hide(&mut self);
}
impl Drop for Reader { /* hide() */ }
```

`Reader` 另有 `ctrl_c_at: Option<Instant>`；用法見 §4.9。

```rust
// 每週期 show() 之後呼叫；800 ms 內第二次時拒絕顯示中的詢問
pub fn interrupts(&mut self);
```

- `show`：`questions::front` → `set_pane`。畫不出來時呼叫 `questions::hidden()`。同一題第一次有隱藏列時，把全文印到對話區並記在 `printed`；印出在取得 `Front` 之後，不持任何鎖。
- `opening` 期間選單以 `Shown::Opening` 畫出，`press` 一律回 `Pass`。
- `printed` 只記在這個讀鍵者。換讀鍵者時可能再印一次，可以接受。

### 4.6 兩個接點（commit ②）

**`turn_interrupt/esc_watch.rs`**

- `watch_loop` 建立 `Reader`。`prompt_waiting()` 為真時先 `hide()`。只在 `bottom_bar::queues_input()` 為真時 `show(has_pending())`，位置在 `bottom_bar::tick()` 之前。hook 執行期間監看器也在跑，但沒有底部區，所以不顯示。
- `read_cycle(&mut Reader)`：`opening()` 時等待 0 ms，否則照舊；讀完呼叫 `opened()`。讀到的 `out` 先交給 `press`：`Used` → 回 `Some(false)`；`Draft(rest)`、`Pass` → 接原本的 `split_esc` 之後的流程。
- 監看器在按下 `Esc` 後就結束。詢問用掉的 `Esc` 不可走到那裡，否則之後沒有讀鍵者。

**`interactive/bar_input.rs`**

- `Waiter` 加 `pane: Reader`。迴圈中 `update_input` 之後、`self.asking.show()` 之前呼叫 `pane.show(!self.editor.is_empty())`。`Editor::is_empty`（SA-396）在貼上到一半時為 `false`，分段送達的貼上不會變成回答。
- `poll_stdin(100)` 改為 `poll_stdin(if self.pane.opening() { 0 } else { 100 })`，之後 `opened()`。
- `split_focus` 之後、`asking.press` 之前呼叫 `pane.press(&bytes)`：`Used` → `continue`；`Draft(rest)` → 以 `rest` 直接 `feed`，不經過 `d`／`w`／`r`、`Ctrl+O` 等快捷鍵。
- 沒有底部區時（`read` 的 `!active()` 分支）：有等待中的詢問就印一次 `Enlarge the terminal to answer the <代理> agent`。

### 4.7 分流（commit ③）

- `loop_/terminal_prompt.rs`：`ask` 加參數 `from: Option<&str>`。
  - `Some(agent)` → `return questions::ask(agent, …, cancel_token())`，**在 `permission::Asking::begin()` 之前**。
  - `None` → 先 `let _main = questions::main_turn().await;`，再 `Asking::begin()`。順序不可對調：等待背景詢問時中斷主回合，不是「拒絕這次操作」。
- `loop_/prompt_answer.rs` `ask_in_terminal_with`：`from` 由 `background::context::in_background()` 與 `self.agent_type` 決定，沒有類型時用 `DEFAULT_SUBAGENT_TYPE`。背景時不呼叫 `user_echo`，否則會像是對主對話說的話；改印一行 `Told the <代理> agent: <文字>`。`pending_amend` 屬於子代理自己的迴圈，不變。
- `background/context.rs`（PR 2 建立）：`Captured::scope` 內設定 task-local，並提供 `pub(crate) fn in_background() -> bool`。背景子代理底下的前景子代理也在範圍內，顯示自己的類型。**SA-328 若以 `spawn` 並行執行工具，必須把它一併帶入。**
- `tool/ask_user_question.rs`、`tool/exit_plan_mode.rs` 的 `invoke`：`spawn_blocking` 之前加 `let _main = questions::main_turn().await;`。
- 不改：`PermissionRequest` hook 的競賽（`permission_request.rs` `race`）。hook 先決定時 `CancelToken` 會讓 `questions::ask` 結束並收起畫面。
- 不改：選項的套用（`offers.rs` `apply_answer`）。`SessionRules` 與權限模式（`parent_mode.rs`）本來就與主會話共用，「本會話允許」與「切換 auto」因此套用到整個會話（FR-407-08、16）。切換後頁尾要立即更新：`questions::press` 回 `Used` 後由讀鍵者呼叫 `refresh_mode`。已在排隊的詢問不撤回，仍需回答。
- `Menu` 加 `amend_on_back_tab: bool`，只有背景詢問設為 `true`：沒有 `back_tab` 時，`Shift+Tab` 把游標移到第 1 項並開始輸入。主對話維持 FR-316-10 的「沒有作用」。

### 4.8 互動模式改為背景（commit ④，必須最後）

- 互動模式啟動時，`bottom_bar` 支援固定底部區才把 `AgentTool` 設為背景。`TERM` 為 `dumb` 或輸出不是終端時維持前景，因為無法顯示背景詢問，改成背景會讓原本能核准的呼叫永遠等待。
- 啟動後才縮小的終端仍為背景，照 §3 等待。
- 刪除 PR 4 的 `interactive_stays_in_the_foreground`，改為 AC-407-02。使用說明與 changelog 同一個 commit。

### 4.9 攔截 `Ctrl+C`（commit ②）

`Ctrl+C` 以 SIGINT 送達，回合中與閒置各有一個處理函式。兩者都要在**處理函式內**判斷：閒置時第二次 `Ctrl+C` 會直接關閉 stdin，等讀鍵者處理就來不及。

新檔 `ui/src/stdin_gate/question_sigint.rs`，只用原子變數，可在訊號處理函式中呼叫：

```rust
/// 背景詢問是否完整顯示。每次改變都清除計數。
pub fn capture(on: bool);
/// 詢問顯示中時計一次並回 `true`，呼叫端不得再處理。
pub fn on_sigint() -> bool;
pub fn take_presses() -> u32;
```

| 位置 | 改動 |
|---|---|
| `cli/src/turn_interrupt/signals.rs` `on_signal` | `sig == SIGINT && on_sigint()` 時直接返回，不設 `HITS`。SIGTERM、SIGHUP 不變 |
| `cli/src/prompt_sigint.rs` `on_sigint` | 既有的「有內容就清空」判斷之後、`PRESSES` 加一之前呼叫；為真時返回 |
| `question_pane.rs` `Reader` | 可以回答時 `capture(true)`；`hide`、畫不出來、題目改變時 `capture(false)`。`interrupts` 取出次數：一次取到兩次，或與前一次相隔 800 ms 內 → `Refused` |

- 詢問還沒顯示時按的 `Ctrl+C` 照原本處理，仍會中斷主回合。
- 子代理被停止後，最多 100 ms 內的一次 `Ctrl+C` 可能沒有作用。
- 主對話自己的詢問不攔截，`Ctrl+C` 照舊中斷回合。

## 5. PR、先後與共用檔案

| PR | commit | 內容 | 前置 |
|---|---|---|---|
| 5a | ① | `Keys` 抽出、`Dialog` 可取得內容；行為不變 | SA-396 |
| 5a | ② | `questions.rs`、`pane.rs`、`question_pane.rs`、兩個接點、`Ctrl+C` 攔截；還沒有人提出詢問 | PR 2（`background/` 模組） |
| 5b | ③ | 分流與 `main_turn` | PR 4 |
| 5b | ④ | 互動模式改為背景、端到端測試、文件 | ③ |

② 之後、③ 之前 `questions::ask` 沒有呼叫端，以 `#[cfg_attr(not(test), allow(dead_code))]` 標記並在 ③ 移除。

| 進行中的工作 | 共用檔案 | 先後 |
|---|---|---|
| **SA-396**（`f3687421f`） | `ui/src/stdin_gate/menu.rs`、`menu/field.rs`、`bottom_bar.rs`、`bottom_bar/{layout,menu}.rs`、`bar_input.rs` | **必須先合入。** 本文以它的 `Shown::Cursor { editing: Option<usize> }`、`Editor` 為準。它與目前 main 有兩個衝突：`docs/usage.md`、`interactive/queued.rs` |
| **SA-357**（沒有分支） | `menu.rs` 的 `classify`、`bar_input.rs`、`esc_watch.rs` | 建議 SA-396 → SA-357 → 5a。不要同時進行；若 5a 先合入，SA-357 改 `keys.rs` |
| **SA-414**（沒有分支） | `interactive.rs`、`loop_/tool_call.rs`、`session_rules.rs`、`tool/agent.rs` | 5a 沒有共用檔案，可並行。5b 只在 ④ 可能同時改 `interactive.rs`、`tool/agent.rs`，後合者重新基底。它的提示走 `terminal_output::print`，詢問顯示中照常印在對話區 |
| SA-326、SA-327 | 無 | 不需要為本項調整；`design.md` 對 `tool_batch/display.rs` 的要求取消 |
| SA-328 | `context.rs` | 見 §4.7 |

行數（SA-396 分支）：`bottom_bar.rs` 636、`bar_input.rs` 322、`menu.rs` 321（搬出後變小），都在 800 以下。`interactive_loop` 已在基準上限（197 行），④ 不可在其中加行，設定放在建立工具的函式。

## 6. 測試

端到端放 `cli/tests/it/sa428_questions.rs`，使用 `d214_support::Term`。主對話與子代理的請求同時到達，現有 `Stub` 只能依順序回覆，**要能依請求內容分流**：PR 4 若已加入就沿用，否則在 `sa428_support.rs` 新增 `Stub::routed(fn(&Value) -> Reply)`。判斷以標記檔與 stub 收到的請求為準，畫面只用來確認詢問何時出現。

| 測試 | 斷言 | 對照（只差一個條件） |
|---|---|---|
| `questions_do_not_wait_for_the_main_tool`（AC-407-11） | 主工具 `sleep 25` 執行中出現詢問；同意後，子代理的下一個請求早於主工具的 `tool_result` | allow 規則涵蓋該命令 → 沒有詢問，檔案建立 |
| `output_continues_under_a_question`（AC-407-11） | 詢問顯示期間，主回合串流的下一段文字出現在對話區，詢問仍完整 | 沒有詢問時同樣的文字也出現 |
| `the_agent_is_named`（AC-407-07） | 標題為 `Bash command · from the general-purpose agent` | 主對話的同一命令 → 標題沒有 `from the` |
| `escape_refuses_only_the_background_call`（AC-407-07） | 主工具執行中按 `Esc`：檔案未建立、子代理有下一個請求、主工具結果送出、`Interrupt` hook 沒有執行 | 沒有詢問時按 `Esc` → 主回合中斷，hook 執行一次 |
| `no_refuses_only_the_background_call` | 選 `No`：同上 | 主對話的詢問選 `No` → 主回合中斷 |
| `escape_leaves_background_agents_running`（AC-407-06） | 主回合執行 `sleep`、沒有詢問時按 `Esc` → 主回合中斷，子代理仍完成並通知 | 改以 `/tasks` 停止子代理 → 沒有後續請求，通知為 `killed` |
| `one_ctrl_c_does_nothing`（AC-407-12） | 主工具執行中與閒置各一次：按一次 `Ctrl+C`，等 2 秒 → 詢問仍在、子代理沒有下一個請求、主工具完成、程式未結束；再按 `1` 可以執行 | 改按 `Esc` → 該呼叫被拒，子代理有下一個請求 |
| `two_ctrl_c_refuse_the_call`（AC-407-12） | 相隔 0.3 秒按兩次：檔案未建立、子代理有下一個請求、程式未結束 | 相隔 1.5 秒 → 詢問仍在 |
| `ctrl_c_still_interrupts_without_a_question` | 詢問回答後按 `Ctrl+C` → 主回合中斷；閒置時按兩次 → 程式結束 | 詢問顯示中 → 兩者都不發生 |
| `an_idle_prompt_shows_the_question`（AC-407-02） | 子代理執行中提示列可輸入；詢問出現時草稿 `abc` 保留；清空並等 1 秒後按 `1` 執行 | 草稿未清空時按 `1` → 進草稿，未執行 |
| `typed_ahead_keys_do_not_answer` | 詢問畫出之前送達的 `1` 進草稿，檔案未建立 | 畫出後才送 `1` → 執行 |
| `pasted_text_does_not_answer` | `ESC[200~` 與 `1` 分兩次送達 → 未執行 | 單獨送 `1` → 執行 |
| `questions_keep_their_order`（AC-407-13） | 子代理先問、主對話後問 → 子代理的標 `1 of 2`；回答後主對話的標 `2 of 2` | 主對話先問 → 順序相反，主對話的標 `1 of 2` |
| `a_small_terminal_does_not_block_the_main_question` | 100x11 時子代理先問、主對話後問 → 主對話的詢問出現並可回答 | 100x24 → 子代理的先出現 |
| `auto_mode_applies_to_the_session`（AC-407-14） | 背景詢問選「切換 auto」→ 頁尾顯示 auto，主對話下一個命令不詢問 | 選 `Yes` → 主對話照常詢問 |
| `shift_tab_starts_an_amendment`（FR-407-16） | Bash 的背景詢問按 `Shift+Tab` → 頁尾模式不變，輸入的文字附在第 1 項並送達子代理 | 寫檔的背景詢問 → 選定「切換 accept edits」 |
| `the_question_survives_the_end_of_a_turn` | 移到第 2 項後主回合結束 → 閒置時詢問仍在、游標仍在第 2 項 | — |
| `stopping_the_agent_closes_the_question` | `/tasks` 停止子代理 → 詢問消失，檔案未建立 | 不停止 → 詢問仍在 |
| `session_rules_apply_everywhere`（FR-407-08） | 背景詢問選「不再詢問」後，主對話執行同一命令沒有詢問 | 改選 `Yes` → 主對話仍詢問 |
| `long_content_can_be_reviewed` | 60 行的命令：底部區有 `more lines`，對話區有最後一行 | 3 行的命令 → 沒有 `more lines`，對話區沒有內容 |
| `small_terminals_do_not_answer` | 100x11：只有放大提示，按 `1` 未執行；放大後可以回答 | 100x12 → 直接可以回答 |
| `without_a_bar_agents_stay_in_the_foreground` | `TERM=dumb` → 主對話等待子代理，詢問為 `[y/n]` | `TERM=xterm-256color` → 背景 |

單元測試：

- `keys/tests.rs`：搬移既有的 `menu/tests.rs` 案例，另測 `Escape` 帶 `rest`、`COOLDOWN` 期間為 `Draft`。
- `questions/tests.rs`：不換題；先後順序；`main_turn` 等待中被丟棄時移除該項；`can_show` 為假時主對話不等待；`position` 的計數與歸零；丟棄 `ask` 後 `front` 為 `None`；`id` 不符時為 `Pass`。靜態狀態共用，測試第一行寫 `isolated!();` 或以鎖序列化。
- `question_sigint/tests.rs`：沒有顯示時回 `false`；`capture` 改變時計數歸零。`Reader::interrupts`：799 ms 與 801 ms。
- `pane/tests.rs`：12、13、24、40 列各一次；代理名稱含換行、控制字元與 200 個字。

建議另跑（`cargo test -p oh-my-moda-cli --test it <過濾字串>`）：`sa355_`、`sa396_`、`sa336_`、`d149_`、`d163_`、`d188_`、`d218_`、`d214_`、`d217_`、`d198_`；另跑 `-p oh-my-moda-ui` 與 `-p oh-my-moda-agent`。

## 7. 會改變的既有行為（寫入 changelog，commit ④）

- 互動模式的子代理改在背景執行，主對話可以繼續。
- 子代理需要核准時，詢問標明代理類型；`Esc` 與 `No` 只拒絕這一次，不再中斷回合。這種詢問顯示時，`Ctrl+C` 按一次沒有作用，連按兩次為拒絕。
- `TERM=dumb` 等沒有固定底部區的情況維持前景。

## 8. 風險

- **詢問顯示時不能用 `Ctrl+C` 中斷主回合**，要先回答或按 `Esc`。這與 CC 相同（FR-407-14）；按鍵提示的 `esc to cancel` 是唯一的說明。
- **誤答：** 使用者要按 `Esc` 中斷主回合時，詢問剛好出現。畫出前送達的 `Esc` 仍會中斷；畫出後才按的會變成拒絕詢問，需再按一次。結果偏向拒絕，不會誤核准。
- **詢問開啟期間檔案被主對話改掉：** 畫面上的差異可能過期。主對話的詢問也有同樣情形，但背景詢問可能停留更久。本項不處理，見待決第 4 項。
- **漏接 `main_turn`：** 日後新增的主對話詢問若沒有呼叫它，監看器會收起背景詢問，由主對話的取代；不會讀錯按鍵，但畫面會在使用者按鍵前突然換題，順序與 `1 of 2` 也不正確。

## 9. 待決事項

| # | 問題 | 結果 |
|---|---|---|
| 1 | 拆成 5a、5b | 採用（lead，2027-01-01） |
| 2 | 沒有固定底部區時維持前景 | 採用，已寫入 FR-407-01（pm） |
| 3 | `ctrl+x ctrl+k` 停止背景子代理 | 本項不做；仍待 pm 決定是否另立任務 |
| 4 | 核准前重新檢查檔案是否改變 | 本項不做；屬 SA-440 |
| 5 | 詢問中的 `Ctrl+C`、多個詢問的先後 | 已實測，FR-407-14、15 |
| 6 | 切換 auto 是否影響主會話 | 已實測，FR-407-16 |
| 7 | 主對話的 Bash 詢問按 `Shift+Tab` 是否也改為附加說明（現為沒有作用，FR-316-10） | **待 pm**。預設不改；CC 只測了背景詢問 |

## 10. 排除的方案

- **`ScreenLease`，詢問期間暫停主工具輸出：** 要找出所有直接印到終端的地方，漏一處就會破壞畫面；CC 也沒有暫停。
- **以現有的 `ask_menu` 在背景工作中詢問：** 會與讀鍵者爭 stdin，並經過 `report_esc` 與 `cancel_prompts`，兩者都以「只有主回合會詢問」為前提。
- **內容印在對話區、只把選單放在底部區：** 內容會被後續輸出捲走。
- **主對話的詢問插到背景詢問之前：** 使用者正要按 `Enter` 時換題，會核准另一個呼叫；CC 也是依提出先後。
- **由讀鍵者事後判斷 `Ctrl+C`：** 訊號處理函式已經記為中斷回合或結束程式，來不及收回。
- **常駐的顯示工作：** 沒有讀鍵者時顯示也無法回答；由讀鍵者取出即可，少一個執行緒與一組同步。
