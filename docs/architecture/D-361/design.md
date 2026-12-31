# D-361：登入資料改存 `~/.ommd/auth/`

- 日期：2026-12-31　作者：architect　依據：backlog D-361、REQ-221 FR-221-09、REQ-073 FR-073-18
- 更新：2027-01-01，對照 D-375 分支 `2b3756fec`、#1097 分支 `6b1f1fa3a`、SA-366 第 3b 批分支 `11fbb3778`。
- 基準：D-375 與 PR #1097 都合入後的狀態。`git merge-tree` 顯示兩者可乾淨合併。`auth/store.rs`、`config/src/credentials.rs` 的行號以 D-375 分支為準，其餘以 #1097 分支為準。
- 狀態：設計。**沒有編譯，也沒有執行 `cargo test`。** 沙箱行為以已部署的 ommd `0.0.0-main.g9e9f5210c` 實測（隔離 HOME、假金鑰、本機 stub）。

## 1. 結論

1. 三個檔搬進 `~/.ommd/auth/`：`credentials.json`、`token.json`、`mcp-credentials.json`。沙箱隱藏整個目錄，並在每個命令啟動前建立它。
2. **只在登入與登出時搬移，啟動時不搬。** 實測：舊版 ommd 的沙箱不認得 `auth/`，檔案搬過去之後，舊版新開的沙箱命令**直接讀得到金鑰**。搬移愈早，與舊版並用的使用者暴露愈久。
3. 讀取順序：新位置存在就只用新位置，否則用舊位置。兩邊不合併。
4. 登出時清除新舊兩個位置的金鑰。舊檔原地清空、不刪除。
5. 分兩張 PR：PR 1 為 `credentials.json`（即 D-361 的三種情況），PR 2 為另外兩個檔。
6. **D-375、#1097 合入後，PR 1 可以直接派工**，動工前依 §5 的清單核對。

## 2. 現況

| 檔案 | 寫入方式 | 位置 |
|---|---|---|
| `~/.ommd/.credentials.json` | 已存在：原地寫入（D-375）。**不存在：同目錄暫存檔 `.tmp??????` 後改名** | `agent/src/auth/store.rs:120` `save` |
| `~/.ommd/token.json` | 原地覆寫；登出時刪除 | `cli/src/commands/setup_token.rs` `save_credential`、`:164` `remove_setup_token_file` |
| `~/.claude/mcp-credentials.json` | 原地覆寫 | `cli/src/commands/mcp/config.rs:295` `credentials_path`、`save_credentials` |
| `~/.config/ommd/remote-authorized-keys` | ommd 只讀，由使用者編輯 | `cli/src/remote_control.rs:49` |
| `~/.ommd/chatgpt/accounts.json` | 目錄內改名，整個目錄已隱藏 | `agent/src/auth/chatgpt/accounts.rs` |

- 讀取：`config/src/credentials.rs:75` `readable_store_path`、`:99` `store_key`（每次請求重讀）、`:193` `setup_token_path`。
- 開啟憑證庫：`AuthManager::new`（`agent/src/auth/mod.rs:29`）。它會建立目錄並搬移 `~/.moda/auth.json`。呼叫處六個：`auth/login.rs:97`、`auth/logout.rs:19`、`auth/status.rs:24`、`interactive/status_view.rs:115`、`slash_commands/login.rs:41`、`slash_commands/logout.rs:10`，加上 `device_code_flow.rs:223`（SA-258 PR-A 會移除）。
- 沙箱：清單 `agent/src/tool/sandbox/credentials.rs:24`；`:42` `create_hidden_dirs` 由 `bwrap.rs` `prepare` 在計算掛載前呼叫，目前只建立 `chatgpt/`。
- **「讀取 → 修改 → 寫回」沒有鎖：** `JsonCredentialStore` 開啟時讀入，之後整份寫回，期間其他行程的寫入會遺失。D-375 的檔案鎖只涵蓋寫入那一刻，沒有解決這一點。

### D-375 與 #1097 已處理的部分

