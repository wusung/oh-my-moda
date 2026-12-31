# SA-414：檔案監看、會話中重新載入設定、`ConfigChange` 與 `FileChanged`

- 日期：2026-12-31　作者：architect　依據：REQ-309 FR-309-27～33、AC-309-25～31
- 狀態：設計。**沒有編譯，也沒有執行 `cargo test`**；ommd 的描述來自讀 main（19824c15b）的程式碼。
- CC 的描述來自官方文件（https://code.claude.com/docs/en/hooks 、…/settings ，2026-12-31 讀取）與 CC 2.1.358 實測。實測在斷網的 bwrap 內，使用隔離 HOME、假金鑰與本機 stub，共 14 種情境。

## 1. 結論

1. **用輪詢，不用 `notify`。** 一條執行緒每 250 毫秒比對檔案的（inode、大小、修改時間）。
2. **真正的工作量在「會話中重新載入設定」，不在監看。** ommd 只在啟動時載入設定，之後各處各自持有 `Arc<Settings>`。`ConfigChange` 要能擋下重新載入，必須先有重新載入。
3. **只更新列出的欄位（§5.2），不替換整份 `Settings`。** 模型、權限模式、端點、金鑰與沙箱維持啟動時的值。
4. **保留每個檔最後一次採用的內容。** 重新載入從這份內容計算，不直接讀磁碟。壞掉的 JSON 或被擋下的改動因此不會影響其他檔。
5. **`CwdChanged` 現在做不了。** 條文寫「前置：無」，但 ommd 的 `Bash` 不保留 `cd`：`exec_cwd::set` 只有 `enter_worktree_tool.rs:76` 與 `exit_worktree_tool.rs:162、166` 呼叫。AC-309-28 需先有「`Bash` 保留工作目錄」。**請轉 pm。**

分批：PR A（重新載入）→ PR B（`ConfigChange`）→ PR C（`FileChanged`）→ PR D（`CLAUDE_ENV_FILE`）。其他事件見 §8。

## 2. ommd 現況

| 項目 | 位置 |
|---|---|
| 載入入口 | `config/src/settings.rs:264` `load_with_report_bare` → `:270` `load_layers` |
| 各層讀檔 | `config/src/settings/layer_merge.rs:286` `read_obj`；`settings/broken_files.rs:21` `read_layer_file` |
| 候選路徑 | `settings/inspect.rs:28` `candidate_settings_paths`、`settings/local_main.rs` `with_main_local`、`managed_path.rs:22` `managed_settings_path` |
| 命令列規則 | `config/src/tool_rules.rs:92` `apply_tool_rules` |
| 信任 | `config/src/trust/session.rs`：每次執行只判定一次；`layer_merge.rs:360` 用它決定專案層 `allow` 是否採用 |
| 迴圈的設定 | `agent/src/loop_.rs:93` `settings`、`hooks`（`:180` 由設定複製而來） |
| 跨迴圈共用的狀態 | `agent/src/session_rules.rs` `SessionRules`：主會話、每回合的迴圈與子代理共用同一份（`agent/loop_setup.rs:32`、`agent.rs` `build_exec_agent`、`tool/agent.rs:113`） |
| 技能目錄 | `agent/src/tool/skill/binding.rs:15` `load_skill_catalog`：每回合開始時讀磁碟；同一回合內不更新 |
| 狀態列 | `cli/src/statusline.rs:125`：每次提示前自行 `Settings::load()` |
| `notify` | `cli/Cargo.toml:30` 有相依，程式碼沒有任何使用處 |
| 既有輪詢 | `config/src/settings/keybindings/reload.rs`：已選擇輪詢，理由是避免平台相依 |
| 事件清單 | `config/src/settings/hook_events.rs:27` `UNSUPPORTED`；測試 `cli/tests/it/d201_hook_events.rs` |
| `watchPaths` | `hooks/src/hook/session_start.rs:13`：回傳時警告並忽略 |
| `CLAUDE_ENV_FILE` | 沒有實作（FR-309-17 也要求它） |
| 檔案大小 | `agent/src/agent.rs` 剛好 800 行，**不可增加**；`interactive_loop` 197 行、`default.rs::run` 215 行，也不可增加 |

簡寫：`config/`＝`crates/oh-my-moda-config/`，`agent/`、`cli/`、`hooks/` 相同。

## 3. Claude Code 的行為

### 3.1 設定（`-p` 與互動相同，都會監看）

