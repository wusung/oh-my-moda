# SA-083：marketplace 用戶端 A 階段的跨模組設計

作者：architect，2026-12-31。基準：main `cdb94e9fe`。
需求：REQ-063 FR-063-09～18、NFR-063-05～06、AC-063-06～14。拆單沿用 triage 的 083a（本機）、083b（移除）、083c（git）。
依據：讀程式，以及 Claude Code（CC）2.1.357 的 12 個情境（`probe.py`、`run.sh`、`cc-2.1.357/`；斷網沙盒加本機 git 伺服器）。**沒有編譯 Rust。**
路徑：`cli/`、`agent/`、`config/` 為 `oh-my-moda/crates/oh-my-moda-*/`。

## 1. 七點定案

| # | 問題 | 定案 |
|---|---|---|
| 1 | 安裝紀錄 | `InstalledPlugin` 加 `marketplace: Option<Origin>`，內容是名稱與**安裝當時的來源**。舊紀錄沒有這一欄，照常讀取 |
| 2 | 載入端 | 技能與 MCP 名稱**不含** marketplace，維持 `good:hello`、`plugin:good:s1`，與 SA-384 一致。只有資料目錄含：`good-mk` |
| 3 | 目錄佈局 | clone 放 `~/.ommd/plugins/marketplaces/<名稱>`，複本放 `~/.ommd/plugins/cache/<marketplace>/<外掛>/<內容 id>`；本機 marketplace 直接從原目錄載入 |
| 4 | 註冊 | 設定檔的 `extraKnownMarketplaces` 決定**有哪些**；新檔 `~/.ommd/plugins/marketplaces.json` 記錄**加入順序**與 clone 的來源 |
| 5 | 檢查點 | `config` crate 的 `marketplace::check_source`；載入端只在 `session_plugins::load_from_registry` 呼叫，三個入口都經過它 |
| 6 | `pluginRedirects` | 鍵與目標都是 `外掛@marketplace`；**A 階段不改 `state.rs` 的導向**，留給 B 階段與 SA-164 |
| 7 | 專案層 | 由讀取註冊的函式回報、`plugin` 命令印一次警告；使用者層包含 `~/.ommd`、`~/.claude` 與 `$OMMD_SETTINGS_FILE` |

## 2. CC 實測

| 條件 | 結果 | 情境 |
|---|---|---|
| 條目名稱 `good`，`plugin.json` 的 `name` 是 `inner` | 安裝、`list`、停用都用 `good`；技能是 `inner:hello`，MCP 是 `plugin:inner:s1`，資料目錄是 `good-mk` | `names` |
| 先加入 `zz` 再加入 `aa`，`install good` | 安裝 `good@zz`：**依加入順序**（REQ 原記為未證實） | `order` |
| 兩個同名外掛都安裝 | 紀錄並存，但會話只執行先安裝者的 hook | `order` |
| 條目 `source` 錯誤、缺少或型別不支援 | `marketplace add` 仍成功；**只有安裝該外掛時失敗** | `entries` |
| 沒有 `plugin.json`，條目宣告 `skills` | 條目的 `skills` 生效 | `entries` |
| 沒有版本的 git 外掛 | 版本顯示 commit 前 12 碼 | `git` |
| git marketplace 內指向 clone 之外的連結 | 複製時略過 | `git` |
| `o/r@dev`、`o/r#dev` | 都存成 `{"source":"github","repo":"o/r","ref":"dev"}` | `ref` |
| `https://github.com/o/r`、`….git#dev` | 存成 `{"source":"git","url":"….git","ref":"dev"}` | `ref` |
| 其他主機且沒有 `.git` | 當成 `marketplace.json` 下載 | `ref` |
| 網址含帳號密碼 | 原樣寫入設定檔，只在顯示時隱藏 | `ref` |
| 同名改指向另一個本機目錄 | 已安裝的外掛立即從新目錄載入 | `replace` |
| 來源目錄不見 | `list` 顯示載入失敗；會話照常啟動 | `replace` |
| 設定檔不是合法 JSON | exit 1，檔案不變 | `broken` |
| 設定檔是 `[]` | exit 0 加警告，沒有寫入 | `broken` |
| 直接指定不在 `.claude-plugin/` 內的 `marketplace.json` | 加入成功，但根目錄錯誤，外掛裝不起來 | `file` |
| `pluginRedirects` 為 `{"good@aa":"good@bb"}`，且 `bb` 由 managed 設定宣告 | 會話啟動時安裝 `good@bb`，移除 `good@aa` 的紀錄 | `redirect-managed` |
| 同上，但 `bb` 只由使用者加入；或鍵、目標缺少 marketplace | 沒有作用 | `redirect` |