| 情況 | D-375 後 | 由誰處理 |
|---|---|---|
| 執行中重新登入，檔案已存在 | 已修：原地寫入，隱藏仍有效 | D-375 |
| 執行中登出 | 已修：`remove_all` 原地寫回空清單，不刪檔 | D-375 |
| **執行中首次登入** | 仍讀得到：檔案不存在時，`save` 走暫存檔＋改名 | 本設計 PR 1 |
| **首次登入中斷留下的 `.tmp??????`** | 仍讀得到 | 本設計 PR 1 |
| **檔案被刪除後再登入** | 仍讀得到。ommd 自己不刪這個檔，只有手動刪除才會發生 | 本設計 PR 1 |
| `token.json`、`mcp-credentials.json` 首次寫入、刪除後重建 | 仍讀得到；D-375 沒有改這兩處。登出會刪除 `token.json`，所以「登出再執行 setup-token」就會遇到 | 本設計 PR 2 |
| ChatGPT 帳號 | 已修：整個 `~/.ommd/chatgpt/` 隱藏並預先建立 | #1097 |

這幾項「仍讀得到」依程式判斷，與先前部署版的實測一致；D-375 分支沒有可執行的建置可重測。

### 沙箱實測

| 檔案 | 已存在，原地覆寫 | 開始時不存在，期間寫入 | 期間刪除後重建 |
|---|---|---|---|
| `token.json` | 讀不到 | **讀得到** | **讀得到** |
| `mcp-credentials.json` | 讀不到 | **讀得到** | **讀得到** |
| `remote-authorized-keys` | 讀不到 | **讀得到** | **讀得到** |

`.credentials.json` 的三種情況先前已實測，見 `docs/architecture/SA-258/design.md` 附錄。以下為搬移時的行為：

| 情境 | 結果 |
|---|---|
| 舊版的命令執行中，檔案改名搬進 `auth/` | 舊、新位置都讀不到（掛載跟著檔案走） |
| **舊版新開的命令，檔案已在 `auth/`** | **讀得到** |
| 對照：同上，另設 `denyRead: ["~/.ommd/auth"]` | 讀不到 |

### Claude Code

CC 存在 `~/.claude/.credentials.json`（官方文件；macOS 用 Keychain）。它的沙箱在相同情況下是否讀得到，沒有實測。改用目錄是 ommd 自己的決定，PM 已核准（REQ-221、REQ-073）。

## 3. 設計

### 3.1 檔案與權限

```
~/.ommd/            0700
└── auth/           0700，不可是符號連結
    ├── credentials.json       0600
    ├── token.json             0600
    ├── mcp-credentials.json   0600
    └── .tmp-??????            寫入中；下一次寫入時清除殘留
```

檔名保留 `credentials`、`token` 字樣：`scripts/py/regress_home_guard.py` 以檔名判斷哪些檔不可讀，沿用即不必修改。

### 3.2 共用的寫入：新檔 `agent/src/auth/private_dir.rs`

內容由 `chatgpt/accounts.rs` 的 `ensure_dir`、`remove_stale_temps`、`save` 抽出。

```rust
/// 只存放機密的目錄；沙箱隱藏整個目錄。
pub struct PrivateDir { path: PathBuf }
impl PrivateDir {
    /// `~/.ommd/auth`。
    pub fn auth() -> Option<Self>;
    pub fn at(path: &Path) -> Self;
    /// 建立目錄（0700）並修正權限；是符號連結時回錯誤。
    pub fn ensure(&self) -> Result<()>;
    /// 取得鎖後執行 `change`：傳入 `name` 目前的內容；回 `Some` 時以暫存檔＋改名寫回（0600）。
    pub fn update<T>(&self, name: &str, change: impl FnOnce(Option<String>) -> Result<(Option<String>, T)>) -> Result<T>;
}
```