| 情境 | 結果 |
|---|---|
| 新增 `deny`，等 3 秒後 `Read` | 拒絕。沒有設定 `ConfigChange` hook 也一樣 |
| 寫入後立刻 `Read` | 仍可讀；約 1 秒後才生效 |
| 每 0.1 秒寫一次，共 20 次 | 觸發 1 次 |
| 每 0.8 秒寫一次，共 5 次 | 觸發 1 次，在最後一次寫入之後 |
| 每 1.5 秒寫一次，共 4 次 | 觸發 4 次。合併方式是「停止變動約 1 秒」 |
| 只 `touch`、寫入相同內容、改名取代 | 各觸發 1 次 |
| 刪除 0.3 秒後重建 | 只觸發 1 次（取消待處理的刪除） |
| 刪除設定檔 | 觸發 1 次，該檔的 `deny` 失效 |
| `decision: "block"`、結束碼 2 | 新規則不生效；只寫 debug log |
| 結束碼 1 | 照常重新載入 |
| hook 執行 3 秒 | 期間工具照常執行，使用舊設定 |
| **擋下 A 檔後，B 檔改變且沒有擋下** | **A 檔被擋下的內容也一起生效** |
| `policy_settings` 回 `block` | 忽略，照樣生效 |
| **專案設定改成壞 JSON** | **該檔原本的 `deny` 立刻失效**；互動畫面提示檔案沒有載入 |
| managed 改成壞 JSON | 下一個請求失敗，`-p` 結束碼 1 |
| managed 刪除 | 觸發 1 次，`deny` 失效 |
| 會話中加入 `PreToolUse` hook、`ask` 規則、`env` | 生效 |
| 會話中改 `model`、`defaultMode` | 不生效 |
| 會話中設 `disableAllHooks: true` | 之後所有 hook 停止 |
| 資料夾未受信任（`-p`） | `allow` 不採用；`deny` 與 hook 生效 |
| 啟動時沒有 `.claude/`，會話中建立 | 會載入 |
| `settings.json` 是符號連結，改目標檔 | 會觸發，`file_path` 是連結的路徑 |

### 3.2 技能、命令、代理（`source: skills`）

- 三個檔同時新增只觸發 1 次。`block` 之後新技能不可用（`Unknown skill`）。
- 沒有擋下時，新技能與新命令出現在**同一回合**的下一個請求；新代理沒有出現。
- 只看 `.md`：改 `ref.txt` 不觸發，改同目錄的 `ref.md` 會。

### 3.3 `FileChanged`

| 情境 | 結果 |
|---|---|
| 寫一次 | `change`，約 0.5～0.7 秒後 |
| 0.1 秒間隔 10 次 | 1 次，在最後一次寫入之後 |
| 1 秒間隔 4 次 | 4 次 |
| 改名取代、`touch`、`chmod` | 各 1 次 `change` |
| **刪除後立刻重建，或 0.3 秒後重建** | **只有 `unlink`，沒有後續事件** |
| 建立後立刻刪除 | 沒有事件 |
| `cd sub` 後改兩個目錄的同名檔 | 只有 `sub/` 的觸發：matcher 的檔名跟著目前目錄 |
| matcher 為 `sub/x.txt` | 會監看，但篩選時只比對 `x.txt`，該組不執行；沒有 matcher 與 `*` 的組會執行 |
| 只有沒有 matcher 的組 | 不監看 |
| `watchPaths` 給目錄 | 遞迴監看，新檔為 `add` |
| `watchPaths` 給不存在的檔 | 建立時為 `add` |
| `FileChanged` 回 `watchPaths` | 取代動態清單；matcher 的檔不受影響 |
| 會話中才加入 `FileChanged` 組 | 新檔名不會被監看 |
| hook 執行 3 秒 | 不延遲工具與請求 |
| `systemMessage` | 互動畫面短暫顯示 |

**沒有實測：** 沙箱設定的會話中更新、多個 `FileChanged` hook 各自回 `watchPaths` 時的合併方式、WSL 與網路磁碟。

## 4. 與 Claude Code 不同之處（請轉 pm）

| # | CC | 本設計 | 理由 |
|---|---|---|---|
| D1 | 壞 JSON 使該檔的 `deny` 失效 | 該檔沿用最後一次採用的內容，並提示一次 | 編輯器存檔中途或打錯一個逗號，就會解除安全限制 |
| D2 | 被擋下的內容隨下一次重新載入生效 | 持續擋下，直到該檔再次改變且沒有被擋 | FR-309-29 寫「這次不重新載入」；改另一個檔就生效等於沒有擋 |
| D3 | 刪除後立刻重建只有 `unlink` | 回報一次 `change` | CC 的結果與磁碟狀態不符，hook 會以為檔案不在 |
| D4 | `env` 在會話中更新 | 啟動時的值不變 | `config/src/settings_env.rs:40` 以 `set_var` 寫入行程環境，只能在單一執行緒時呼叫；要改成只影響子程序，另立一項 |
| D5 | `chmod` 觸發 `change` | 不觸發 | 內容沒有變；避免 hook 自己改權限時重複觸發 |

D1、D2 只比 CC 嚴格。managed 檔不適用 D1：壞掉時照啟動時的規則進入 fail-closed，權限呼叫一律拒絕。

## 5. 設計

### 5.1 監看：輪詢

