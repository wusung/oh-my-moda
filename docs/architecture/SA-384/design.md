# SA-384 載入外掛附的 MCP 伺服器：實作設計

- 需求：REQ-333 第 1 批，FR-333-03～11、16、17；AC-333-03～09、12～14（代理的檢查屬 SA-386，命令屬 SA-385）。
- **拆成兩張 PR**：PR-A 載入、執行與首次告知（4 個 commit），PR-B 管理命令、驗證與安裝時告知（3 個 commit）。PR-A 可以單獨出版：安裝時還沒有告知，但第一次啟動伺服器之前一定會告知。
- 路徑以 `oh-my-moda/crates/` 為基準；`agent/`、`cli/`、`config/`、`hooks/`、`mcp/` 為 `oh-my-moda-*` 的簡寫。行號取自 main `e3add248d`。
- 前置都在 main：SA-383（`e34336728`，`agent/src/plugin/unsupported.rs`）、D-092（`ab85bca07`，`cli/src/session_plugins.rs`）、D-151（`9a7ccff7f`，`config/src/mcp_expand.rs`）。

## 1. 現況與關鍵限制

1. **MCP 設定比外掛早決定。** `cli/src/app.rs:405` 就算出 `McpConfig`，外掛之後才載入到 `Agent`。
2. **三個入口共用 `cli/src/tools.rs:40` `register_mcp_tools`**：`-p`（`commands/default.rs:231`）、互動（`interactive.rs:125`）、外掛子命令（`commands/plugin/mod.rs:50`）。合併放在這裡，三個入口都不會漏。
3. **互動模式的順序相反**：先登記 MCP（125），才載入外掛（129、132）。必須把 125 移到 132 之後，否則互動模式永遠沒有外掛伺服器，而 `-p` 的測試照樣通過。
4. **`default.rs::run` 與 `interactive_loop` 在行數基準內（215、197 行），一行都不能增加。** 本設計對這兩個函式只搬移或改寫既有的行。
5. **遮蔽器會改寫工具結果。** 每個展開過的變數值都進 `Redactor`（`config/src/mcp_expand.rs:86`），`mcp/src/client.rs:129` 再把工具結果中的值換回 `${VAR}`。若 `CLAUDE_PROJECT_DIR` 也進去，伺服器回傳的專案檔案路徑會全部變成 `${CLAUDE_PROJECT_DIR}/…`，模型無法使用。三個 `CLAUDE_` 變數必須排除。
6. `ommd mcp list`、`mcp get` 的健康檢查會真的啟動伺服器，所以也受「先告知、後執行」限制。

## 2. CC 2.1.357 實測

REQ-333 引用的探針輸出已不在磁碟，這裡重測邊界。`probe.py`、`run.sh` 在 bwrap 內斷網執行，44 個情境，43 個輸出在 `cc-2.1.357/`；`env-api-key` 的輸出檔因檔名符合憑證檔規則而沒有提交，可執行 `run.sh <claude> <輸出目錄> env-api-key` 重現。