- 鎖用既有的 `oh_my_moda_config::file_update::lock`（鎖目錄，最多等 10 秒）。同一個行程不可重複取得，所以 `change` 內不可再呼叫 `update`。
- 錯誤訊息只含路徑與行列位置，不含檔案內容（`serde_json` 的錯誤文字可能帶出金鑰）。
- 本任務**不改** `accounts.rs`，避免與 SA-366 第 3b 批衝突；之後由 SA-258 PR-C 一併改用。
- **ChatGPT 帳號留在 `~/.ommd/chatgpt/`，不搬進 `auth/`。** 它已經整個目錄隱藏，搬移不會更安全，卻要多一次遷移並改動三個 SA-366 分支。
- 新檔在已隱藏的目錄內，用暫存檔＋改名即可，不用 D-375 的 `in_place`：讀取者看到的一定是完整內容。`in_place` 只用於清空舊檔（3.5）。

### 3.3 路徑：`config/src/credentials.rs`

```rust
pub const AUTH_DIR_NAME: &str = "auth";
pub const STORE_FILE_NAME: &str = "credentials.json";
/// `~/.ommd`。
pub fn ommd_dir() -> Option<PathBuf>;
/// `~/.ommd/auth`。取代 `store_path`，不保留舊名稱。
pub fn auth_dir() -> Option<PathBuf>;
/// 舊位置，依序：`~/.ommd/.credentials.json`、`~/.moda/auth.json`。
pub fn legacy_store_paths() -> Vec<PathBuf>;
/// 依「新 → 舊 → 新」讀取，回傳第一個存在的內容。
pub fn read_store() -> std::io::Result<Option<(PathBuf, String)>>;
```

- 最後再讀一次新位置：讀完新位置（不存在）到讀舊位置之間，另一個行程可能剛好搬走檔案。
- **新位置存在但讀取或解析失敗時，不退回舊位置**，否則會不知不覺改用過期的金鑰。
- `readable_store_path` 移除，`store_key` 改用 `read_store`。
- 舊位置以 D-375 的 `read_complete` 讀取，因為 D-375 的版本會原地改寫它。新位置直接讀。
- **ChatGPT 帳號的位置有兩處由憑證檔的上層目錄推算，都必須改：** `cli/src/commands/auth/chatgpt.rs:231` `store()`（#1097），以及 `agent/src/model_access/chatgpt.rs:36` `Access::official`（SA-366 第 3b 批）。漏改時帳號會變成 `~/.ommd/auth/chatgpt/`，已登入的帳號全部消失，而且不會編譯失敗。
- 因此 PR 1 **刪除** `credentials::store_path` 與 `auth::default_store_path`，不留別名；另在 `accounts.rs` 之外新增 `chatgpt::default_store() -> Result<Store>`（放 `auth/chatgpt/mod.rs`，內容為 `Store::at(&ommd_dir()?)`），兩處都呼叫它。第 3b 批不論先後合入，漏改就會編譯失敗。

### 3.4 讀與寫分開：`agent/src/auth/mod.rs`、`store.rs`

```rust
impl AuthManager {
    /// 只讀：不建立目錄、不搬移。
    pub fn read() -> anyhow::Result<Vec<Credential>>;
    /// 登入與登出用：先搬移舊檔。
    pub fn new() -> anyhow::Result<Self>;
}
```

- `auth/status.rs:24`、`status_view.rs:115` 改用 `read()`。狀態查詢因此不會搬移檔案，家目錄唯讀時也能使用。
- `JsonCredentialStore` 的 `upsert`、`remove_provider`、`remove_all` 改為在 `PrivateDir::update` 內重新讀取再修改，不寫回開啟時的舊內容。
- `~/.ommd` 的權限修正（0700）保留在 `AuthManager::new`，AC-221-03 要求。

### 3.5 搬移：新檔 `agent/src/auth/legacy.rs`

```rust
/// 新位置不存在時，把第一個存在的舊檔搬過去。回傳是否搬移。
pub(super) fn migrate(dir: &PrivateDir) -> Result<bool>;
/// 登出：從所有舊位置移除 `provider` 的憑證，檔案保留；`None` 為全部。回傳移除筆數。
pub(super) fn remove(provider: Option<&str>) -> Result<usize>;
/// 刪除舊版登入中斷時留在 `~/.ommd` 的暫存檔。
pub(crate) fn remove_stale_temps(ommd_dir: &Path);
```