| | 輪詢 | `notify`（inotify） |
|---|---|---|
| 改名取代、檔案尚不存在、目錄後來才建立 | 同一種比對即可 | 要監看上層目錄，再處理重新掛載 |
| 網路磁碟、WSL 的 Windows 磁碟、容器掛載 | 可用 | 其他主機的改動不會通知 |
| 系統上限 | 無 | `max_user_watches`；用完時失敗 |
| 成本 | 約 20 個設定檔，每秒約 80 次 `stat` | 接近 0 |
| 漏掉的情況 | 250 毫秒內建立又刪除（CC 也沒有事件） | 佇列溢位 |

採輪詢，並在 PR A 移除沒有使用的 `notify` 相依。

**新檔 `config/src/file_watch.rs`**（純邏輯，不含執行緒，時間由參數傳入以便測試）：

```rust
/// 檔案狀態；`None` 為不存在。跟隨符號連結，先經 `link_registry::locate`。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stamp { inode: u64, len: u64, modified: Option<SystemTime> }
pub fn stamp(path: &Path) -> Option<Stamp>;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event { Add, Change, Unlink }

pub struct Watcher { /* path → { settled, seen, since } */ }
impl Watcher {
    /// `settle`：狀態停止變動多久才回報；`gone`：消失多久才算刪除（≥ settle）。
    pub fn new(settle: Duration, gone: Duration) -> Self;
    /// 取代清單。原本就在清單中的檔保留狀態；新加入的以目前狀態為基準，不回報。
    pub fn set_paths(&mut self, paths: impl IntoIterator<Item = PathBuf>);
    /// 加入路徑，基準為「不存在」：目前已存在的檔下次回報 `Add`。用於目錄中後來出現的檔。
    pub fn watch_new(&mut self, paths: impl IntoIterator<Item = PathBuf>);
    /// 比對一次。回報 `settled` 與目前狀態的差異：無→有 Add、有→無 Unlink、有→有且不同 Change。
    pub fn tick(&mut self, now: Instant) -> Vec<(PathBuf, Event)>;
}
/// 展開目錄（遞迴、不進入目錄的符號連結），最多 `limit` 個檔；超過時回 `Err`。
pub fn expand(root: &Path, keep: fn(&Path) -> bool, limit: usize) -> Result<Vec<PathBuf>, usize>;
```

| 對象 | `settle` | `gone` | 上限 |
|---|---|---|---|
| 設定檔 | 1 秒 | 2 秒 | 固定清單，約 20 個 |
| 技能、命令、代理的 `.md` | 1 秒 | 2 秒 | 每個根目錄 5,000 個檔，每秒重新列舉一次 |
| `FileChanged` | 0.5 秒 | 0.5 秒 | 清單 1,000 項；目錄展開後共 5,000 個檔，每秒重新列舉一次 |

- 目錄的新檔靠重新列舉發現：第一次列舉的檔是基準；之後才出現的檔要回報 `Add`，所以用 `watch_new`。
- 超過上限：該根目錄或該項不監看，寫一行 debug log；互動模式另提示一次。不可只監看前 5,000 個，那會讓使用者誤以為都有效。
- `stat` 可能卡在失聯的網路磁碟，所以在獨立的 `std::thread` 執行，不占用 tokio 執行緒。

### 5.2 重新載入：只更新列出的欄位

**新檔 `config/src/settings/live.rs`：**

```rust
/// 會話中會更新的欄位。不在這裡的一律維持啟動時的值。
#[derive(Clone, PartialEq)]
pub struct LiveFields { /* 下表 */ }
impl LiveFields {
    pub fn of(settings: &Settings) -> Self;
    pub fn apply(&self, settings: &mut Settings);
}
```

| 更新 | 規則 |
|---|---|
| `permissions.allow`、`deny`、`ask`、`sources`、`unclear_read_rule`、`allowed_tools`、`disallowed_tools` | 取代 |
| `hooks`、`hook_policy`、`http_hooks` | 取代。新的 `hook_policy.startup_error()` 有值時保留舊的 hook 三欄，並設 fail-closed |
| `permissions_fail_closed`、`fail_closed_source` | 取代。會話中只有 managed 損毀會由 false 變 true（見 5.3）；啟動時就損毀的檔維持 fail-closed，修好後解除 |
| `skills`、`skill_overrides`、`skill_listing`、`skill_shell_disabled`、`bash_output_max_chars` | 取代 |
| `disable_bypass_gate`、`disable_auto_gate`、`permissions.deny_instead_of_prompting` | **只能變嚴**：新值啟用才套用，會話中不解除 |

| 不更新 | 理由 |
|---|---|
| `model`、`fallback_model`、`providers`、`model_policy`、端點與金鑰 | 同 CC；端點的來源檢查（D-113、D-242）只在啟動時執行，會話中更新會繞過 |
| `permissions.mode`、`prompts`、`headless`、`prompt_tool` | CC 實測不更新；也由命令列決定 |
| `sandbox`、附加目錄 | 路徑在啟動時固定，防止命令替換符號連結（`agent/src/tool/sandbox/session.rs`）。CC 未實測，見 §9 第 4 點 |
| `env` | D4 |
| `tools`、`tool_removals`、`output_style`、`agent` | 啟動時已登記 |