沒有測：GitLab 等其他主機的網址、YAML 設定、macOS 與 Windows。

## 3. 各點設計

### 3.1 安裝紀錄（`cli/src/commands/plugin/state.rs`）

```rust
/// 從 marketplace 安裝時的來源；直接安裝與舊紀錄為 None。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Origin { pub name: String, pub source: marketplace::Source }

// InstalledPlugin 新欄位
#[serde(default, skip_serializing_if = "Option::is_none")]
pub marketplace: Option<Origin>,

impl InstalledPlugin {
    pub fn id(&self) -> String;         // "good@mk"，沒有 marketplace 時為 "good"
    pub fn data_id(&self) -> String;    // data_id(&self.id(), true)："good-mk" 或 "good"
    /// 舊版只登記名稱、沒有取得內容的紀錄。
    pub fn is_placeholder(&self) -> bool;
}
```

- **為什麼記錄來源：** marketplace 可以改指向新來源。SA-164 若只看目前的註冊，使用者可以從被封鎖的來源安裝，再把同名 marketplace 改到允許的來源，舊內容就會通過檢查。
- `name` 用**條目的名稱**；`source` 仍寫 marketplace 名稱，與現在相同，`plugin list` 的格式不必改。直接安裝的 `default` 不再與同名 marketplace 混淆，因為判斷只看新欄位。
- `is_placeholder`：`path` 為 `None`、`redirected_to` 為 `None`，且 `source` 不以 `managed-redirect:` 開頭。

| 已有同名紀錄 | `install good@mk` |
|---|---|
| 同一個 marketplace | exit 0，說明已安裝；`--force` 才重裝 |
| 佔位紀錄 | 取代，保留 `options` |
| 其他來源（直接安裝、其他 marketplace） | exit 1，指出現有來源（FR-063-16），登錄檔不變 |

反方向也要擋：已有 `good@mk` 時，從路徑或 git 安裝同名外掛同樣拒絕。

`find_plugin` 在「名稱完全相同」之後加一條：參數等於 `id()`。D-312 與 SA-063 都改寫了這個函式，以合入後的版本為準。

B 階段的同名並存只要把比對鍵由 `name` 改為 `id()`，紀錄格式不必再改。

### 3.2 載入端（`agent/src/plugin/loading.rs`、`cli/src/session_plugins.rs`）

現在 `load_installed_plugin(path, name)` 的 `name` 同時決定兩件事：沒有清單時的外掛名稱，以及資料目錄。拆開：

```rust
pub fn load_installed_plugin(&mut self, path: &str, name: &str, data_id: &str) -> anyhow::Result<usize>
```

- `session_plugins.rs` 的呼叫改為 `(path, &plugin.name, &plugin.data_id())`。`load_plugin_inner` 的 `installed: bool` 改為 `data_id: Option<&str>`。
- SA-384 的 `registered` 仍為 `plugin.name`；`mark_notified` 以名稱比對，A 階段名稱唯一，不必改。
- 所有計算資料目錄 id 的地方都改用 `InstalledPlugin::data_id()`：`uninstall.rs` 的 `remove_data_dir` 與 `kept_ids`、D-312 的 `rename.rs`。**漏掉 `kept_ids` 會刪除另一個外掛的資料**：`good@mk` 與直接安裝的 `good-mk` 的 id 相同。
- 直接安裝的外掛 id 不變，既有資料不必搬移。