| 條件 | 結果 | 輸出檔 |
|---|---|---|
| 代換後的值又含 `${CLAUDE_PLUGIN_ROOT}` | 不再展開 | `basic` |
| 外掛的 `env` 自己設定 `CLAUDE_PLUGIN_ROOT` | 行程收到外掛設定的值；代換仍用真正的目錄 | `env-override` |
| 伺服器第一次啟動 | 資料目錄已建立 | `basic` |
| `command` 為 `./go.sh` | 以會話目錄解析；**會話目錄有同名檔就會執行** | `rel-in-plugin`、`rel-in-session` |
| 陣列中同名 | 後面的優先；都優先於 `.mcp.json` | `array-order` |
| manifest 路徑不存在、不是 JSON、是 `.mcpb` | 略過該來源，其他照常 | `path-missing`、`path-bad-json`、`mcpb-missing` |
| manifest 路徑沒有 `./`、含 `..`、型別錯誤 | 整個外掛不載入 | `path-no-dot`、`path-outside`、`type-number`、`array-mixed-bad` |
| manifest 行內（含陣列中的物件）某個伺服器無效 | 整個外掛不載入，技能也沒有 | `bad-entries-manifest`、`inline-no-command`、`inline-unknown-type`、`inline-array-bad` |
| `.mcp.json`，或 manifest 以路徑指向的檔案，某個伺服器無效 | 只略過該項 | `bad-entries`、`path-bad-entries` |
| manifest 路徑是指向外部的符號連結 | 載入（FR-333-04 較嚴，照 FR） | `path-symlink-outside` |
| `.mcp.json` 本身是指向外部的符號連結 | 載入 | `default-symlink-outside` |
| 與其他來源的命令、參數相同，`env` 不同 | 只啟動其他來源的 | `dup-user`、`dup-user-env-differs` |
| 外掛之間（或同一外掛內）命令、參數相同 | `env` 也相同才算重複 | `dup-env-differs`、`two-plugins-same`、`two-plugins-env-differs` |
| 其他來源的那一個被停用 | 外掛的照常啟動 | `dup-user-disabled` |
| 遠端網址相同、標頭不同 | 算重複 | `dup-url`、`dup-url-headers-differ` |
| `disabledMcpServers` | 只看使用者狀態檔的 `projects.<目錄>`，設定檔的無效；**對所有來源有效** | `disabled-state`、`disabled-settings`、`disabled-user-server` |
| 6 秒才啟動的伺服器 | `-p` 不等它 | `slow` |
| `--permission-prompt-tool` 指向外掛的工具 | 可用 | `prompt-tool` |
| `mcp list` | 啟動外掛伺服器並顯示連線狀態 | `manage` |
| `mcp remove plugin:demo:s1` | exit 1 | `manage` |

## 3. PR-A：載入、執行與首次告知

### Commit A1：解析外掛的 MCP 設定

新檔 `agent/src/plugin/mcp.rs`（約 200 行；測試放 `plugin/mcp/tests.rs`），在 `plugin.rs:44` 的模組清單加 `pub mod mcp;`。寫法仿 `plugin/hooks/load.rs`：只解析，不啟動、不建立目錄。

```rust
pub struct PluginServer { pub key: String, pub entry: McpServerEntry, pub source: String }
/// `unsupported`：設定本身有效，但 ommd 還不支援（.mcpb、.dxt、${user_config.*}）。
pub struct Problem { pub file: String, pub server: Option<String>, pub reason: String, pub unsupported: bool }
pub struct Loaded { pub servers: Vec<PluginServer>, pub problems: Vec<Problem> }
pub fn load(root: &Path) -> Result<Loaded, Problem>;          // Err＝整個外掛不載入（含 M7b：行內伺服器無效）
pub(super) fn present(root: &Path) -> bool;                    // .mcp.json 存在或 manifest 有 mcpServers 鍵；內容損壞也算
```

`load` 的規則：

1. 先讀 `.mcp.json`，再依序讀 manifest 的 `mcpServers`（`layout::manifests(root).find_map`，與 hook 相同）。同名時後讀的取代先讀的。
2. 檔案內容有 `mcpServers` 鍵就取它，否則整個物件就是伺服器表。
3. manifest 的值：字串、物件，或兩者的陣列；其他型別回 `Err`。
4. 字串先看副檔名：`.mcpb`、`.dxt` 記為 `unsupported`。其餘須以 `./` 開頭且沒有 `..`，否則回 `Err`；檔案不存在時略過；`canonicalize` 後不在外掛內回 `Err`。不要用 `hooks::manifest_file`：它分不出「不存在」與「在外面」。
5. 每個伺服器：無法轉成 `McpServerEntry`、沒有 `command` 也沒有 `url`、類型為 `McpTransport::Unsupported`，都算無效。處理方式看它寫在哪裡（M7、M7b）：
   - 在 `.mcp.json` 或 manifest 以路徑指向的檔案：記為 `Problem`，只略過該項。
   - **在 manifest 行內（包含陣列中的物件）：回 `Err`，整個外掛（含技能）不載入。** `Problem.file` 為 manifest 路徑，`server` 為伺服器名稱。
   - 任一欄位含 `${user_config.` 不算無效：不論寫在哪裡都記為 `unsupported` 並略過該項（與 hook 相同，REQ-334 才支援）。