`LiveFields::of` 必須解構整個 `PermissionsSettings`（不寫 `..`），以後加欄位時編譯會失敗，逼人決定是否更新。

### 5.3 最後一次採用的內容

**新檔 `config/src/settings/accepted.rs`：**

```rust
/// 各設定檔最後一次採用的內容；鍵為絕對路徑，`None` 為不存在。
#[derive(Clone, Default)]
pub struct Accepted(BTreeMap<PathBuf, Option<String>>);
impl Accepted {
    /// 讀取全部候選檔（managed、custom、local、project、user）。
    pub fn read(paths: &[(String, PathBuf)]) -> Self;
    /// 採用 `path` 目前的內容。非 managed 檔損毀時不改，回 `Err(原因)`；managed 一律採用。
    pub fn update(&mut self, layer: &str, path: &Path) -> Result<(), String>;
}
/// 在 `run` 執行期間，本執行緒的設定讀取改用 `files`；清單外的路徑照常讀磁碟。
pub fn with<R>(files: &Accepted, run: impl FnOnce() -> R) -> R;
pub(super) fn content(path: &Path) -> Option<Option<String>>; // 外層 None＝沒有覆寫
```

- 以 `thread_local!` 保存，`with` 用 guard 還原（panic 時也還原）。載入是同步函式，不跨執行緒。
- 只有兩個讀取點要改：`layer_merge.rs:286` `read_obj`（存在檢查與讀取）、`broken_files.rs:21` `read_layer_file`（存在檢查）。沙箱鎖定、`project_allow`、`trusted_rules` 都經過這兩處，因此結果一致。
- 排除「多傳一個參數」：`read_obj`、`read_layer_file` 分散在 config crate 約 10 個檔被呼叫，漏一處就會有一部分設定直接讀磁碟。
- **判斷損毀要用原本的解析**（把 `read_obj` 中解析字串的部分拆成 `parse_obj(path, &str)`），不可另寫一份。

### 5.4 把新設定送到各處

**新檔 `agent/src/live_settings.rs`：**

```rust
#[derive(Clone, Default)]
pub struct LiveSettings(Arc<Mutex<State>>); // State { version: u64, fields: Option<Arc<LiveFields>>, frozen_skills: Option<Arc<SkillCatalog>> }
impl LiveSettings {
    pub fn install(&self, fields: LiveFields);            // 與目前相同時不加版本
    pub fn current(&self) -> Option<Arc<LiveFields>>;
    pub(crate) fn newer(&self, seen: &mut u64) -> Option<Arc<LiveFields>>;
}
```

- 放在 `SessionRules` 的新欄位 `pub live: LiveSettings`。`SessionRules` 已由主會話、每回合的迴圈與子代理共用，所以 `agent.rs` 不必加任何一行，執行中的子代理也會收到。`remote_control` 使用自己的 `SessionRules`，不受影響。
- **`agent/src/loop_/live_sync.rs`（新檔）** `impl AgenticLoop { pub(super) fn sync_live(&mut self) }`：有新版本時 `Arc::make_mut(&mut self.settings)` 套用，再呼叫 `self.hooks.set_settings(self.settings.as_ref().clone())`。`AgenticLoop` 加欄位 `live_seen: u64`。
  - 呼叫處一：`loop_/tool_call.rs:26` `process_tool_call` 的第一行。同一批的第二個工具就會用新規則。
  - 呼叫處二：`loop_/overflow_retry.rs:21` `request_generation` 的第一行。
- **`hooks/src/hook.rs`** 加 `pub fn set_settings(&mut self, settings: Settings)`，保留外掛與代理的 hook。
- **`agent/src/agent/live.rs`（新檔）** `impl Agent { pub fn adopt_live(&mut self) }`：更新 `self.settings`。呼叫處：互動模式在 `cli/src/interactive.rs:353` `handle_input_line` 第一行；`-p` 在 `structured_output.rs` `run_turns` 第一行（stream-json 多輪）。
- **`agent/src/tool/agent.rs:204`** `deny_rules`：有 `session_rules.live.current()` 時用它的 `deny`。
- `McpSession`、`EnterWorktree`、`ExitPlanMode` 的副本不更新：前者只影響工具是否列出，執行時仍由迴圈的規則拒絕；後兩者只用到不更新的欄位。
- 會話中新增裸名 `deny`（例：`Bash`）：工具仍列在清單中，呼叫時拒絕；下次啟動才從清單移除。

### 5.5 監看工作：`cli/src/config_watch.rs`（新檔）

```rust
pub(crate) struct Recipe { safe_mode: bool, bare: bool, allowed: Vec<String>, disallowed: Vec<String> }
impl Recipe {
    pub(crate) fn from_args(args: &Args) -> Self;
    /// `accepted::with(files, …)`：`load_with_report_bare` → `apply_tool_rules` → `LiveFields::of`。
    fn build(&self, files: &Accepted) -> LiveFields;
}
/// 啟動監看。每個行程一次；`agent` 須已完成工具與外掛登記。
pub(crate) fn start(agent: &Agent, args: &Args);
```

