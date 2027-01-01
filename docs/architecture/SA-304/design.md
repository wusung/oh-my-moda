# SA-304 互動選單命令：分批設計

架構師，2027-01-01。規格：REQ-286。實測對象：Claude Code（CC）2.1.358，輸出在 `cc-2.1.358/`，以 `run.sh`、`probe.py` 重跑；`/mcp`、`/plugin` 另引用 sa 的 `r286/out/`。
程式現況以讀 main 原始碼為準；**本設計沒有編譯，也沒有跑過 ommd 測試。**

## 1. 結論

1. 先做兩張沒有前置的小 PR（0、B1）。**SA-135、SA-330、SA-356 不必等整個 SA-304，只等 B1 與 SA-396。**
2. **`/plugin` 文字版（A）不依賴選單。** 只等 SA-063（PR #1117）與 PR 0，完成後即可重驗 SA-134。
3. 選單畫在固定底部區，開啟期間取代整個底部區，不印進對話區；所有命令共用一個執行端（B2）。
4. **REQ-286 有三處與 CC 實測不符**，要在 B1 派工前由 pm 決定（第 3 節）。
5. 寫入設定統一走一個新函式。`model` 是物件時只能改 `name`，否則會刪掉使用者的 `endpoint` 與 `api_key`。

## 2. 批次

沿用 pm 的 A～H 代號；新增 0，並把 B 拆成兩張。

| 批 | 內容 | 前置 | 完成後可解除 |
|---|---|---|---|
| **0** | 純搬移：`/model` 分派移到新檔 `interactive/local_commands.rs` | 無，**可以現在派** | A、B2 互不等待 |
| **B1** | `ui/src/picker/`：選單狀態、按鍵、排版，純函式 | 第 3 節第 1、2 項的決定 | 與 SA-396 合入後：**SA-356** → SA-330、SA-135 |
| **A** | `/plugin` 文字版，本會話立即生效 | 0、SA-063 | **SA-134** 重驗 |
| **B2** | 執行端、設定寫入函式、`/model` 選單 | 0、B1、SA-396 | **SA-143**（連同搜尋框） |
| **C** | `/config`、`/settings` | B2 | — |
| **D** | `/plugin` 選單的 Installed 分頁 | A、B2 | SA-147 |
| **E** | `/mcp` 清單、詳細頁、重新連線 | B2 | — |
| **F** | `/mcp enable`、`disable` 與狀態檔 | E | — |
| **G** | `/effort` 滑桿；`/model` 內的 `←` `→` | B2、SA-179 | — |
| **H** | Installed 分頁列出 MCP 伺服器 | D、F | — |

```mermaid
graph LR
  P0[0 搬移] --> A
  S063[SA-063] --> A --> S134[SA-134]
  P0 --> B2
  B1 --> B2
  S396[SA-396] --> B2
  B1 --> S356[SA-356]
  S396 --> S356 --> S330[SA-330]
  S356 --> S135[SA-135]
  B2 --> S143[SA-143]
  B2 --> C
  B2 --> E --> F
  A --> D
  B2 --> D --> S147[SA-147]
  B2 --> G
  S179[SA-179] --> G
  D --> H
  F --> H
```

- B2 之後 C、D、E 可並行：各改自己的新檔，共同的檔案只有 `local_commands.rs`、`registry.rs`、`/help` 與 `tests/it/main.rs`，每張各加幾行。
- 這修正 pm 原本的 A→B→C→D→E→F 直線順序。人力只有一名時的建議順序：0、B1、A、B2、SA-356、C、E、F、D、G、H。
- **與其他工作：** B2 改 `bottom_bar.rs`、`layout.rs`，SA-396 也改，所以排在其後。SA-199 的 `/rewind` 照原設計使用 `ask_menu`（它需要輸入說明文字），不等 SA-304。SA-420 PR 5b 誰先合入都可以（第 5.3 節）。

## 3. CC 實測與 REQ-286 的差異

| # | 項目 | CC 2.1.358 | REQ-286 | 建議 |
|---|---|---|---|---|
| 1 | 到頂、到底 | `/model`、`/mcp` 都**循環**（`wrap`、`mcpwrap`） | 不循環（FR-286-02、AC-286-01） | 照 CC。`select_menu` 與核准選單現在就是循環 |
| 2 | `Ctrl+C` | 第一次只提示 `ctrl+c again to close`（`wrap`、`config2`） | 等同 Esc | 照 CC |
| 3 | 回應中輸入 `/model` | **立刻開啟**，回應同時繼續（`busy`） | 回合後才開 | 維持 REQ：回合中換模型要另外處理執行中的迴圈。由 pm 記錄理由 |
| 4 | 已有對話時換模型 | 先問 `Switch model?`，說明快取失效（`model`） | 未提 | B2 一併做，用同一元件兩個選項 |
| 5 | `/config` 的 `verbose` | 有 | AC-286-10 用它驗收 | ommd 沒有這個設定；AC 改用 `turnDuration` |
| 6 | `/config a=1 壞key=2` | 有效的寫入，無效的報錯（`config3`） | 「不寫入」，未說明混合時 | 照 CC，逐一處理 |