**`migrate` 的順序：**

1. `PrivateDir::ensure` 建立 `auth/`（0700）。
2. 取得 `auth/` 的鎖，再次確認新位置不存在；已存在就結束，不碰舊檔。
3. 依序選第一個存在的舊檔：`~/.ommd/.credentials.json`、`~/.moda/auth.json`。以 `read_complete` 讀取，且能解析為 `StoreFile`；不能解析時回錯誤並指出路徑，**檔案不動**。
4. 權限改為 0600，再 `rename` 到 `auth/credentials.json`。
5. 釋放鎖。之後的登入或登出由 `PrivateDir::update` 重新取得鎖、重讀再寫入。**不可在 `update` 的 `change` 內呼叫 `migrate`**，同一個行程重複取鎖會等到逾時。

| 為什麼用 `rename` | |
|---|---|
| 中斷 | 任何時刻都恰好有一份完整的檔案，不需要復原步驟 |
| 執行中的沙箱命令 | 實測仍讀不到 |
| 舊版（含 D-375）同時在寫 | 寫入跟著檔案走，會落在新位置 |

- 不能 `rename` 時（舊檔是符號連結，或 `~/.moda` 在另一個檔案系統而得到 `CrossesDevices`）：先寫入新位置，成功後以 `in_place::overwrite` 把舊檔原地清空為 `{"version":1,"credentials":[]}`。連結保留，寫到連結的目標，與 D-375 相同。
- **`remove` 也用 `in_place::overwrite` 寫回剩餘的項目，剩 0 筆時寫回空清單，不刪檔。** 刪除會讓執行中命令的隱藏失效，舊版再登入時就讀得到，這正是 D-375 修正的問題。
- 登出先清新位置，再清舊位置。**任一處失敗時回報錯誤與路徑，結束碼 1**，不可顯示「已登出」。
- 改寫憑證庫時，不認得的頂層欄位會遺失，本設計**刻意不保留**：SA-369 的 `connections` 可能含金鑰，不認得它的版本登出時若原樣留下，會變成登出後金鑰仍在。
- `remove_stale_temps` 只刪除同時符合以下條件的檔案：檔名為 `.tmp` 加 6 個英數字、一般檔案、修改時間超過 60 秒、內容開頭為 `{\n  "version": 1,\n  "credentials": [`。同目錄的其他暫存檔（設定檔、worktree 狀態）不受影響。

### 3.6 沙箱：`agent/src/tool/sandbox/credentials.rs`

- 清單加 `.ommd/auth`，保留 `.ommd/.credentials.json`、`.ommd/token.json`、`.moda/auth.json`、`.claude/mcp-credentials.json`。
- `create_hidden_dirs` 加兩件事：`PrivateDir::at(~/.ommd/auth).ensure()`、`legacy::remove_stale_temps`。它在每個命令啟動前執行，所以中斷的登入留下的檔案最多保留 60 秒。
- **目錄建立後不可刪除。** 登出只刪檔案。
- `startup_hint`：目錄現在一定存在，沒有登入的使用者也會看到「ommd credentials」提示。目錄內有檔案才算存在。#1097（585058d51）為 `chatgpt/` 寫了專用的判斷，改為一份共用的表，不另寫第二個 `if`：

```rust
/// 由 `create_hidden_dirs` 預先建立的目錄，與其中代表「已登入」的檔名。
const PRECREATED: &[(&str, &[&str])] = &[
    (".ommd/auth", &["credentials.json", "token.json", "mcp-credentials.json"]),
    (".ommd/chatgpt", &[accounts::FILE_NAME]),
];
```
- `preset: "none"` 時不建立、不清除，與現在相同。

### 3.7 另外兩個檔（PR 2）