6. `reason` 只寫位置與型別，不寫 `env`、`headers`、`args` 的內容。

接上既有程式：

| 位置 | 改動 |
|---|---|
| `plugin/loading.rs:41` | 之後呼叫 `mcp::load(&root)`；`Err` 轉成與 `fatal_hook_message` 相同格式的錯誤。`LoadablePlugin` 加 `mcp: mcp::Loaded` |
| `plugin/loading.rs:149` | 問題加進 `warnings`，由既有的 `print_once` 印到 stderr：`plugin "demo": .mcp.json：伺服器 'x'：<原因>，沒有啟動` |
| `plugin/loading.rs:151` | 同名外掛已載入時，後者的伺服器略過並警告（與 hook 相同） |
| `plugin/loading.rs:169` | `LoadedPluginSet` 加 `mcp: Vec<PluginServer>`、`registered: Option<String>`（已安裝者的登記名稱）；`plugin.rs:72` 的 `Clone` 一併加 |
| `plugin.rs:337` `discover_any` | `check_hooks` 為真時也檢查 `mcp::load`，讓 `plugin install` 拒絕 M8 的外掛 |
| `plugin/unsupported.rs:30` `present` | 加上 `mcp::present(root)` |

`counts` 的 `MCP servers` 在這個 commit 保留：伺服器還不會啟動，警告仍然正確。

### Commit A2：展開與比對

新檔 `config/src/mcp/plugin.rs`（約 110 行），`config/src/mcp.rs` 加 `mod plugin; pub use plugin::PluginDirs;`。

```rust
pub struct PluginDirs { pub plugin: String, pub root: String, pub data: String, pub project: String }
impl McpServer {
    /// 回傳 (`plugin:<外掛>:<鍵>`, 伺服器)。
    pub fn from_plugin(key: &str, entry: McpServerEntry, dirs: &PluginDirs, origin: &str) -> (String, McpServer);
    pub fn plugin(&self) -> Option<&str>;                 // 新欄位 plugin: Option<String>
    pub fn duplicates(&self, earlier: &McpServer) -> bool;
    pub fn credential_names(&self) -> Vec<String>;        // stdio 欄位引用的憑證類變數，取自 RawServer::references
}
```

- `PluginVars` 實作 `VarSource`：三個 `CLAUDE_` 名稱回外掛的值，其餘交給 `server_vars()`。展開只掃描一次，代換進去的值不會再展開。
- `VarSource` 加 `fn is_public(&self, _name: &str) -> bool { false }`；`PluginVars` 對三個名稱回 `true`。`expand_noting`（`mcp_expand.rs:86`）只在不是 public 時呼叫 `redactor.add`。
- `ExpandedServer` 加 `pub(crate) fn default_env(&mut self, name: &str, value: &str)`，用 `entry().or_insert`：外掛自己的 `env` 優先。`from_plugin` 對 stdio 伺服器補三個變數。`mcp/src/connection.rs` 不用改：它先移除金鑰，再套用 `expanded.env()`。
- `duplicates`：stdio 比 `command_line()`；`earlier.plugin().is_some()` 時再比設定中的 `env`（只看 `entry.env` 的鍵，不含自動補的三個）。遠端比正規化網址，不看標頭。
- `config/src/denied_mcp/url_match.rs` 加 `pub(crate) fn same_url(a, b) -> bool`：兩邊 `UrlParts::parse` 後比協定、主機、連接埠、路徑（沒有路徑等於 `/`）、查詢；不做 `*` 比對。`mod url_match` 改 `pub(crate)`。

這個 commit 只動 config crate，由單元測試驗證；呼叫端是 A3 的 `rows`。

### Commit A3：合併、告知、啟動

新檔 `cli/src/plugin_mcp.rs`（約 190 行；告知文字另放 `plugin_mcp/notice.rs`），在 `cli/src/main.rs` 依字母序加 `mod plugin_mcp;`（197 行，上限 200）。