其他要照做的實測結果：

- `/model` 按數字 `4` 直接選定並儲存（`wrap`）。
- 取消後的文字各命令不同：`/model` 印 `Kept model as …`，`/effort` 印 `Cancelled`。lead 已裁決 ommd 全部用 `<命令> cancelled`，維持。
- `/model` 的 Enter 寫入 `model`；`/model default` 刪除該 key；`s` 不寫檔。
- `/effort` 的 Enter 寫 `modelSettings.<模型>.effortLevel`，與 pm 裁決相同。
- `/mcp disable b` 寫入 `disabledMcpServers`，清單顯示 `◯`；詳細頁只剩 `Enable`、`Back`；未知名稱印 `MCP server "nosuch" not found`。
- `/model nosuch` 在 CC 會接受並警告。ommd 維持拒絕（REQ-286 FR-286-41，模型清單來自端點）。

## 4. PR 0 與 B1

### 4.1 PR 0（純搬移）

`interactive_loop` 正好在 197 行的基準上限，不能再加分派。

```rust
// cli/src/interactive/local_commands.rs（新檔）
/// 由 CLI 處理的斜線命令；處理了回傳 true。
pub(super) async fn run(input: &str, settings: &Settings, current_model: &mut String, agent: &Arc<Mutex<Agent>>) -> bool
```

`interactive.rs` 的 3 行 `/model` 分支換成 `if local_commands::run(…).await { continue; }`。之後每個命令只在這個新檔加一行。行為不變，PR 說明照「純搬移」規定。SA-396 改的是同檔其他段落，應可自動合併。

### 4.2 B1：`ui/src/picker/`

只有新檔，外加 `ui/src/lib.rs` 一行。不碰終端、stdin 與時鐘（時間由參數傳入）。

```rust
pub struct Item { pub label: String, pub note: String, pub current: bool, pub enabled: bool }
pub struct List { pub items: Vec<Item>, pub cursor: Option<usize>, top: usize }
impl List {
    pub fn new(items: Vec<Item>) -> Self;               // 游標停在 current，沒有時停在第一個可選的項目
    pub fn step(&mut self, down: bool);                 // 循環，跳過 enabled=false
    pub fn replace(&mut self, items: Vec<Item>);        // 過濾結果改變；游標回到第一項
    pub fn rows(&mut self, width: usize, height: usize, depth: ColorDepth) -> Vec<String>;
}
pub struct Screen { pub title: String, pub lead: Vec<String>, pub list: List, pub tabs: Option<Tabs>,
                    pub hotkeys: &'static [char], pub adjust: bool, pub numbered: bool, pub footer: String }
pub enum Event { Pick(usize), Hot(char, usize), Adjust(usize, i8), Tab(usize), Close }
impl Screen {
    pub fn press(&mut self, key: Key, now: Instant) -> Option<Event>;
    pub fn rows(&mut self, width: usize, height: usize, depth: ColorDepth) -> Vec<String>;
}
pub fn keys(bytes: &[u8]) -> Vec<Key>;                   // 一次送達多個按鍵時逐一取出
```

- **分兩層的理由：** SA-356、SA-330、SA-135 的清單附在輸入列上方，按鍵屬於輸入列，只用 `List`。`/model`、`/config` 等獨占畫面，用 `Screen`。
- **控制字元：** 模型名稱、外掛說明、MCP 訊息都是外部內容。`rows` 內一律轉成單行並處理控制字元，呼叫端不必各自記得。寬度依顯示欄數計算，中文不可切半。
- **捲動：** 游標永遠可見；上下還有內容時顯示 `↑ N more`、`↓ N more`。
- **`Ctrl+C`：** `Key::Interrupt` 第一次把頁尾換成 `ctrl+c again to close`，800 ms 內第二次回 `Close`。CC 的時限沒有量測，800 ms 沿用現有的 `Ctrl+D`。
- 搜尋框不在 B1。它需要 SA-396 的 `line_editor::Buffer`，由 SA-143 加上；`List::replace` 已預留。

## 5. B2：執行端與 `/model`