- 讀取順序與 3.3 相同。`token.json`：`setup_token_path()` 改為新位置，`setup_token()` 依「新 → 舊 → 新」；`mcp/config.rs` `load_credentials` 相同。
- 寫入都改用 `PrivateDir::update`。`save_credential` 寫入成功後刪除舊檔；MCP 第一次寫入時帶入舊檔的所有項目，再刪除舊檔。
- `mcp-credentials.json` 解析失敗時，目前視為空的，下一次寫入會清掉所有 token（`unwrap_or_default`）。改為回錯誤，不寫入。
- `remote-authorized-keys` **不搬**：由使用者手動維護，ommd 不寫入，只有在沙箱命令執行中手動建立時才讀得到。不改為隱藏整個 `~/.config/ommd`，因為信任清單也在其中，已有另外的唯讀掛載。

## 4. 兩個版本並用

| 情況 | 結果 |
|---|---|
| 新版尚未登入或登出過 | 檔案在舊位置，兩版都能用 |
| 新版登入或登出後 | 舊版（含執行中的會話）下一次請求起找不到金鑰，須以舊版重新登入 |
| 之後舊版再登入 | 寫到舊位置；兩版各用各的。**在搬移前就開始、仍在執行的沙箱命令讀得到這次寫入的金鑰**：舊路徑的隱藏跟著檔案搬走了。只發生在兩版並用時，接受 |
| 新版登出 | 兩個位置的金鑰都清除，舊版也登出 |
| 舊版登入的寫入，正好與新版的搬移和改寫重疊（毫秒等級） | 舊版那一次登入可能遺失，需要再登入一次；檔案不會損毀 |
| 舊版登出 | 只刪除舊位置，新版仍為登入 |
| **舊版的沙箱命令** | **讀得到 `auth/` 內的金鑰，新版無法阻止** |
| 降版 | 須重新登入；`auth/` 的檔案仍在，舊版沙箱讀得到 |

Changelog 要寫明：

> 登入資料改存 `~/.ommd/auth/`，在下一次登入或登出時搬移。搬移後請關閉仍在執行的舊版 ommd：舊版的沙箱不會隱藏新位置。降版前請先執行 `ommd auth logout`，降版後重新登入。若曾在 `sandbox.filesystem.allowRead` 開放 `~/.ommd/.credentials.json`，請改為新路徑。

## 5. PR 與 commit

**合入順序：**

| 順序 | 項目 | 與 D-361 的關係 |
|---|---|---|
| 1 | D-375、PR #1097（彼此不分先後） | PR 1 的前置，兩者都要合入 |
| 2 | **D-361 PR 1** | — |
| 3 | SA-369 PR 2（登入與連線） | 必須在 PR 1 之後：同樣改 `StoreFile`。它的 `open`、`save` 改動移到 `PrivateDir::update` 內；路徑改為 `auth/credentials.json`。舊版不再改寫這個檔，SA-369 設計「舊版改寫時丟掉 `connections`」的情況隨之消失 |
| 不限 | SA-369 PR A（型錄） | 沒有共用檔案，現在就能派 |
| 不限 | SA-366 第 3a、3b 批 | 不是前置。後合入的一方改用 `chatgpt::default_store()` |
| 不限 | SA-258 PR-A | 都改 `auth/mod.rs`、`auth/store.rs` 的不同段落，不要同時進行；後合入的一方解衝突 |
| 之後 | SA-258 PR-C、D-361 PR 2 | PR-C 使用 `PrivateDir`；PR 2 只依賴 PR 1 |

**PR 1 動工前核對**（任一項不符，停下回報 lead）：

1. D-375 與 #1097 都已合入 main。
2. `config/src/file_update/in_place.rs` 的 `overwrite` 對不存在的檔案回 `false`；`credentials.rs` 有公開的 `read_complete`。D-375 還有第 3 個 commit，合入後簽章可能不同。
3. `sandbox/credentials.rs` 的 `create_hidden_dirs`、`startup_hint` 與本文 3.6 相符。
4. `git grep -nE 'store_path\(|Store::at\('`：正式程式中以憑證檔推算帳號位置的，只有 3.3 列出的兩處。