```rust
pub(crate) enum Status { Start, Denied, Disabled, Duplicate(String), Unavailable(String) }
pub(crate) struct Row { pub name: String, pub plugin: String, pub registered: Option<String>, pub server: McpServer, pub status: Status }

/// 判定每個外掛伺服器能不能啟動；不建立目錄、不啟動。會話與 `mcp list` 共用。
pub(crate) fn rows(plugins: &[PluginMcp], others: &McpConfig, denied: &DeniedMcpServers, disabled: &BTreeSet<String>) -> Vec<Row>;
/// 併入會話；由 `register_mcp_tools` 呼叫。
pub(crate) fn join(agent: &Agent, strict: bool, config: &mut McpConfig, refusals: &mut McpRefusals);
```

`agent/src/plugin/mcp.rs` 補 `pub struct PluginMcp { plugin, registered, root, data_dir, servers }` 與 `impl Agent { pub fn plugin_mcp(&self) -> Vec<PluginMcp> }`（仿 `plugin.rs:118` `plugin_hooks`）。

`rows` 依外掛載入順序逐一判定，先符合的為準：

1. 根目錄或資料目錄不是 UTF-8，或 stdio 伺服器沒有家目錄 → `Unavailable`
2. `denied.hide_and_log(name, expanded)` → `Denied`（黑名單與白名單都在內）
3. 在停用清單 → `Disabled`
4. 與 `others` 或前面狀態為 `Start` 的列重複 → `Duplicate(對方名稱)`
5. 其餘 `Start`

`cli/src/commands/mcp/config/local_store.rs` 加 `pub fn disabled_servers(cwd: &Path) -> BTreeSet<String>`，讀 `~/.ommd.json` 的 `projects.<cwd>.disabledMcpServers`；讀不到時為空（讀 local 範圍時已回報錯誤）。

專案目錄用 `Roots::current(&cwd, None).start`，與 hook 的 `CLAUDE_PROJECT_DIR` 相同。

`join` 的步驟，**順序不可調換**：

1. 從 `config` 移除停用清單中的伺服器，記入 `refusals`（`Disabled`）。所有來源都適用。
2. `strict`、`agent.bare` 或 `agent.plugin_mcp()` 為空 → 返回。
3. `DeniedMcpServers::load()` 失敗或 `broken_files()` 非空 → 返回。警告已由 `resolve_mcp_config` 印過。
4. `rows(...)`。`Denied`、`Disabled` 記入 `refusals`；`Duplicate` 寫 debug log；`Unavailable` 印一行警告。
5. **告知**：已安裝、`mcp_notified` 為空、至少有一個 `Start` 的外掛，在 stderr 列出伺服器並寫回登錄檔。寫回失敗不影響會話，下次再告知。
6. 為 stdio 伺服器建立資料目錄（0700）；失敗則警告並略過該伺服器。
7. 加進 `config`。

告知文字，顯示設定原文（`without_defaults`）並經 `printable`：

```
Warning: 外掛 'demo' 附有 MCP 伺服器，ommd 現在會啟動它們。停用：ommd plugin disable demo
  s1：以使用者權限執行 python3 ${CLAUDE_PLUGIN_ROOT}/srv.py（會取得環境變數 GITHUB_TOKEN）
  s2：連線到 https://mcp.example.com/mcp
```

其他改動：