`bare` 的判斷與 `setup.rs:233` 相同，抽成共用函式 `effective_bare(args.bare)`，不可複製。

1. `start` 取得候選路徑並轉為絕對路徑，讀取 `Accepted`，然後 `build` 一次並 `install`。這一步補上「啟動載入設定」到「開始監看」之間的改動。
2. `std::thread`（名稱 `file-watch`）每 250 毫秒 `tick`，把事件送進 `tokio::sync::mpsc::unbounded_channel`。設定與 `FileChanged` 用不同通道，慢的 hook 不會互相延遲。
3. `tokio::spawn` 的工作依序處理設定事件：
   ```
   執行 ConfigChange hook（PR B 加入）
   若不是 managed 且被擋下 → 寫 debug log，結束
   accepted.update(layer, path)；Err → 提示一次，結束
   live.install(recipe.build(&accepted))
   ```
   hook 執行期間同一個檔再次改變時，會排成下一個事件，之後再執行一次。
4. managed 路徑每次重新呼叫 `managed_settings_path()`：系統檔與環境變數指定的檔都監看。
5. 提示一律用 `terminal_output::print`（不破壞底部輸入區）；`-p` 只寫 debug log，stdout、stderr 不變。

呼叫處：`interactive.rs:142` 與 `default.rs:238` 的 `apply_skill_flags(...)` 同一行之後。兩個函式都在行數上限，不可多一行；做法是把兩個呼叫收進 `tools::finish_agent(&mut agent, &args)`，取代原本那一行。

`setup`、`subagent`、`remote_control`、`-p` 的本機指令（`print_local`）不啟動監看。

### 5.6 信任與政策檢查

| 要求 | 由誰保證 |
|---|---|
| 未受信任的專案 `allow` 不採用 | `trust::project_allow_applies()` 讀啟動時的判定；重新載入走同一個 `load_layers` |
| 互動模式不會執行未受信任資料夾的 hook | `cli/src/workspace_trust.rs:87` `needs_trust`：互動模式沒有取得信任就不會啟動 |
| `allowManagedHooksOnly`、`disableAllHooks` | `hook_policy.rs:156` `apply`，同一個 `load_layers` |
| 閘門（禁止 bypass、auto） | `LiveFields::apply` 只能變嚴 |
| `--bare`、safe mode | `Recipe` 帶原本的旗標 |
| managed 不可阻擋 | 處理流程先看層級，才看 hook 的結果 |
| 專案不能靠壞檔拖住 managed 的更新 | 每個檔各自採用；`accepted.update` 失敗只影響該檔 |
| 專案不能換掉端點或供應商 | 不在 `LiveFields` |
| 沙箱命令換掉設定檔的符號連結 | `stamp` 與讀取都經 `link_registry`，仍指向登記的目標 |

**會改變的風險：** 模型若能寫入設定檔，新的 `allow` 會在同一會話生效，以前要等下次啟動。`Write`、`Edit` 由受保護路徑擋下；沙箱內的命令由 `agent/src/tool/sandbox/policy.rs:19` 擋下。沒有沙箱且 `Bash` 已被允許時擋不住，與 CC 相同，此時模型本來就能執行任意命令。

### 5.7 `ConfigChange`（PR B）

**新檔 `hooks/src/hook/config_change.rs`：**

```rust
pub struct ConfigChangeInput<'a> { pub session_id: &'a str, pub cwd: &'a str, pub transcript_path: Option<&'a Path>, pub scratchpad_dir: Option<&'a Path>, pub source: &'a str, pub file_path: Option<&'a Path> }
impl Hooks {
    pub fn has_config_change(&self, source: &str) -> bool;
    /// 是否擋下。任一 hook 回 `decision: "block"` 或結束碼 2 就是擋下；
    /// 失敗與逾時不擋，`onFailure: "block"` 時擋下（REQ-145）。`reason`、`systemMessage`、`continue` 不採用。
    pub async fn run_config_change(&self, input: ConfigChangeInput<'_>) -> bool;
}
```

- `matcher.rs:12` `applies` 加 `"ConfigChange"`，與 `SessionStart` 相同的比對。
- 層級對應：`user`→`user_settings`、`project`→`project_settings`、`local`→`local_settings`、`managed`→`policy_settings`、`custom`→`user_settings`（`--settings` 檔；CC 文件沒有對應值）。
- 使用**改變之前**的 hook 設定，所以刪除 hook 的那次改動仍會通知該 hook（同 CC 的 `disableAllHooks` 實測）。
- 壞 JSON 也觸發（同 CC）。

**自己寫入的改動不觸發：新檔 `config/src/settings/own_writes.rs`**