| PR | commit | 檔案 |
|---|---|---|
| 1 | 1 共用寫入 | 新 `auth/private_dir.rs`＋`private_dir/tests.rs`；`auth/mod.rs` 加 `mod`。沒有呼叫端 |
| 1 | 2 沙箱先隱藏 | `sandbox/credentials.rs`；新 `auth/legacy.rs`（只有 `remove_stale_temps`） |
| 1 | 3 讀寫新位置並搬移 | `config/src/credentials.rs`、`auth/store.rs`、`auth/mod.rs`、`auth/legacy.rs`、`auth/status.rs`、`status_view.rs`、`auth/logout.rs`、`slash_commands/logout.rs`、`auth/chatgpt/mod.rs`、`commands/auth/chatgpt.rs`（第 3b 批已合入時加 `model_access/chatgpt.rs`）；既有測試的路徑 |
| 1 | 4 端到端測試與文件 | 新 `cli/tests/it/d361_auth_dir.rs`；`sa340_credentials.rs`；使用說明、changelog |
| 2 | 1 `token.json` | `config/src/credentials.rs`、`setup_token.rs` 與測試 |
| 2 | 2 `mcp-credentials.json` | `mcp/config.rs` 與測試 |

commit 2 必須在 commit 3 之前：任何一個中間版本都不能先寫入、後隱藏。

## 6. 測試

端到端沿用 `sa340_credentials.rs` 的 `env`、`run`、`assert_read`、`require_bwrap!`；`token_written_while_a_command_runs_stays_hidden` 是「執行中寫入」的範本。登入一律執行真正的 `ommd auth login`，不可由測試直接寫檔。

| 測試 | 斷言 | 對照 |
|---|---|---|
| `relogin_during_a_command` | 執行中重新登入，新舊金鑰都讀不到 | 同時建立的 `~/.ommd/plain` 讀得到 |
| `first_login_during_a_command` | 開始時沒有 `auth/`；執行中登入後讀不到 | 同上 |
| `interrupted_login_leaves_nothing` | `auth/.tmp-FAKE01` 讀不到；`~/.ommd/.tmpFAKE01`（內容如舊版、時間為 2 分鐘前）在命令啟動前已刪除 | 內容不同的 `.tmpFAKE02` 仍在；剛建立的 `.tmpFAKE03` 仍在 |
| `old_file_moves_on_login` | 舊檔有 `a`、`b` 兩個 provider；登入 `a` 後，新檔有新的 `a` 與原本的 `b`，舊檔不存在；0600、0700 | — |
| `status_does_not_move_the_file` | `auth status` 正確且舊檔仍在，沒有建立 `auth/` | 登入後搬移 |
| `requests_use_the_old_file` | 只有舊檔時 `-p` 帶舊金鑰 | 新舊都有時帶新金鑰 |
| `a_broken_new_file_is_not_skipped` | 新檔損毀、舊檔有效：不送出舊金鑰，訊息不含檔案內容 | 新檔不存在時送出舊金鑰 |
| `a_broken_old_file_stays` | 登入回錯誤並指出路徑，舊檔逐位元不變 | 有效時搬移 |
| `logout_clears_both` | 兩個位置都有時，登出後兩處都沒有金鑰、舊檔仍存在且 inode 不變，`-p` 送出 0 個帶金鑰的請求 | `--provider a` 後 `b` 仍在 |
| `logout_reports_a_file_it_cannot_clear` | 新舊都有且舊檔為 0400：結束碼 1、指出路徑、沒有顯示已登出（以 root 執行時略過） | 0600 時結束碼 0 |
| `a_linked_old_file` | 登入後新檔有原本的項目；連結保留，目標內沒有金鑰 | 一般檔案時舊檔不存在 |
| `a_linked_auth_dir_is_refused` | `auth/` 是連結時登入失敗，目標目錄是空的 | 一般目錄時成功 |
| `concurrent_logins` | 兩個行程各登入不同 provider 20 次，最後兩者都在 | — |
| `chatgpt_accounts_stay` | 已有 `~/.ommd/chatgpt/accounts.json`，`auth status` 仍列出帳號，沒有建立 `auth/chatgpt/` | 沒有帳號檔時不列出 |
| `the_hint_needs_a_saved_login` | 沒有登入時不顯示 ommd 提示 | 登入後顯示 |
| PR 2：`token.json`、MCP | 執行中首次寫入與刪除後重建都讀不到；舊檔仍可用；寫入後舊檔刪除；MCP 其他伺服器的 token 仍在 | `plain` 讀得到 |