| 位置 | 改動 |
|---|---|
| `cli/src/tools.rs:51` | `config`、`refusals` 各複製一份 → `plugin_mcp::join(agent, strict_mcp_config, &mut config, &mut refusals)` → 既有的 `join_mcp_servers` → 檢查 prompt tool → `McpSession::new(…, refusals)`。外掛須在 `join_mcp_servers` 之前，代理才能引用 `plugin:demo:s1` |
| `cli/src/interactive.rs:125` | 整行移到 132 之後、134 之前。淨增 0 行 |
| `cli/src/commands/default/print_prompts.rs:12` | 移除 `mcp_config` 參數與檢查；檢查（同一段訊息、exit 1）移到 `tools.rs` 的私有函式，條件為 `StartMode::Foreground { permission_tool: Some(_) }`。`default.rs:179` 同一行改呼叫 |
| `agent/src/plugin/unsupported.rs:16` | 刪除 `MCP servers` 一列；`keyed` 仍供 LSP 使用 |
| `agent/src/tool/mcp/mod.rs:123` | 訊息改為 `is disabled (disabledMcpServers or disabledMcpjsonServers)`，保留 `d080_mcp_refusals.rs:251` 檢查的兩段文字 |
| `cli/src/commands/plugin/state.rs:25` | `InstalledPlugin` 加 `mcp_notified: Option<bool>`，屬性與 `hooks_notified` 相同；建構處 `state.rs:53`、`install.rs:215` 與兩個測試檔填 `None` |
| `cli/src/commands/plugin/update/git.rs:58` | 加 `entry.mcp_notified = None;`：更新可能換掉伺服器，下次啟動重新告知 |
| `cli/src/commands/plugin/hook_notice.rs:87` | `mark_notified(names, field: &str)`；`session_plugins.rs:54` 傳 `"hooks_notified"` |
| `hooks/src/hook/plugin.rs:63` | `create_data_dir` 改 `pub`，由 `hooks/src/lib.rs` 匯出，不另寫一份 |

### Commit A4：端到端測試

見第 6 節 T1～T16。A1～A3 各自帶單元測試；A3 同時修改因行為改變而失敗的既有測試（第 7 節）。

## 4. PR-B：管理、驗證、安裝時告知

### Commit B1：`mcp list`、`mcp get`、`mcp remove`、`/mcp`

- `cli/src/plugin_mcp.rs` 加 `pub(crate) fn installed(listing: &Listing) -> Vec<Row>`：讀登錄檔中啟用且有路徑的外掛，以 `discover_loadable` 取得伺服器，再呼叫同一個 `rows`。載入失敗的外掛印一行警告。`others` 由 `listing.servers` 中已核准者組成；清單的順序是 local 在前，同名用 `entry().or_insert`。
- `commands/mcp/health.rs:30`：把 36 行之後抽成 `check_server(name, &McpServer)`，`check` 改為呼叫它。
- `commands/mcp/list.rs`：既有清單之後列出外掛的伺服器，範圍欄為 `plugin`，下一行 `來源：外掛 'demo'`。`Start` 才做健康檢查，其他顯示 `未啟動：<原因>`。13 行的「尚未配置」要兩邊都空才印。設定檔損毀時比照既有列，不檢查。
- `commands/mcp/get.rs:13`：找不到時再找外掛列。
- **`list`、`get` 在健康檢查之前先呼叫 A3 的告知函式**（第 1 節第 6 點）。
- `commands/mcp/remove.rs:35`：三個範圍都沒有且名稱以 `plugin:` 開頭時，錯誤改為「由外掛 'demo' 提供；請執行 ommd plugin disable demo 或 ommd plugin uninstall demo」，exit 1。先查範圍再判斷，因為使用者可能真的有同名的伺服器。
- `agent/src/slash_commands/mcp.rs:12`：摘要後列出會話中的外掛伺服器與外掛名稱。`McpSession` 加 `pub fn plugin_servers(&self) -> Vec<(String, String)>`，以 `McpServer::plugin()` 篩選。

### Commit B2：`plugin validate`

- 新檔 `cli/src/commands/plugin/validate/mcp.rs`（仿 `validate/hooks.rs`）：`check_dir`、`check_file`，都呼叫 A1 的規則，不另寫一套。`unsupported` 的問題為警告，其餘與 `Err`（含 M7b）為錯誤 `Error: PLG_VALIDATE_MCP <檔案>：<項目>：<原因>`。
- 相對路徑的 `command`（含 `/` 但不是絕對路徑，也不以 `${` 開頭）→ 警告，建議改用 `${CLAUDE_PLUGIN_ROOT}/…`。
- 由 `validate.rs:22` 與 `:47` 呼叫；`:48` 的條件加上「有 MCP」。
- `Found N skill(s)` 改為列出數量不是 0 的種類，例如 `Found 1 skill(s), 2 MCP server(s)`；全部為 0 時維持 `Found 0 skill(s)`。只有技能的外掛輸出不變，`d131_plugin_entrypoints.rs:203`、`d267_plugin_init.rs:69` 不用改。

### Commit B3：安裝與更新時告知