### 3.3 目錄

```text
~/.ommd/plugins/
  registry.json
  marketplaces.json                         加入順序與 clone 來源
  marketplaces/<marketplace>/               git clone
  cache/<marketplace>/<外掛>/<內容 id>/      複本
```

- 內容 id：git 為 commit 前 12 碼；本機為複本內容 sha256 的前 12 碼。**不用版本字串**：它來自不可信的清單，可能含 `../`，同一版本的內容也可能不同。
- `<marketplace>` 與 `<外掛>` 先通過名稱規則才能組成路徑。
- 什麼時候複製：

| 來源 | 有 `plugin.json` | 沒有 `plugin.json` |
|---|---|---|
| 本機 | 不複製，`path` 為原目錄 | 複製，並由條目產生 `.claude-plugin/plugin.json` |
| git | 複製 | 複製並產生 |

  產生清單時，去掉條目的 `source`、`category`、`tags`、`strict`，其餘照抄。載入端只讀 `plugin.json`，這樣 `skills`、hook 與 MCP 的既有檢查全部沿用。不可寫入使用者的目錄。
- 複製規則（新檔 `install/copy_tree.rs`）：只複製一般檔案、目錄，以及**解析後仍在外掛目錄內**的相對連結；其他連結、具名管道與 `.git` 略過並警告。否則外掛可以用連結把 `~/.ssh` 的內容帶進技能。
- 換版沿用 `git_install.rs` 的 `swap_into_place` 與 `Placed::roll_back`。
- 移除外掛時**不立即刪除複本**：進行中的會話仍從該目錄執行 hook。在目錄寫入 `.orphaned`；之後執行 `plugin install`、`uninstall` 或 `marketplace` 命令時，刪除標記超過 7 天且登錄檔沒有引用的目錄。
- 直接安裝 git 位址的 `~/.ommd/plugins/git/` 不變。

### 3.4 註冊

| 內容 | 位置 |
|---|---|
| `Source` 型別、設定項目的解析與顯示、`check_source` | 新檔 `config/src/marketplace.rs` |
| 使用者設定檔的安全寫入 | 新檔 `config/src/settings/user_file.rs` |
| `marketplace.json` 解析 | 新檔 `cli/src/commands/plugin/marketplace/manifest.rs`，`plugin validate` 共用 |
| `marketplaces.json` 與查找 | 新檔 `cli/src/commands/plugin/marketplace/store.rs` |

```rust
// config/src/marketplace.rs
#[serde(tag = "source", rename_all = "lowercase")]
pub enum Source {
    Directory { path: PathBuf },
    File { path: PathBuf },
    Github { repo: String, #[serde(rename = "ref")] reference: Option<String> },
    Git { url: String, #[serde(rename = "ref")] reference: Option<String> },
}
impl Source { pub fn from_entry(entry: &Value) -> Result<Self, String>; pub fn shown(&self) -> String; }
pub fn valid_name(name: &str) -> bool;

// store.rs
pub struct Known { pub markets: Vec<Market>, pub ignored: Vec<PathBuf> }
pub struct Market { pub name: String, pub source: Result<Source, String>, pub defined_in: PathBuf, pub root: Option<PathBuf> }
pub fn load() -> anyhow::Result<Known>;
```

**加入順序不能由設定檔取得。** `serde_json` 沒有開啟 `preserve_order`，讀寫都依字母排序。`marketplaces.json` 用陣列：

```json
{"marketplaces":[{"name":"zz","source":{"source":"github","repo":"o/r"},"commit":"4b63397de523…"}]}
```