```rust
/// ommd 寫完設定檔後呼叫；記下寫入後的 `Stamp`。每個路徑保留最近 8 筆。
pub fn record(path: &Path);
/// 目前的狀態是否為 ommd 自己寫的；符合時取走。
pub fn take(path: &Path, stamp: &Stamp) -> bool;
```

- 仍會重新載入，只是不執行 hook。狀態不同（別人在之後又改過）就照常觸發。
- 呼叫處：`local_rules.rs` `write_atomic`（`persist` 之後）、`permission_rules.rs:501、535`、`autocompact_window.rs:219`、`settings/statusline.rs` 寫入設定檔的兩處。
- 另一個 ommd 會話會觸發（同 CC）。
- `/permissions add` 的回覆「下次啟動生效」（`slash_commands.rs:406`）要改為「已生效」；這個字串在 PR A 改，因為 PR A 起就立即生效。

**技能來源：** 監看使用者與專案 `.claude` 下的 `skills/`、`commands/`、`agents/`，只看 `.md`。目錄清單由 `agent/src/skill_catalog/sources.rs:35` `collect` 的同一份規則產生（抽成函式共用），不可另列一份。同一次 `tick` 的多個檔合併成一次，`file_path` 用第一個。

- 沒有擋下：`live.frozen_skills = None`，並讓執行中的回合更新 `Skill` 工具的目錄（`SkillTool::set_catalog`，由 `sync_live` 呼叫）。系統提示中的技能清單到下一回合才更新，避免同一回合的提示快取失效；模型仍可用名稱呼叫。**與 CC 不同**：CC 在同一回合就列出。
- 擋下：`frozen_skills` 存改變前的目錄，`load_skill_catalog`（`binding.rs:15`）有值時直接回傳。要能取得「改變前」的目錄，`start` 時先載入一次，之後每次採用時更新。
- 代理定義在會話中不重新載入（CC 實測也沒有出現在清單）；事件照樣觸發。

### 5.8 `FileChanged`（PR C）

**新檔 `hooks/src/hook/file_changed.rs`：**

```rust
pub struct FileChangedInput<'a> { /* 共通欄位 */ pub file_path: &'a Path, pub event: &'a str }
#[derive(Default)]
pub struct FileChangedOutcome { pub watch_paths: Option<Vec<PathBuf>>, pub system_messages: Vec<String>, pub failures: Vec<String> }
impl Hooks {
    /// 各組 matcher 以 `|` 切開的字面檔名；沒有 matcher 的組不提供檔名，`*` 是名為 `*` 的檔。
    pub fn file_changed_names(&self) -> Vec<String>;
    pub async fn run_file_changed(&self, input: FileChangedInput<'_>) -> FileChangedOutcome;
}
```

- 比對：`matcher.rs` 加 `"FileChanged"`，對象是檔名（不含目錄）。文件寫明這個事件的名稱清單只允許英數、`_`、`|`；含其他字元就當正規表示式，所以 `.envrc|watched.txt` 是不錨定的正規表示式。需要獨立的判斷，不能用 `tool_matcher::names`。
- 監看清單＝`file_changed_names()` 接在 `exec_cwd::current()` 之後，加上動態清單。主會話切換 worktree 時，在下一次 `tick` 重新計算。
- 檔名清單在會話開始時決定，會話中加入的組不擴充清單（同 CC）；移除的組不再執行。
- **清單為空時不建立監看項目，也不列舉目錄。**
- `watchPaths`：`SessionStart`、`FileChanged` 回傳時取代動態清單，空陣列清空。相對路徑忽略並警告（條文只允許絕對路徑）。多個 hook 都回傳時取聯集；CC 未實測。
- 從 `session_start.rs:13` `UNSUPPORTED` 移除 `watchPaths`，`SessionStartOutcome` 加 `watch_paths: Option<Vec<PathBuf>>`。互動模式由 `interactive/session_start.rs` `finish` 套用；`-p` 由 `commands/default/session_start.rs` 套用。
- 事件依序執行，hook 不延遲工具與請求。`systemMessage` 用 `terminal_output::print` 顯示（只限互動模式）。
- hook 自己改寫被監看的檔會再觸發一次，與 CC 文件的說明相同，不另加防護。

### 5.9 `CLAUDE_ENV_FILE`（PR D）

`FileChanged`、`Setup`、`CwdChanged`、`SessionStart` 共用，現在完全沒有。放在會話目錄，權限 0600，每次 `Bash` 執行前載入。因為涉及 `Bash` 的啟動方式，與監看無關，獨立一張 PR。FR-309-17 已有條文；細節由執行 `SessionStart` 後續批次的人一併設計。**本文不展開。**

## 6. PR 與 commit

前置：SA-346 批次 4（PR #1122）與 SA-413 合入，避免 `matcher.rs`、`hook_events.rs`、`d201_hook_events.rs` 衝突。PR A 不碰這三個檔，可以先做。

### PR A：會話中重新載入設定（4 個 commit）