- `plugin_mcp/notice.rs` 加 `announce(name, path)`，與首次告知共用同一組列。由 `install.rs:152` 與 `update.rs:39` `announce_hooks` 呼叫。
- 告知之後才標記：`install.rs:224` 旁與 `update/git.rs` 的 `mcp_notified` 改為 `Some(true)`。
- `--json`（`install.rs:17`）加三個欄位：`mcpServers` 為陣列 `[{"name","command"}]` 或 `[{"name","url"}]`，內容與告知相同；`agents`、`commands` 為數量，取自 `unsupported::counts`。stdout 仍是單一 JSON 物件。

## 5. 安全條文

| 條文 | 負責的程式 | 測試 |
|---|---|---|
| 不得先執行、後告知（OQ-1） | `join` 步驟 5 在 7 之前；`list`、`get` 在健康檢查前告知 | T10、T18 |
| 未信任的資料夾，互動模式不啟動（FR-10） | `workspace_trust::at_startup`（`main.rs:150`）早於一切載入 | T9 |
| 繼承的金鑰不傳給伺服器（FR-07、D-116） | `sensitive_tokio_command`（`mcp/src/connection.rs:70`），不改 | T4 |
| 遠端網址與標頭不展開憑證類變數（FR-06、REQ-299） | `Field::Remote`，`PluginVars` 沿用 | T5 |
| `args` 不經 shell（FR-06） | `cmd.args(...)`，不改 | T3 |
| 代換的值不再展開 | `expand_noting` 只掃描一次 | T3 |
| manifest 路徑不得離開外掛（FR-04） | A1 規則 4 | T2 |
| 黑名單、白名單、停用（FR-09） | `rows` 第 2、3 步，比對展開後的值 | T7 |
| 設定檔損毀時不啟動（D-179） | `join` 步驟 3；`list` 沿用 `broken_files` | T8 |
| `--strict-mcp-config`、`--bare`、`--safe-mode` | `join` 步驟 2；safe mode 不載入外掛 | T8 |
| 顯示時不洩漏展開後的值（FR-299-08） | 告知、`list`、`--json` 一律用 `entry()` 加 `without_defaults` | T10、T17 |
| 警告不含 `env`、`headers`、`args` | A1 規則 6 | T1 |
| 名稱移除控制字元（NFR-03） | 所有輸出經 `printable` | T17 |
| 資料目錄 0700，外掛之間不共用（FR-07） | `create_data_dir`、`data_id` | T4 |
| 結束後不留行程（NFR-01） | 共用 `child_registry`，不改 | T12 |

外掛可以在 `env` 寫 `${GITHUB_TOKEN}` 取得憑證，CC 也允許（情境 `env-api-key`，假金鑰原樣傳給伺服器），FR-333-06 照 REQ-299 展開。使用者在安裝或首次告知時會看到變數名稱，這是本設計加上的。

## 6. 測試清單

工具：`crates/oh-my-moda-cli/tests/it/sa393_agent_mcp.rs` 的 `Case`、`Server`、`alive`（已是 `pub(crate)`），`d217_support` 的 `Stub`、`Tui`，互動信任用 `d114_support::pty::Pty`（範本 `sa348_trust.rs`）。新檔 `sa384_plugin_mcp.rs`、`sa384_plugin_mcp_policy.rs`、`sa384_plugin_mcp_manage.rs`，在 `tests/it/main.rs` 依字母序登記。`Server::entry` 不記錄參數與工作目錄，T3、T4 另寫一個把 `"$@"`、`pwd`、`env` 寫檔的啟動腳本。

**兩個避免誤判的規則：**
- 「有沒有啟動」看 `pids` 檔，不看工具清單：`-p` 對外掛伺服器只等 2 秒，機器忙時工具會晚到。要檢查工具名稱時，讓模型第一輪先執行 `sleep 3`，看第二個請求。
- 每個「沒有啟動」都在同一個測試的表格裡放一列只差一個條件、會啟動的對照。