### 5.1 執行端 `cli/src/menu_session.rs`（新檔）

```rust
pub(crate) struct MenuSession { /* 依序釋放：畫面 → 訊號 → 回合狀態 */ }
impl MenuSession {
    pub fn open() -> Option<Self>;                              // 沒有底部區或放不下時為 None
    pub async fn ask(&mut self, screen: &mut Screen) -> Event;  // 取消、EOF、放不下都回 Close
    pub async fn wait<T>(&mut self, text: &str, work: impl Future<Output = T>) -> Option<T>; // Ctrl+C 或 Esc 回 None
}
```

1. `open` 取得 `bottom_bar::begin_turn()` 與 `turn_interrupt::Between`，做法同 SA-199 的 `/rewind`。沒有 `Between` 時，`PromptSigint` 已經還原，按 `Ctrl+C` 會結束 ommd。
2. `ask` 在 `spawn_blocking` 中讀鍵；同時等 `Between::interrupted()`，收到就轉成 `Key::Interrupt` 交給讀鍵端。
3. 讀鍵端是 `ui/src/picker/run.rs`（B2 新增），使用既有的 `Prompt::start(Kind::Menu)`。**不可用 `ask_menu`：** 它的 Esc 會呼叫 `report_esc()`，那是中斷回合用的。
4. **避免誤選：** 選單第一次畫出之前送達的位元組，移到輸入列草稿，不當成選擇。換到下一個畫面時，同一批剩下的按鍵丟棄；關閉選單時，剩下的放回輸入列。
5. `wait` 供 `/mcp` 重新連線等動作使用，期間顯示一行文字。
6. `open` 回 `None` 時，命令改印文字版。`-p` 與非終端本來就走文字版，兩者共用同一個函式，不另寫後備選單。

### 5.2 底部區

- `Content` 加 `panel: Option<Vec<String>>`。`compose` 開頭加一段：有 `panel` 且沒有 `menu` 時只排這些列，不畫輸入列、狀態列與模式列。其他排版不變，與 SA-396 的衝突最小。
- 可用高度為終端列數減 2。關閉後底部區自行重畫，對話區只留下一行結果。
- 縮放沿用 `bottom_bar/menu.rs` 的 `idle`。縮到放不下時等同取消，不改任何狀態。
- 開啟期間鍵入的草稿仍在 `content.input`，關閉後照常顯示。

### 5.3 與其他詢問的先後

權限選單 `menu` → `panel` → 背景子代理的 `pane`（SA-420 PR 5b）→ 沙箱網路詢問 `question`。選單期間沒有主回合，`menu` 不會出現。PR 5b 先合入時，`open` 要先取得 `questions::main_turn()` 並保留到關閉；B2 先合入時由 5b 加上。背景審查完成的通知等選單關閉後才顯示。

### 5.4 設定寫入 `config/src/user_setting.rs`（新檔）

```rust
/// 改寫使用者設定檔的一個 key；`None` 為刪除。保留其他內容，檔案損壞時不寫入並回錯誤。
pub fn write(path: &[&str], value: Option<Value>) -> Result<Written, String>
pub struct Written { pub file: PathBuf, pub overridden_by: Option<PathBuf> }
```

- 位置用既有的 `autocompact_window::default_write_path()`（`$OMMD_SETTINGS_FILE` 或 `~/.ommd/settings.json`）。
- 用既有的 `file_update::locked` 與 `replace_if_unchanged`：兩個 ommd 同時寫入不會互相蓋掉，中途失敗不會留下半個檔案。新檔為 0600；檔案不存在時先建立。
- **`model` 特例：** 現有值是物件時改 `model.name`，不可換成字串。`endpoint` 與 `api_key` 存在同一個物件。別名（`opus` 等）只在字串寫法展開，所以物件時要寫入展開後的完整名稱。
- 專案層設定了同一個 key 時，使用者層的值不會生效。`overridden_by` 讓命令多印一行：`Saved, but <檔案> sets it for this project.`

### 5.5 `/model`

`model_command.rs` 拆成「取得清單」「套用」「印出」三段；選單在新檔 `interactive/model_menu.rs`。

1. 清單來源與現在相同：moda 端點、`modelOverrides`、已設定的自訂供應商，並套用模型政策。某個來源失敗時，在標題下列出原因，其餘照列；全部失敗時不開選單，印錯誤與目前模型。
2. Enter：切換並存為預設；`s`：只換本會話；數字 1～9 等同 Enter。超過 9 項時不顯示編號，也不接受數字。
3. 已有對話且選了不同模型：先顯示 `Switch model?`。
4. **先切換，再寫檔。** 寫檔失敗時本會話仍已切換，並說明沒有存成預設。`current_model` 只能在切換成功後改。
5. `/model <名稱>` 也改為存成預設（FR-286-41）。**這是行為改變，要寫入 changelog。** `/model default` 刪除設定；物件時只刪 `name`。