| commit | 檔案 | 可獨立通過的原因 |
|---|---|---|
| A1 監看比對 | 新 `config/src/file_watch.rs`＋`file_watch/tests.rs`；`config/src/lib.rs` 加 `mod`；移除 `notify` 相依 | 沒有呼叫端 |
| A2 採用的內容與更新欄位 | 新 `settings/accepted.rs`、`settings/live.rs` 與各自的 `tests.rs`；改 `read_obj`（拆出 `parse_obj`）、`read_layer_file` | 沒有 `with` 時行為不變 |
| A3 送到迴圈 | 新 `agent/src/live_settings.rs`、`loop_/live_sync.rs`、`agent/live.rs`；改 `session_rules.rs`、`loop_.rs`、`loop_/tool_call.rs`、`loop_/overflow_retry.rs`、`tool/agent.rs`、`hooks/src/hook.rs` | 沒有 `install` 時行為不變 |
| A4 啟動監看 | 新 `cli/src/config_watch.rs`；改 `tools.rs`（`finish_agent`）、`interactive.rs`、`default.rs`、`structured_output.rs`、`slash_commands.rs` 訊息；新 `cli/tests/it/sa414_reload.rs` | 使用者可見的行為從這裡開始 |

### PR B：`ConfigChange`（3 個 commit）

| commit | 檔案 |
|---|---|
| B1 hook | 新 `hooks/src/hook/config_change.rs`；改 `hook.rs`（`mod`、`pub use`）、`matcher.rs`、`hook_events.rs`、`d201_hook_events.rs`、使用說明 |
| B2 接上設定來源與自己的寫入 | 新 `settings/own_writes.rs`；改 `config_watch.rs` 與 5.7 列出的寫入處；新 `cli/tests/it/sa414_config_change.rs` |
| B3 技能來源 | 改 `config_watch.rs`、`live_settings.rs`、`skill/binding.rs`、`live_sync.rs`；新 `cli/tests/it/sa414_config_skills.rs` |

`hook_events.rs` 的事件要到 B2 才會觸發，所以 B1 不可把它移到 `SUPPORTED`，移動放在 B2。

### PR C：`FileChanged`（3 個 commit）

| commit | 檔案 |
|---|---|
| C1 hook 與比對 | 新 `hooks/src/hook/file_changed.rs`；改 `hook.rs`、`matcher.rs` |
| C2 監看與執行 | 新 `cli/src/config_watch/files.rs`；改 `hook_events.rs`、`d201_hook_events.rs`、使用說明；新 `cli/tests/it/sa414_file_changed.rs` |
| C3 `watchPaths` | 改 `session_start.rs`（hooks、cli 兩處）；新 `cli/tests/it/sa414_watch_paths.rs` |

## 7. 測試

單元測試用傳入的 `Instant`，不睡眠。端到端沿用 `d217_support`（`Sandbox`、`Stub`）、`sa346_prompt_support`（`run`、`hook`、`inputs`）與 PTY 的 `d214_support::Term`。等待一律用 `wait_for` 等結果，不用固定秒數；「沒有發生」的斷言要在同一次執行中等到一個**之後**發生的事件再檢查。

| 測試 | 斷言 | 對照 |
|---|---|---|
| `file_watch/tests.rs` | 連續改變只回報一次；無→有、有→無、改名取代；刪除後在 `gone` 內重建為 `Change`；內容與時間都相同時不回報 | 間隔大於 `settle` 時回報兩次 |
| 同上 | 新加入的路徑不回報；`watch_new` 回報 `Add`；超過上限回 `Err` | 剛好等於上限時成功 |
| `accepted/tests.rs` | 專案檔壞掉時 `update` 回錯誤且內容不變；managed 壞掉時採用；`with` 結束後恢復讀磁碟，panic 後也一樣 | 合法內容時採用 |
| `live/tests.rs` | `apply` 不改 `model`、`mode`、`sandbox`；閘門由開到關時維持開 | 由關到開時套用 |
| `sa414_reload`：`deny_applies` | Bash 寫入 `deny`，之後的 `Read` 被拒 | 寫入不相關的鍵時可讀 |
| `keeps_the_command_line_rules` | 重新載入後 `--disallowed-tools` 仍有效 | 沒有旗標時允許 |
| `broken_project_file` | 壞 JSON 後原本的 `deny` 仍拒絕 | 改成 `{}` 後可讀 |
| `broken_file_does_not_hold_back_managed` | 專案檔已壞，managed 新增 `deny` 後拒絕 | managed 未改時可讀 |
| `broken_managed_file` | 所有權限呼叫拒絕 | 內容合法時正常 |
| `untrusted_allow` | 未信任時新的 `allow` 不生效，新的 `deny` 生效 | 已信任時 `allow` 生效 |
| `gate_cannot_be_lifted` | 刪除 `disableBypassPermissionsMode` 後仍不可切換 | 啟動時就沒有設定時可以 |
| `running_subagent` | 子代理執行中新增 `deny`，它的下一次 `Read` 被拒 | 沒有新增時可讀 |
| `idle_session`（PTY） | 閒置時改檔，下一則訊息使用新規則；輸入中的文字不變 | — |
| `print_output_is_unchanged` | `-p` 期間改壞設定，stdout、stderr 與沒有改時相同 | — |
| `sa414_config_change`：AC-309-27 | `source`、`file_path` 正確；`block` 與結束碼 2 時新 `deny` 不生效 | 結束碼 1 時生效 |
| `block_holds`（D2） | 擋下專案檔後改 local 檔：local 生效、專案的仍不生效 | 專案檔再改一次且不擋時生效 |
| `policy_cannot_be_blocked` | managed 的 `deny` 生效，hook 有執行 | 專案檔同樣的 hook 會擋下 |
| `own_writes` | `/permissions add` 與「不再詢問」立即生效，hook 沒有執行 | 由 Bash 寫入同樣內容時執行 |
| `one_event_for_a_burst` | 20 次寫入 1 個事件 | 間隔 1.5 秒寫 2 次有 2 個 |
| `sa414_config_skills` | 三個檔 1 個事件；擋下後 `Skill` 找不到 | 不擋時同一回合可呼叫 |
| `sa414_file_changed`：AC-309-29 | `change`、`add`、`unlink` 各一次 | 清單外的檔沒有事件 |
| `names_without_a_matcher_watch_nothing` | 沒有事件 | 另一組有檔名時兩組都執行 |
| `a_slow_hook_does_not_delay_tools` | hook 等待期間，下一個請求已送出 | — |
| `sa414_watch_paths` | 絕對路徑、尚不存在的檔、目錄；`FileChanged` 回傳後舊的不再觸發 | matcher 的檔仍觸發 |