- 不在這個檔案的註冊（手寫的、來自 `~/.claude` 的）排在後面，依名稱排序。
- git 註冊的 `source` 必須與這個檔案的記錄相同，才使用 clone；不同或沒有記錄時，回報「尚未取得，請執行 `ommd plugin marketplace add <來源>`」。否則改了設定中的網址，仍會用到舊內容。
- `marketplaces.json` 壞掉或遺失：視為空的並警告，只影響順序與 clone。
- 使用者設定中型別未知的項目保留原樣，`list` 標示不支援。

寫入設定檔（`user_file.rs`，以 `local_rules.rs` 的 `write_atomic` 為底）：

- 不是合法 JSON、最上層不是物件、`extraKnownMarketplaces` 不是物件 → exit 1，檔案逐位元組不變。最後一種 CC 會直接覆寫；這裡不覆寫，以免遺失使用者內容。
- `~/.ommd/settings.json` 是連結時，寫到 `link_registry::resolve` 得到的檔案，連結保留。不可用一般的 `canonicalize`，沙箱命令可能換過連結。
- 暫存檔改名，沿用原權限。

`marketplace.json` 的檢查：`name`、`owner.name`、`plugins`（陣列）不正確時整份無效。**單一條目的錯誤只影響該條目**：`add` 仍成功，安裝時才回報；`plugin validate` 列為錯誤。同名條目取第一個。

指定 `marketplace.json` 路徑時，該檔必須在 `.claude-plugin/` 內，否則 exit 1 並說明；CC 會接受，但外掛裝不起來。

### 3.5 來源檢查點

```rust
/// A 階段一律放行。`source` 為 None 表示無法得知來源。
pub fn check_source(settings: &Settings, action: Action, source: Option<&Source>) -> Result<(), String>;
pub enum Action { Add, Install, Load }
```

| 呼叫處 | 時機 |
|---|---|
| `marketplace/add.rs` | 解析來源之後、**任何網路請求之前** |
| `install/from_marketplace.rs` | 找到條目之後、複製之前 |
| `session_plugins.rs` `load_from_registry` 迴圈開頭 | 每個啟用的外掛都呼叫，包含沒有 `marketplace` 的（傳 `None`）；`Err` → 略過並警告 |

`-p`、互動與遠端控制都經過 `load_from_registry`，不要在三個入口各寫一次。設定取自 `agent.settings`。

一律放行的函式漏掉呼叫時，測試看不出來。因此每次判定寫一行 debug log（`debug::log("plugins", …)`，內容為動作、來源與結論），測試檢查這一行；NFR-164-05 本來就需要這份紀錄。

### 3.6 `pluginRedirects`

A 階段不改。現行程式以裸名比對，建立的目標紀錄沒有安裝路徑，**原外掛被停用，目標卻不會載入**。若現在讓 `good@aa` 也能比對，會讓更多可用的外掛失效。

B 階段的規則：

- 鍵與目標都必須是 `外掛@marketplace`；裸名忽略並警告（CC 相同）。
- 目標的 marketplace 必須由 managed 設定宣告，因此依賴 SA-164。
- 先安裝目標並繼承 `enabled` 與 `options`；**成功後才**移除原紀錄。失敗時原外掛照常使用，並警告。
- 現有的裸名行為要不要保留，由 pm 決定（第 7 節第 2 點）。

### 3.7 讀取範圍

`store::load()` 逐一讀取 `candidate_settings_paths()`，不使用合併後的 `Settings`，因為合併後分不出來自哪一層。

- 採用 `user` 與 `custom` 層。同名時取較高層的**整個項目**，不可逐鍵合併，否則會拼出不存在的來源。
- `project`、`local` 層若有 `extraKnownMarketplaces`，路徑放進 `ignored`。與使用者層是同一個檔案時不算（在家目錄執行時，`.claude/settings.json` 就是使用者設定）。
- 警告由 `add`、`list`、`remove` 與從 marketplace 安裝的 `install` 印一次。會話啟動不讀註冊，也不警告。
- `add` 只寫 `~/.ommd/settings.json`。`remove` 的對象定義在其他檔案時 → exit 1，指出檔案，不修改它。