要修改的既有測試：

- 路徑：`auth_status.rs`、`d113_endpoint_trust`、`d145_env_blocked.rs`、`d242_key_endpoint`、`d258_secret_echo`、`sa064_login_cancel.rs`、`sa090_setup_token.rs`、`sa221_auth_request_path.rs`、`sa340_credentials.rs`、`sa366_auth_chatgpt.rs`、`sa366_session_login.rs`、`agent/src/auth/tests.rs`。**只由測試預先放好的舊檔不必改**，正好驗證舊位置仍可用；檢查「登入後寫到哪裡」的才改。
- **`d375_in_place.rs` `a_rewritten_credential_store_stays_hidden`：** 登入後檔案改在新位置，原斷言會失敗。沙箱命令改為同時 `cat` 新舊兩個路徑，「確實寫入新金鑰」改查 `auth/credentials.json`。保護的意思不變，不可刪除。
- `sa221_auth_request_path.rs:209`：原本由 `auth status` 觸發搬移，改為登入另一個 provider 後檢查。

以上測試檔全部執行，另加 `cargo test -p oh-my-moda-config credentials`、`-p oh-my-moda-agent auth`、`-p oh-my-moda-agent sandbox`。

**既有驗收腳本**（`oh-my-moda/tests/acceptance/`，由 qa 在出版前更新，須依版本選擇路徑）：

- PR 1，檢查登入後寫入的位置：`SA-064.sh`、`SA-084.sh`、`SA-184.sh`、`SA-221.sh`、`D-040.sh`、`D-113.sh`、`D-258.sh`。
- PR 2：`SA-090.sh`、`SA-066.sh`、`D-040.sh`、`D-113.sh`、`D-258.sh`。
- `D-242.sh`、`D-113-paths.sh` 主要是預先放好舊檔，更新時確認即可。

## 7. 待決事項

第 1～5 點 pm 已於 2026-12-31 照預設採用，第 6 點 lead 已採用。

| # | 問題 | 預設 | 決定者 |
|---|---|---|---|
| 1 | 條文寫「自動搬移」。本設計在下一次登入或登出時搬移，不在啟動時 | 照本設計，理由見 §1 第 2 點 | pm |
| 2 | 新版登入後，舊版會話需要重新登入 | 接受，寫入 changelog | pm |
| 3 | `token.json`、`mcp-credentials.json` 一併搬移（PR 2） | 做；問題相同且已實測 | pm |
| 4 | `remote-authorized-keys` 剩餘的情況 | 接受，寫入使用說明 | pm |
| 5 | `~/.claude/.credentials.json` 由 Claude Code 寫入，ommd 不能改位置；執行中重新登入可能讀得到（沒有實測） | 接受，寫入使用說明 | pm |
| 6 | 與 SA-369 PR 2 的先後 | D-361 PR 1 先 | lead |

## 8. 排除的方案

- **啟動時或第一個沙箱命令前搬移：** 使用者只是執行一次新版，就會讓舊版會話失去登入，並讓舊版沙箱讀得到金鑰。
- **兩個位置都寫：** 舊位置仍有「執行中改名取代」的問題，而且兩份會不一致。
- **依建立時間合併兩份：** 登出後，舊版留下的金鑰會重新出現；SA-369 之後還可能把舊金鑰配到另一個端點。
- **留在原處，改為原地覆寫（即 D-375 的做法）：** 首次登入時檔案仍不存在，隱藏不到；寫到一半中斷會損毀檔案。
- **把舊檔留成空檔，而不搬移：** 每次讀取都要判斷哪一份有效；`rename` 較簡單，且中斷時不會有兩份。
- **隱藏整個 `~/.ommd`：** 其中有技能、命令、設定，沙箱內的命令需要讀取。