| # | AC | 內容 | 對照 |
|---|---|---|---|
| T1 | 03 | `.mcp.json` 有無外層、manifest 物件／路徑／陣列、同名取後者；`.mcp.json` 的無效項目略過；同一項目改寫在 manifest 行內 → 外掛的技能與有效伺服器都沒有載入（M7b）。兩者 stderr 都有檔案、名稱與原因，沒有假金鑰 | `.mcp.json` 與路徑指向的檔案中，同檔的有效項目啟動、技能照常 |
| T2 | 03 | 路徑為 `../x`、沒有 `./`、符號連結指到外面 → `--plugin-dir` exit 1、技能也沒有 | 符號連結指到外掛內 → 啟動 |
| T3 | 04 | 參數含空白、`;`、`$(id)` 原樣；值含 `${CLAUDE_PLUGIN_ROOT}` 不再展開；`${NOPE}` 保留 | — |
| T4 | 04 | 三個變數、工作目錄、資料目錄存在且為 0700；`OMMD_API_KEY=fake-key` 收不到 | 一般變數 `T_X` 收得到 |
| T5 | 04 | 遠端標頭的 `${ANTHROPIC_API_KEY}` 為空 | `${T_X}` 有值 |
| T6 | 03 | **工具結果含專案路徑時原樣送給模型**（第 1 節第 5 點） | 結果含一般變數的值時仍換回 `${T_X}` |
| T7 | 05、07 | 黑名單以完整名稱、以命令；白名單沒列；停用清單 → 不啟動。allow `mcp__plugin_demo_s1` 免核准；deny 時工具不列但仍啟動 | 黑名單寫 `s1` → 啟動；allow 寫 `mcp__s1__ping` → 仍須核准 |
| T8 | 07 | strict、bare、safe mode、managed 設定損毀 → 不啟動 | 不帶旗標、設定完好 → 啟動 |
| T9 | 08 | 互動、未信任，對話框開著 5 秒 → 不啟動；`-p` 未信任 → 啟動 | 信任後啟動 |
| T10 | OQ-1 | 登錄檔沒有 `mcp_notified` → 告知一次並寫回，第二次不顯示；**伺服器啟動時把登錄檔複製出來，裡面已是 `true`**（範本 `sa348_notice.rs` 的 E6） | strict 時不告知也不寫回 |
| T11 | 06 | 與使用者層相同 → 只啟動一個；兩個外掛相同 → 先載入的；網址只差大小寫 → 一個 | 參數不同 → 兩個；兩個外掛只有 `env` 不同 → 兩個；使用者層的被停用 → 外掛的啟動 |
| T12 | 14 | 一個伺服器 `STUB_LIST=hang` → 另一個的工具可用；結束後 `alive` 為假 | — |
| T13 | 03 | **互動模式**（`Tui`）：外掛伺服器啟動，工具送給模型 | 沒有外掛 → 沒有該工具 |
| T14 | FR-05 | hook matcher `mcp__plugin_demo_s1__ping` 觸發；代理 `tools` 寫同名可用 | matcher `mcp__s1__ping` 不觸發 |
| T15 | — | `--permission-prompt-tool mcp__plugin_demo_s1__approve` 可用 | `…_zz__approve` → exit 1 |
| T16 | — | 使用者層伺服器列在 `disabledMcpServers` → 不啟動 | 沒列的啟動 |
| T17 | 09 | `mcp list`、`get` 顯示 `plugin:demo:s1` 與來源，顯示 `${T_X}` 而非值；名稱含跳脫字元時已移除。`mcp remove` → exit 1，外掛檔、`~/.ommd.json`、`~/.claude.json`、`.mcp.json` 逐位元組不變 | 一般伺服器仍可移除 |
| T18 | OQ-1 | 未告知的外掛執行 `mcp list` → 告知在前，伺服器啟動時登錄檔已標記 | 已告知 → 不再顯示 |
| T19 | 12 | `.mcp.json` 無效項目、manifest 行內無效項目、`../x` → `plugin validate` exit 1 並指出檔案與項目；`.mcpb` → 警告、exit 0 | 有效外掛 → exit 0、`1 MCP server(s)` |
| T20 | 13 | 安裝輸出含名稱與命令；`--json` 為單一物件、有三個欄位；安裝後第一次會話不再告知 | 沒有 MCP 的外掛不輸出 MCP 告知 |