## 6. A：`/plugin` 文字版

- **問題：** `commands/plugin/*.rs` 的 `run` 直接印出並呼叫 `exit`。在會話中呼叫，一個打錯的名稱就會結束 ommd。
- **做法：** 每個子命令拆成 `apply(…) -> Result<Report, Failure>` 與原本的 `run`。`run` 只負責印出與結束碼，CLI 的輸出與結束碼不變。`Failure` 帶原訊息；`Placed` 的還原留在 `apply` 內。
- 本批涵蓋 `install`、`uninstall`、`enable`、`disable`、`list`。拆分與新命令分兩個 commit。
- 參數以現有的 clap 定義解析（`try_parse_from`），錯誤與 `--help` 印出後回到輸入列。引號依 shell 規則切開；Windows 路徑的 `\` 不可被吃掉。
- **立即生效（pm 裁決）：** 新增 `Agent::unload_plugin(name)`，移除 `loaded_plugins` 中的項目與它登記的技能。安裝、啟用為先卸載同名再 `load_installed_plugin`；停用、移除只卸載。hook 每回合從 `loaded_plugins` 重取，不必另外處理。
- 只卸載來自安裝紀錄的外掛；`--plugin-dir` 載入的同名外掛保留，並說明本會話仍在使用。
- 外掛被停用後，原本因同名而略過的技能不會自動補上；新會話才會。照實印出，不另做重算。
- install 命令可能執行 30 秒，期間要能以 `Ctrl+C` 中斷，並終止它的行程群組。**安全：** 外掛內容不因此多取得權限；只有使用者親自輸入才能觸發，模型輸出的文字不經過這個分派。
- `-p '/plugin list'` 可用；`-p` 的其他子命令維持 `ommd plugin …`，由 pm 確認。

## 7. C～H

**C `/config`：** 一個 key 一筆的表格（`interactive/config_keys.rs`，依字母序），欄位為 key、顯示名稱、設定路徑、值的種類、讀取函式。選單、`key=value`、`--help` 都由它產生。ommd 已有的設定：

| key（同 CC） | 設定 | 種類 |
|---|---|---|
| `autoCompact` | `autoCompactEnabled` | 布林 |
| `editor` | `editorMode` | `normal`、`vim` |
| `model` | `model` | 開 `/model` 選單 |
| `outputStyle` | `outputStyle` | 清單 |
| `permissionMode` | `permissions.defaultMode` | 清單 |
| `recap` | `sessionRecap` | 布林 |
| `thinking` | `alwaysThinkingEnabled` | 布林 |
| `turnDuration` | `showTurnDuration` | 布林 |
| `worktreeBaseRef` | `worktree.baseRef` | `fresh`、`head` |

- `checkpoints` 等 SA-199 PR 2 啟用後加入；`gitignore` 由 SA-330 加入；`verbose` 等不支援的不列。以上是依設定名稱比對，swe 要逐一確認改完會生效；不會即時生效的，說明下一個會話才生效。
- `permissionMode` 不提供 `bypassPermissions`（CC 也沒有），且只影響新會話。
- 現在的 `/config` 印出整個 `Settings`，改為選單或文字清單。既有的 `/config sessionRecap on|off` 保留。

**D `/plugin` 選單：** Installed 分頁與詳細頁，動作呼叫 A 的 `apply`。只有一個分頁時不顯示分頁列；SA-147 加入第二個。變更在關閉選單時套用（CC：`Applies when you close this menu.`）。

**E `/mcp`：** 依來源分組列出，狀態取自目前會話，不為了顯示清單而重新連線。詳細頁有 `View tools`、`Reconnect`、`Back`，並顯示 SA-131 的 Server message。`McpClientPool` 會保留已結束的連線，所以要新增 `reset(name)`：關閉、清空該項，再走既有的 `connect_one`。沒有 OAuth 登入時不顯示 `Authenticate`。

**F 停用：** 存在 `~/.ommd.json` 的 `projects[<目錄>].disabledMcpServers`，以 `file_update` 寫入。目錄的寫法與信任清單共用同一個函式。啟動時（含 `-p`）排除停用的伺服器：不啟動行程，也不提供工具。會話中停用要先等該伺服器進行中的呼叫結束或取消。

**G `/effort`：** 等 SA-179 決定送給 moda 的格式。目前只有自訂供應商會送出 `reasoning_effort`；在此之前加入 `/effort`，對 moda 模型沒有作用，屬於不該上架的空開關。

**H：** 沿用 E 的資料與動作，只加列。

## 8. 測試

元件以單元測試驗證；命令以 `cli/tests/it/` 的 PTY 測試驗證，沿用 `d217_support`。

| # | 批 | 情境 → 預期 | 對照 |
|---|---|---|---|
| T1 | B1 | 5 項，第一項 `↑` → 第 5 項；再 `↓` → 第 1 項 | 停用的項目被跳過 |
| T2 | B1 | 50 項、高度 8 → 游標可見，`↑ N`、`↓ N` 數字正確 | 5 項不顯示 |
| T3 | B1 | 名稱含 `\x1b[2J`、換行、中文，寬 20 → 每列不超寬、沒有控制字元 | — |
| T4 | B1 | 一次送達 `↓↓Enter` → 選到第 3 項 | — |
| T5 | B2 | 開 `/model`、移動、Esc → 設定檔位元組不變，模型不變 | Enter → 兩者都變 |
| T6 | B2 | `s` → 下一個請求用新模型，設定檔不變 | — |
| T7 | B2 | `model` 是含 `endpoint`、`api_key` 的物件 → Enter 後兩者仍在 | 字串 → 仍為字串 |
| T8 | B2 | 選單中 `Ctrl+C` 一次 → 仍開著；兩次 → 關閉，ommd 仍在執行 | 回到輸入列後的兩次 → 結束 |
| T9 | B2 | 選單畫出前送達 `Enter` → 沒有選定 | 畫出後 → 選定 |
| T10 | B2 | 選單中縮到 30x8 → 等同取消；放大後輸入列正常 | — |
| T11 | B2 | 設定檔不是合法 JSON → 不寫入、印錯誤，本會話仍切換 | — |
| T12 | B2 | 專案設定了 `model` → 印出被覆蓋的說明 | — |
| T13 | B2 | 端點回 500 → 印錯誤與目前模型，不開選單 | — |
| T14 | B2 | 兩個行程同時寫不同的 key → 兩個都在 | — |
| T15 | A | `/plugin enable nosuch` → 印錯誤，ommd 仍在執行 | CLI → 結束碼 1，文字不變 |
| T16 | A | 會話中安裝含技能與 hook 的外掛 → 同會話可用 | 停用後兩者都不作用 |
| T17 | A | install 命令執行中按 `Ctrl+C` → 行程結束，安裝紀錄不變 | — |
| T18 | C | `turnDuration=false nosuch=1` → 前者寫入，後者報錯 | `turnDuration=maybe` → 不寫入 |
| T19 | C | `--help` 的 key 與選單列出的相同 | — |
| T20 | E | 伺服器行程已結束 → `Reconnect` 後工具可用 | — |
| T21 | F | 停用後重開會話 → 沒有啟動該行程 | 另一個目錄 → 照常啟動 |

T7、T8、T9、T15 要先確認在缺少對應保護時會失敗。

## 9. 不採用的做法

| 做法 | 原因 |
|---|---|
| 擴充 `select_menu` | 直接印在對話區，底部區同時重畫會錯位；不處理縮放與捲動 |
| 沿用 `ask_menu` | Esc 會中斷回合；沒有分頁、熱鍵與捲動 |
| 用 alternate screen | lead 已於 2026-12-20 裁決不用 |
| B 做成一張 PR | 讓 SA-356 等三項多等執行端與 `/model` |

## 10. 請決定

**lead：**

1. 批次與順序（第 2 節）。PR 0 可以現在派。
2. `/config` 的 9 個 key（第 7 節 C）。

**pm：**

1. 循環移動與 `Ctrl+C` 按兩次，改照 CC。**B1 派工前需要。**
2. 回合中輸入選單命令：維持回合後開啟，記錄與 CC 不同的理由。
3. 已有對話時換模型先確認：建議照 CC。
4. AC-286-10 改用 `turnDuration`；`key=value` 混合有效與無效時照 CC 逐一處理。
5. `-p` 只開放 `/plugin list`：建議同意。CC 的 `-p` 行為沒有量測。

## 11. 另外發現，未處理

`/output-style` 寫入設定時，如果 `.claude/settings.local.json` 不是合法 JSON，會當成空檔並覆寫，使用者原本的內容（含權限規則）會遺失：`agent/src/slash_commands/output_style.rs` 的 `write_output_style_local_settings`，`unwrap_or_default()`。這是讀程式所得，沒有實測。修正很小：解析失敗時回錯誤，不寫入。