建議 swe 另跑的既有測試：`d177_hook_layers`、`d201_hook_events`、`d179_broken_settings_mcp`、`d114_print`、`d148_rules`、`sa017_deny_entrypoints`、`sa173_gate_warning`、`sa311_hook_on_failure`、`sa334_safe_mode`、`sa336_network_rules`、`sa346_session_start`、`sa355_session_rules`、`sa381_permission_mode`、`sa096_statusline`、`d103_skill_tool`、`permissions_rules`。

### 會改變的既有行為（寫入 changelog）

- 權限規則、hook 與技能設定在會話中改變後約 1～1.5 秒生效，以前要重新啟動。`/permissions add`、`remove` 立即生效。
- 「不再詢問」寫入的規則，同一專案的其他會話也會立即生效。
- 會話中設 `disableAllHooks` 會停止 hook。

## 8. 其他事件的分批建議

以下只定順序，沒有做逐檔設計。

| 批次 | 內容 | 前置 |
|---|---|---|
| E | `PostCompact`（FR-309-32） | SA-413 |
| F | `Setup` 與三個旗標（FR-309-27） | PR D（`CLAUDE_ENV_FILE`）；也可先不提供該變數並註明 |
| G | `InstructionsLoaded` 的 `session_start`、`include`、`compact`（FR-309-28） | SA-413；其他兩種原因隨延遲載入驗收 |
| H | `MessageDisplay`（FR-309-33） | 獨立；互動模式要改串流顯示，風險最高，放最後 |
| I | `CwdChanged`（FR-309-30） | `Bash` 保留工作目錄（尚無任務）、PR C、PR D |

## 9. 待決事項

| # | 問題 | 預設 | 決定者 |
|---|---|---|---|
| 1 | D1：壞檔沿用最後一次的內容 | 照本設計 | pm |
| 2 | D2：被擋下的檔持續擋下 | 照本設計 | pm |
| 3 | D3、D5：`FileChanged` 的兩個差異 | 照本設計 | pm |
| 4 | 沙箱設定與 `env` 是否會話中更新 | 不更新；`env` 另立一項 | pm |
| 5 | `CwdChanged` 需先讓 `Bash` 保留 `cd` | 登錄新任務，AC-309-28 移到該任務之後 | pm |
| 6 | 新技能在同一回合可呼叫但不列出 | 照本設計，保留提示快取 | pm |
| 7 | 輪詢而非 `notify` | 輪詢 | lead |
| 8 | `cli/src/statusline.rs:125` 每次提示前自行讀磁碟，因此不受 `ConfigChange` 的擋下影響 | PR B 改為在 `Accepted` 上載入 | lead |

## 10. 排除的方案

- **替換整份 `Settings`：** 啟動時有十多處依命令列修改設定，重做一次容易漏；也會讓端點與模型在會話中改變，繞過啟動檢查。
- **每次工具呼叫前直接 `Settings::load()`：** 沒有合併與採用的概念，無法擋下；每次呼叫要讀約 20 個檔。
- **把所有 `Arc<Settings>` 換成共用容器：** 要改約 100 處，而多數欄位本來就不該更新。
- **只在有 `ConfigChange` hook 時才重新載入：** 與 CC 不同，且新增 hook 會改變不相關的行為。