## 4. 三張 PR

共同前置：SA-063、D-312、SA-384 PR-A 都合入（都改 `state.rs`、`install.rs` 或 `loading.rs`）。

| PR | commit | 內容 |
|---|---|---|
| 083a | 1 | `Origin`、`id`、`data_id`、`find_plugin`；`load_installed_plugin` 拆參數。可觀察行為不變 |
| | 2 | `config/src/marketplace.rs`、`user_file.rs`、`store.rs`、`manifest.rs`；`marketplace add`（本機）、`list`；移除 `search`、`info`；`validate` 共用解析 |
| | 3 | `install/from_marketplace.rs`、`copy_tree.rs`、`check_source` 三個呼叫處；刪除 `known_marketplace.rs` |
| | 4 | 測試、`docs/usage.md` |
| 083b | 1 | `marketplace remove`；`uninstall.rs` 的移除邏輯抽成 `pub(super) fn remove_entries(reg, ids)` |
| | 2 | `.orphaned` 標記與清理、測試、說明 |
| 083c | 1 | `clone(url, reference, dest)` 加分支參數；`marketplace/git.rs` 取得、檢查與換入 |
| | 2 | `github`、`git` 來源的 `add`、`install`、`remove` |
| | 3 | 測試、說明 |

呼叫處：

| 新函式 | 從哪裡呼叫 |
|---|---|
| `marketplace::add::run`、`list::run`、`remove::run` | `commands/plugin/marketplace.rs` `run`。`mod.rs` 在 `Update` 旁分派：載入設定之後（`check_source` 需要）、`build_plugin_agent` 之前，不啟動 MCP |
| `from_marketplace::fetch(name, market, force)` | `install.rs` `run` 中「純外掛名稱」的 `else` 分支，取代 `is_plugin_in_marketplace` 與只登記名稱的行為 |
| `copy_tree::copy` | `from_marketplace::fetch` |
| `sweep_cache` | `install.rs`、`uninstall.rs`、`marketplace.rs` 的 `run` 結尾 |

`install::run` 已有 98 行，上限 100，新邏輯全部放在 `from_marketplace.rs`。

**`remove` 的順序：** 先更新登錄檔，再刪資料目錄，再移除設定中的註冊，最後刪 clone 與 `marketplaces.json` 的項目。中途失敗時 marketplace 仍在註冊中，重新執行即可完成。只刪 `~/.ommd/plugins/marketplaces/<名稱>`；本機來源的目錄一律不碰。

**重新 `add` 同一個 git 來源** → 重新 clone 並換入。A 階段沒有 `marketplace update`，這是唯一不必先移除外掛就能更新的方法。

**改指向新來源時**，已安裝的外掛留在原來源，輸出列出它們並提示以 `plugin install <外掛>@<名稱> --force` 改用新來源。CC 的本機 marketplace 會立即切換；這裡不自動切換，因為 hook 與 MCP 會在使用者沒有看到告知的情況下換掉。

git 來源（083c）：

- `owner/repo`、`@ref`、`#ref` → `Github`；`user@host:path`、以 `.git` 結尾的 `http(s)://`、`https://github.com/<owner>/<repo>` → `Git`。其他 `http(s)` 網址 → exit 1，說明支援格式。
- `http(s)` 網址含帳號或密碼 → 在請求前拒絕，訊息不顯示原字串（與 `git_source.rs` 相同）。CC 會把它明文寫入設定。
- `ref`、主機與使用者名稱不得以 `-` 開頭；clone 用 `--branch=<ref>` 與 `--`，避免被當成 git 或 ssh 的選項。
- `marketplace.json` 與條目的 `source` 解析連結後都必須在 clone 內。