D-179 延後的 14ctl-srcg、14a-srcg 由 qa 在 PR-A 合入後重跑，對照須先啟動。

## 7. 會改變的既有行為

1. 已安裝的外掛開始啟動 MCP 伺服器（本任務的目的）。
2. 互動模式改為先載入外掛再登記 MCP；MCP 在背景連線，畫面順序不變。
3. `--permission-prompt-tool` 找不到伺服器的錯誤改在登記 MCP 時回報。訊息與結束碼相同；同時沒有設定模型時，會先看到模型的錯誤。
4. `~/.ommd.json` 的 `disabledMcpServers` 開始有效，包含非外掛的伺服器。ommd 沒有寫過這個鍵。
5. `.mcp.json` 內容損壞、沒有其他元件的外掛，從「找不到內容」變成可載入並顯示原因。
6. 要改的既有測試：`sa383_unsupported_components.rs:65`（安裝警告不再列 `MCP servers 1`）、`agent/src/plugin/unsupported/tests.rs` 中兩個計算 MCP 數量的測試（22、30 行）與 `warning_lists_each_kind_with_count`（改用 LSP）。只改預期值，不刪測試。`d179_broken_settings_mcp.rs:132` 的外掛案例目前沒有會啟動的對照（註解有說明），A3 起要補上：managed 設定為 `DENY_BAD` 時 `ok` 會啟動。

## 8. 排除的方案

| 方案 | 不採用的理由 |
|---|---|
| 在 `resolve_mcp_config` 讀登錄檔合併 | `--plugin-url` 還沒下載；同一外掛要解析兩次，同名規則也得寫兩套 |
| 外掛載入後另開一個 `McpSession` | 工具名稱衝突、prompt tool、子代理都只認一個會話 |
| 用 `McpConfig::from_str` 解析 | `.mcp.json` 一項無效就整份失敗，不符 M7；錯誤也不分位置 |
| 在 `connection.rs` 補三個環境變數 | 健康檢查與會話要各補一次，而且會蓋掉外掛自己的 `env` |
| `Scope` 加 `Plugin` | `Scope` 決定寫入哪個檔案，外掛沒有可寫的檔案 |
| 外掛伺服器比照 `--mcp-config` 等到逾時 | 違反 NFR-333-02；CC 也不等 |

## 9. 建議執行的既有測試

過濾字串已確認有測試（數字為測試函式數）：`sa383_`（8）、`d092_`（7）、`d101_print_plugins`（5）、`sa348_`（60）、`d151_mcp_env`（24）、`d179_broken`（11）、`sa124_denied`（4）、`sa316_`（16）、`sa359_mcp`（43）、`sa393_`（26）、`d080_mcp`（5）、`d053_mcp`（13）、`sa043_permission_prompts`（11）、`sa130_plugin`（2）、`d131_plugin`（6）、`d267_plugin`（16）；另跑 `python3 scripts/py/module_lint.py`。

## 10. 需要 lead 決定

沒有回覆就照預設。

1. **去重是否看 `env`**：FR-333-08 只寫命令與參數。預設照 CC：外掛之間 `env` 也要相同才算重複。需要 sa 補條文。
2. **manifest 行內某個伺服器無效**：已裁決（PM 2026-12-31），照 CC，整個外掛不載入（REQ-333 M7b）。見 A1 規則 5。
3. **相對路徑的 `command`**：CC 會執行會話目錄中的同名檔。預設照 CC，`plugin validate` 警告。若要因安全改為一律不啟動，是 CC 的例外，需要 pm 核准。
4. **`disabledMcpServers` 對所有來源生效**：FR-333-09 要求「與其他來源相同的判定」，但 ommd 目前完全沒有這個鍵。預設一起做，約 15 行。
5. **告知中列出憑證類變數名稱**：REQ 沒有要求。預設列出。
6. **`--json` 的格式**：REQ 只寫欄位名稱。預設如 B3。

已知限制：`remote-control` 會話目前沒有任何 MCP 伺服器，外掛的也不會啟動；本機路徑安裝的外掛，之後自行改檔不會重新告知（hook 也是如此）。