## 5. 安全條文對照

| 條文 | 負責的程式 | 測試 |
|---|---|---|
| 失敗不留下設定或目錄（FR-10） | `add.rs`：驗證全部通過才寫入；clone 在暫存目錄 | T5 |
| 不寫 `~/.claude/settings.json`（FR-10） | `user_file.rs` 只寫 `~/.ommd/settings.json` | T1 |
| 不刪使用者的 marketplace 目錄（FR-12） | `remove.rs` 只刪自己的目錄 | T9 |
| `source` 以 `./` 開頭、不含 `..`、目錄存在（FR-13） | `manifest.rs` 的條目檢查 | T4 |
| git 的 `source` 不得離開 clone（FR-13） | `marketplace/git.rs` | T12 |
| 找不到時不寫登錄檔（FR-15） | `from_marketplace.rs` 在寫入前結束 | T3 |
| 不執行內容中的命令（NFR-05） | `add`、`list` 只解析 JSON；安裝命令只由 `Fetched::install` 執行 | T7 |
| 請求前拒絕錯誤格式、不顯示密碼（NFR-06） | `Source` 解析與 `shown` | T13 |
| 名稱不得影響路徑 | `valid_name` 先於任何 `join` | T4、T5 |

## 6. 測試

`cli/tests/it/sa083_marketplace_{local,remove,git}.rs`。沿用 `d263_plugin_placeholders/harness.rs`；git 以 `sa134_plugin_install_git.rs` 的本機 repo 提供。載入結果看送往 stub 端點的請求，不看安裝輸出。

| # | PR | 測試 | 對照（只差一個條件） |
|---|---|---|---|
| T1 | a | `add` 目錄與檔案路徑 → 設定有該項、其他鍵的值不變、`~/.claude/settings.json` 逐位元組不變；重複 `add` 為 exit 0 | — |
| T2 | a | `install good@mk` → `list` 有名稱、版本、`mk`；新會話的請求含技能；hook 收到的資料目錄結尾是 `good-mk` | 直接安裝同一目錄 → 結尾是 `good` |
| T3 | a | `nope@mk`、`good@nomk`、`nope` → exit 1、三種訊息、登錄檔不變 | `good@mk` → 登錄檔改變 |
| T4 | a | 條目 `./gone`、`../outside`、`./p/../p/good`、npm、名稱 `../x` → `add` 成功，安裝該條目 exit 1 | 同一份清單的 `good` 可安裝 |
| T5 | a | AC-063-09 的各種 `add` 失敗 → 設定檔不變、沒有新目錄 | — |
| T6 | a | 先加 `zz` 再加 `aa`，`install good` → `good@zz` | 相反順序 → `good@aa` |
| T7 | a | 外掛含 `install` 命令：`add`、`list` 後標記檔不存在 | `install` 後存在 |
| T8 | a | 舊登錄檔（直接安裝、只有名稱的佔位紀錄）：升級後照常載入；佔位紀錄可由 `install good@mk` 取代並保留 `options`；其他來源的同名外掛 → exit 1 | — |
| T8b | a | 條目名稱 `good`、清單名稱 `inner` → 技能為 `inner:hello`；`disable good` 有效 | — |
| T8c | a | 沒有 `plugin.json`、條目宣告 `skills` → 技能載入；使用者目錄沒有新檔案 | — |
| T8d | a | 設定為 `{ bad`、`[]`、`{"extraKnownMarketplaces":5}` → exit 1、逐位元組不變；設定是連結 → 連結保留 | 合法設定 → 寫入 |
| T8e | a | 專案設定有 `extraKnownMarketplaces` → `list` 不列出、警告一次；在家目錄執行 → 沒有警告 | 同內容放使用者設定 → 列出 |
| T8f | a | debug log 有 `add`、`install`、`load` 各一行；`load` 在 `-p` 與互動模式各測一次 | — |
| T9 | b | `remove mk` → 列出 `good`、新會話沒有該技能、使用者目錄逐檔不變；`remove zz` → exit 1 | — |
| T10 | b | `good@mk` 與直接安裝的 `good-mk` 並存，移除 `mk` → `good-mk` 的資料仍在 | 沒有 `good-mk` → 資料目錄已刪 |
| T11 | b | 移除後複本仍在且有 `.orphaned`；標記改為 8 天前再執行命令 → 已刪 | 仍被引用 → 保留 |
| T12 | c | clone 內 `source` 連到外面 → 拒絕；外掛內連到外面的檔案沒有進複本，內容也不在請求中 | 連到外掛內的檔案 → 有 |
| T13 | c | `http://u:SECRET@…` → exit 1，stdout、stderr、設定檔都沒有 `SECRET`，伺服器沒有收到請求 | 去掉帳密 → 收到請求 |
| T14 | c | `#dev` 取得該分支；repo 移走後新會話仍載入 | — |
| T15 | c | 手動改設定中的網址 → 安裝 exit 1，提示重新 `add` | 沒有改 → 可安裝 |
| T16 | c | `ref` 為 `--upload-pack=<腳本>` → exit 1，腳本沒有執行 | — |

要改的既有測試：`d093_plugin_install_marketplace_found`、`sa130_plugin_install_json`、`d329_damaged_registry`、`d266_plugin_output`。它們把 `name@任意名稱` 當成安裝成功，這正是 FR-063-15 要改的行為。

建議另跑：`d263_*`、`d092_session_plugins`、`d312_*`、`sa063_*`、`sa134_*`、`sa348_*`、`sa383_*`、`d267_plugin_validate`。

## 7. 需要決定

1. **AC-063-10 的「不註冊」**（請轉 pm）：預設解讀為「不登記該外掛」。CC 遇到錯誤的條目仍會加入 marketplace；若整個拒絕，一個 `npm` 條目就會讓使用者無法使用其他外掛。
2. **`pluginRedirects` 的現行缺陷**（請轉 pm）：SA-273 已標 Done，但原外掛會被停用，目標卻沒有安裝路徑，不會載入。這是讀程式的結論，沒有執行。建議另立缺陷：目標還不能載入時不要停用原外掛。
3. **改指向新來源時不自動切換已安裝的外掛**（請轉 pm）：與 CC 不同，理由見第 4 節。
4. **拒絕含帳密的網址**（請轉 pm）：與 CC 不同，與 REQ-125 相同。
5. **讀取 `~/.claude/settings.json` 的註冊**：預設讀取，不寫入。
6. **沒有 `plugin.json` 的本機外掛改用複本**：與 CC 的原地載入不同，修改後要重新安裝。預設接受；要原地載入，得讓清單的所有讀取處都接受外部清單。

## 8. 會改變的既有行為

- `install name@任意名稱` 由「登記名稱、exit 0」改為找不到時 exit 1。
- `marketplace search`、`info` 移除。
- `plugin validate` 會檢查 `marketplace.json` 的欄位，原本只檢查語法。
- `add` 寫入後，設定檔的鍵會依字母排序，與 ommd 其他寫入設定的命令相同。

## 9. 排除的方案

| 方案 | 理由 |
|---|---|
| 把 marketplace 編進 `source` 字串 | 本機路徑也可能長得一樣，無法可靠分辨 |
| 把 `name` 存成 `good@mk` | 技能前綴、SA-384 的告知與 D-312 的查找都以 `name` 比對，會全部改變 |
| 開啟 `serde_json` 的 `preserve_order` | 影響整個 workspace，包含送往模型的請求與快取 |
| 載入時才由 marketplace 解析路徑 | 來源改變時，會執行沒有告知過的 hook；會話啟動也多讀檔案 |
| 註冊另存一檔，不寫設定 | FR-063-10 指定寫入 `extraKnownMarketplaces` |
