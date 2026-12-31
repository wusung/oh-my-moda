# SA-369 內建供應商型錄：實作設計

條文：`oh-my-moda/docs/requirements/sa/REQ-325-provider-catalog.md`。給執行的 swe 與審查的 lead。行號以 main `cdb94e9fe` 為準；路徑省略 `oh-my-moda/crates/oh-my-moda-`，例如 `config/src/credentials.rs`。

沒有編譯過；簽章是設計，不是已驗證的程式。CC 沒有對應功能，所以沒有 CC 實測。

## 1. 前置與派工順序

| 前置 | 狀態 |
|---|---|
| SA-365 1b（`d4f1a58fa`、`d25058a66`、`f4d9bc5ed`） | 在 main |
| SA-365 第 2 批 Responses（`b34ebb721`） | 在 main，所以 `openai`、`xai` 可以列入 |
| **SA-366**（分支 `SA-366-swe-20262787`，含 #1097） | **未合入**，與 PR-B 改同一批檔案 |

| PR | 內容 | commit | 可以何時派 |
|---|---|---|---|
| PR-A | 腳本、核准清單、快照、載入、授權、`doctor` | 2 | 現在 |
| PR-B | 連線紀錄、解析、金鑰規則、登入、狀態、說明文件 | 4 | PR-A 與 SA-366 都合入後 |
| PR-C | 價格 | 2 | PR-B 合入後 |

SA-366 把 `/login`、`/logout` 移到 `cli/src/interactive/auth_command.rs`，`login::handle` 改回傳 `Outcome`，並新增 `listed_providers`。PR-B 以那個形狀為底；先做 PR-B 會整批衝突。

每張 PR 都能單獨出版：PR-A 只多出 `doctor` 的顯示；PR-B 沒有價格時，花費依現行規則標為 `unknown`。

## 2. 用真實型錄試算的結果

`catalog_probe.py` 是篩選規則的參考實作，輸出在 `probe-output.txt`。`approved.draft.json` 是核准清單草稿，由 SA-368 對照與 REQ-325 附錄產生：296 筆核准、36 筆排除，涵蓋型錄全部 330 個 id，另加 `ollama`、`vllm`。**swe 直接採用這份清單，不要重打。**

| 項目 | 數字 |
|---|---|
| 列入 | 285 個供應商、7,927 個模型 |
| 快照 | 1,318,131 bytes；gzip 後 157,476 bytes，符合 500 KB 上限 |
| 核准但目前沒有模型 | 11 個：9 個只有 Anthropic 協定（等 SA-370），另有 `subq`、`xxapi` |

試算發現四件條文沒有寫到的事：

1. **14 個核准的供應商在型錄沒有端點**（`api` 為空），除了附錄的主要供應商，還有 `aihubmix`、`cerebras`、`cohere`、`deepinfra`、`salad-cloud`、`togetherai`、`venice`、`vercel`。網址取自 SA-368 對照，已寫入草稿的 `baseURL`。
2. **混合協定**：同一供應商內，345 個模型的協定與供應商不同，另有 39 個主機相同但路徑不同。main 的協定與網址只能設在供應商層，列入會送錯位置，所以本任務全部略過，由 SA-370 第 3 張 PR 以模型層的 `api`、`baseURL` 補上。
3. **價格門檻有 15 種**（32,000 到 524,288），有些模型有 2 或 3 級。現有的 `ModelUsage` 只記得「超過 10 萬」一種，PR-C 要改資料結構。
4. **`google` 有三個金鑰變數**。FR-325-18 只移除實際使用的那一個，不能整份清單都移除。

## 3. PR-A：資料與載入

### Commit A1：腳本、清單、快照

| 檔案 | 內容 |
|---|---|
| `config/data/provider-catalog/approved.json` | 複製 `approved.draft.json` |
| `config/data/provider-catalog/catalog.jsonl` | 腳本產生。第 1 行 `{"date","source","sha256"}`，之後一行一個供應商，**依 `approved.json` 的順序**（選單順序的依據） |
| `config/data/provider-catalog/LICENSE` | models.dev 的 MIT 全文，開頭為 `Copyright (c) 2025 models.dev`，不得改寫 |
| `scripts/py/provider_catalog.py` | 約 180 行，只用標準函式庫 |
| `scripts/tests/test_provider_catalog.py` | CI 的 `unittest discover` 會自動執行 |

腳本用法：

```
provider_catalog.py fetch <目錄>                       # 唯一會連網的子命令；存 api.json
provider_catalog.py build <api.json> --date 2026-12-31   # 產生快照，並列出與舊快照的差異
```

規則照 `catalog_probe.py`，另加：

- **失敗（結束碼 1、不寫檔）**：同一 id 同時在核准與排除清單；清單內 id 重複；`baseURL` 不符 FR-323-05；型錄出現不在該筆 `env` 或 `ignoredEnv` 的變數；`npm` 或 `shape` 是沒見過的值；名稱、模型名稱或文件網址含控制字元；核准的 id 在型錄中不存在（`ollama`、`vllm` 除外）。
- **略過並列出**：不在兩份清單的 id；名稱含 `#` 的模型；各種略過原因的數量。
- **差異報告**：新增、移除、主機變更的供應商，供每次更新的 PR 審查（OQ-5）。
- 先寫暫存檔再改名。輸出不含執行時間，同一輸入逐位元相同。

`anthropic` 的 `env` 為空，`ANTHROPIC_API_KEY` 寫在 `ignoredEnv`（FR-325-20）。

### Commit A2：載入、授權、`doctor`

`config/build.rs`（新檔）：讀 `catalog.jsonl`，以 flate2 壓縮後寫到 `$OUT_DIR/provider-catalog.gz`，並輸出 `rerun-if-changed`。`config/Cargo.toml` 的 `dependencies` 與 `build-dependencies` 都加：

```toml
flate2 = { version = "1", default-features = false, features = ["zlib-rs"] }
```

`Cargo.lock` 已有 `flate2 1.1.11` 與 `zlib-rs`。用預設 features 會多拉 `miniz_oxide`。

`config/src/provider_catalog.rs`（新檔，約 150 行；`lib.rs` 依字母序加 `pub mod provider_catalog;`）：

```rust
pub const LICENSE: &str = include_str!("../data/provider-catalog/LICENSE");
pub struct Meta { pub date: String, pub source: String, pub sha256: String }
pub enum Group { Cloud, Local }
pub struct Provider { pub id, pub name: String, pub group: Group, pub verified: bool, pub base_url, pub api, pub doc: String,
                      pub env: Vec<String>, pub models: BTreeMap<String, Model> }
pub struct Model { pub name: Option<String>, pub context: Option<u32>, pub output: Option<u32>, pub image: bool,
                   pub effort: Option<Vec<String>>,          // None＝不支援推理
                   pub price: Option<[Option<f64>; 4]>, pub tiers: Vec<(u64, [Option<f64>; 4])> }
pub fn meta() -> &'static Meta;
pub fn providers() -> &'static [Provider];                    // 檔案順序
pub fn get(id: &str) -> Option<&'static Provider>;
```

- `catalog.jsonl` 的 `models` 是陣列（可讀的 diff），載入時轉成以模型 id 為鍵的表。
- 以 `OnceLock` 在第一次呼叫時解壓與解析。內嵌資料損壞時直接 panic，由單元測試保證不會發生。
- **測試替換**：仿 `link_registry.rs:35-43`，加 feature `test-provider-catalog`，讀 `OMMD_TEST_PROVIDER_CATALOG` 指向的 jsonl。`cli/Cargo.toml:57` 的 dev-dependency 加上這個 feature。正式建置沒有這段程式。

接線：

| 位置 | 改動 |
|---|---|
| `cli/src/args.rs:440` | `Doctor` 改為 `Doctor { #[arg(long)] licenses: bool }`；同步改 `dispatch.rs:91`、`version_gate.rs:32`、`proxy_check.rs:95` 的比對 |
| `cli/src/commands/doctor.rs:35` `run` | `run(licenses)`；`true` 時只印 `provider_catalog::LICENSE` |
| `doctor.rs:99`（Custom Providers 之後） | 加一段 `Provider catalog`：`- Data: 2026-12-31, https://models.dev (MIT; ommd doctor --licenses)`。寫在 `doctor/providers.rs`，新函式 `catalog_line() -> String` |

發行檔只有一個執行檔（`scripts/py/install_release.py` 要求 tar 內恰好一個檔），所以授權全文內嵌，並用 `--licenses` 讓使用者讀得到。

## 4. PR-B：連線與登入

### Commit B1：連線紀錄

連線存在既有的 `~/.ommd/.credentials.json`，新增頂層 `connections`。**金鑰與它的端點必須在同一次寫入中更新**；放在另一個檔，兩次寫入之間另一個 ommd 可能把新金鑰送到舊主機。舊版 ommd 讀得懂這個檔，但改寫時會丟掉 `connections`，使用者須重新登入。

`config/src/credentials/connections.rs`（新檔，約 90 行）：

```rust
#[serde(rename_all = "camelCase")]
pub struct Connection {
    pub provider: String,
    pub endpoint: String,              // `https://api.groq.com:443`，由 endpoint_of 產生
    pub catalog: bool,                 // 連線的是型錄供應商；false＝只是替設定檔定義的供應商記錄端點
    pub key: ConnectionKey,            // "stored"｜{"env": "GROQ_API_KEY"}｜"none"
    pub base_url: Option<String>,      // 只有本機軟體會寫
}
pub fn endpoint_of(base_url: &str) -> Option<String>;            // 協定＋主機＋連接埠（含預設埠），不含路徑
pub fn from_json(content: &str) -> Vec<Connection>;              // 逐筆解析，壞的一筆不影響其他
pub(crate) fn read() -> Vec<Connection>;                         // 用 readable_store_path()
```

`agent/src/auth/store.rs`：`StoreFile`（21 行）與 `JsonCredentialStore`（56 行）加 `connections`，`#[serde(default, skip_serializing_if = "Vec::is_empty")]`；`open`、`save`、`migrate_legacy_store` 一併帶著。`remove_provider`、`remove_all` 同時刪連線，回傳兩者合計。

`agent/src/auth/mod.rs` 的 `AuthManager` 加：

```rust
/// 一次寫入連線與金鑰。key 不是 Stored 時，刪除該 id 原有的憑證，否則舊金鑰會優先於環境變數。
pub fn connect(&mut self, connection: Connection, credential: Option<Credential>) -> Result<()>;
/// 替沒有紀錄的舊憑證記下端點；已有紀錄時不動作。
pub fn bind_legacy(&mut self, provider: &str, base_url: &str) -> Result<()>;
```

這個 commit 只有儲存，以單元測試驗證；呼叫處在 B2、B3。

### Commit B2：解析、金鑰與模型資料

**`config/src/settings/provider/connect.rs`（新檔，約 130 行）**

```rust
pub(crate) fn attach(settings: &mut Settings, connections: &[Connection], env: impl Fn(&str) -> Option<String>);
impl Settings {
    pub fn refresh_connections(&mut self);   // 重讀紀錄 → 還原 providers_defined → attach → supplier::register
    /// 使用者寫的欄位優先，其餘取自型錄。
    pub fn provider_model(&self, id: &str, model: &str) -> ProviderModel;
}
```

`definition.rs:45` 的 `ProviderSettings` 加 `#[serde(skip)] pub origin: ProviderOrigin`：

```rust
pub enum ProviderOrigin { #[default] Settings, Catalog(CatalogKey) }
pub enum CatalogKey { Settings, Stored, Env(String), NoKey }   // Settings＝由設定檔的 `"openai": {}` 啟用
```

`settings.rs:184` 旁加 `#[serde(skip)] pub providers_defined: ProvidersSettings`（attach 之前的內容）與 `#[serde(skip)] pub providers_disabled_defined: BTreeMap<String, String>`，供會話中重新整理。

`attach` 對每個 id（跳過 `moda`、`chatgpt`）：

| 設定檔 | 連線（`catalog: true`） | 結果 |
|---|---|---|
| 有 `baseURL` | 不論 | 不動，`origin = Settings`。不補 `env`、`api`、價格（FR-325-14 第 3 點） |
| 停用 | 不論 | 維持停用 |
| 有、沒寫 `baseURL` | 無 | 型錄補 `base_url`、`api`、`name`；`env` 沒寫時取型錄清單中**第一個有值的變數**，都沒有值時放整份（供錯誤訊息列出）。`Catalog(Settings)` |
| 有、沒寫 `baseURL` | 有 | 同上，但 `env` 依連線：`stored`、`none` → 空；`env` → 只有該變數。使用者寫的 `env` 優先 |
| 無 | 有 | 全部取自型錄；本機軟體的 `base_url` 取自連線 |
| 無 | 有，但型錄已無此 id | 放進 `providers_disabled`，原因寫「型錄已不含此供應商」。不可略過，否則 `<id>/<模型>` 會改送 moda |

`catalog: false` 的連線不會使供應商成為已定義。沒有連線、也沒有缺 `baseURL` 的設定時，`attach` 不得碰 `provider_catalog`（NFR-325-01）。

呼叫處：

| 位置 | 改動 |
|---|---|
| `settings.rs:342` 之前 | `connect::attach(&mut settings, &connections::read(), settings_env::non_empty)`。必須在 `supplier::register` 之前 |
| `provider/repo_model.rs:65-68` | `known` 也要 `attach`，否則專案的 `model: "groq/x"` 不會被擋（FR-323-09）。`strip_models` 加參數 `connections: &[Connection]`，由 `layer_merge.rs:465` 傳入 |
| `provider/parse.rs:161` | 沒寫 `baseURL` 時，`provider_catalog::get(id).is_some()` 就放行；其他維持原錯誤 |

**金鑰：`provider/key.rs:16` `provider_key_with`** 加參數 `connection: impl FnOnce(&str) -> Option<Connection>`，`provider_key`（12 行）傳入每次重讀的版本：

1. 設定檔的 `apiKey`：照舊，不檢查端點（網址與金鑰都由使用者寫）。
2. 憑證庫有金鑰：有連線紀錄且 `endpoint` 與 `endpoint_of(base_url)` 不同 → `Err`，列出新舊端點並要求 `ommd auth login --provider <id>`。**不得改用後面的來源。**
3. `Catalog(Env(var))`：先做同樣的端點比對，再讀變數；沒有值 → `Err`，本機位址也一樣。
4. `Catalog(Stored)` 而憑證庫沒有金鑰 → `Err`。現行程式遇到 `env` 為空會回 `Ok(None)`，也就是不帶金鑰照送。
5. `Catalog(NoKey)` → `Ok(None)`。
6. 其他：現行規則。

舊憑證的補記：`agent/src/model_access/custom.rs:114` `resolver` 取得 `KeySource::CredentialStore` 後呼叫 `AuthManager::bind_legacy`。只放在送出請求的路徑，`doctor`、`auth status` 不寫檔。寫入失敗時照常送出，記 debug log。

**`credentials.rs:138-143`（FR-325-20）**：moda 的候選變數中，`ANTHROPIC_KEY_VARS` 若出現在任何 `settings.providers` 的 `env`，就排除。

**模型資料**

| 位置 | 改動 |
|---|---|
| `model_access/custom.rs:24` | `limit` 改取 `settings.provider_model(id, model)` |
| `custom.rs:57` `reasoning_supported` | 同上，供應商層的 `capabilities` 仍為後備 |
| `model_access/catalog.rs:70` `check` | `origin` 為 `Catalog(_)` 且型錄有此模型 → `Ok`，不發請求 |
| `catalog.rs:25` `models` | `Catalog(_)` 且不是本機軟體 → 回型錄與 `models` 的合併，不查詢。本機軟體一律查詢 |
| `catalog.rs` 新增 `pub async fn probe(settings, id) -> Option<String>` | 一定查詢端點，回錯誤原因。`interactive/status_view.rs:154` 改用它；否則 `/status` 沒連線也會顯示 `OK` |

### Commit B3：登入

`agent/src/slash_commands/login.rs` 改為共用流程，新增三個檔：

```rust
// login/target.rs
pub struct Target { pub id, pub name, pub base_url, pub doc: String, pub kind: Kind, pub env: Vec<String> }
pub enum Kind { Moda, ChatGpt, Verified, Unverified, Local { verified: bool }, Defined }   // Defined＝設定檔定義
pub fn find(settings: &Settings, id: &str) -> Result<Target, String>;   // 未知或停用的 id 回錯
// login/menu.rs
pub fn select(input: &mut dyn Ask, out: &mut dyn Write) -> Result<Target, Stop>;
// login/notice.rs
pub fn text(target: &Target) -> String;                                  // FR-325-10 的說明
// login.rs
pub enum Entered { Key(String), Env(String), NoKey }
pub fn enter(target: &mut Target, input: &mut dyn Ask, out: &mut dyn Write) -> Result<Entered, Stop>;
pub fn save(target: &Target, entered: Entered, email: Option<&str>) -> anyhow::Result<()>;   // 一律走 AuthManager::connect；moda 照舊用 upsert
```

選單沿用 `SecretPrompt` 逐行輸入，**不用方向鍵選單**：選擇與金鑰可能一次貼上，回顯必須從頭關閉（D-258）。

- 順序為 `moda`、`chatgpt`、已查證、本機軟體、「其他供應商（未經 ommd 查證）」。每列為編號、名稱、id、主機。
- 輸入編號或完整 id → 選定。選最後一列 → 印出未查證的全部供應商，再問一次。
- 其他文字 → 以名稱、id、主機篩選（不分大小寫，含未展開的）。有符合就印出編號清單再問一次；沒有符合 → `Stop::InvalidChoice`，與現在相同。**任何情況都不印出使用者輸入的文字**，它可能是金鑰。
- 空白 → 第一次詢問為 `moda`，之後為取消。
- `Answer::Closed`、逾時、Ctrl-C 照現行處理。
- 名稱、網址都經 `terminal_text::strip_terminal_controls`（NFR-325-05）。

`enter`：先印 `notice::text`，再詢問。

- 本機軟體先問 `baseURL`（空白用預設），以 `check_base_url` 檢查；不合格就取消。再問金鑰，空白為 `NoKey`。
- 金鑰變數有值時，提示改為「貼上金鑰；直接按 Enter 則使用環境變數 `GROQ_API_KEY`（只記錄名稱）」，空白為 `Env`。沒有值時，空白仍是取消。

接線：

| 位置（SA-366 合入後的形狀） | 改動 |
|---|---|
| `cli/src/commands/auth/login.rs` `run` | 先 `Settings::load_with_report(false)` 與 `target::find`；非 TTY 在 `read_stdin_key` **之前**把說明寫到 stderr，不等確認。`store` 改呼叫 `login::save` |
| `cli/src/commands/auth/login/secret_input.rs` `read` | 改用 `menu::select`、`login::enter`；說明寫到 stderr |
| `login::handle`、`run_hidden`、`run` | 加 `settings: &Settings`；`PROVIDERS.contains` 改為 `target::find`；成功時回 `Outcome::Connected(Target)` |
| `cli/src/interactive/auth_command.rs` `command` | 加參數 `agent`。`Connected` 時先 `Arc::make_mut(&mut agent.lock().unwrap().settings).refresh_connections()`，再印用法。不得持鎖 `await` |
| `cli/src/interactive.rs:227` | `model_command::run(input, &mut current_model, &agent)`；函式內改用 `agent.settings`。迴圈的 `settings` 從不更新，不改的話登入後 `/model groq/x` 會送往 moda。行數不變 |
| 成功訊息（兩個入口共用） | 說明 `<id>/` 開頭的名稱改送此供應商、`/model <id>/<模型>` 的用法。本機軟體再呼叫 `model_access::models` 列出模型，連不上只說明 |

**會話中 `/logout` 不重新整理設定**：供應商在該會話仍為已定義，之後的請求因沒有金鑰而報錯。若立即移除，仍在使用的 `groq/x` 會被解析成 moda 的模型，把對話改送 moda。

### Commit B4：狀態、登出、說明文件、端到端測試

- `auth/status.rs`：`StatusSummary` 加 `providers`（沒有時不輸出），每筆含 `id`、`method`（`api-key`、`env`、`none`、`settings`）、`host`、`verified`、`env`。文字輸出加 `Connected providers:`。不含金鑰。
- `auth/logout.rs`、`slash_commands/logout.rs`：登出後設定檔仍有定義時，加一行說明它仍然有效。
- `doctor/providers.rs:24`：來自型錄者加 `(catalog)`，未查證者加 `unverified`。
- `docs/usage.md:6518` 的章節之後加「內建供應商型錄」，涵蓋 FR-325-21 五點。

## 5. PR-C：價格

### Commit C1：依請求大小分級（不改變任何金額）

`price_table.rs` 目前只能記「超過 10 萬」一種。改為保留每次請求的用量：

```rust
pub struct ModelPrice { …, pub tiers: Vec<(u64, ModelPrice)> }       // 取代 long_prompt；提示大於門檻時適用，取最高的一級
pub struct ModelUsage { …, pub requests: Vec<RequestTokens> }        // 取代 long_prompt
pub struct RequestTokens { pub input, pub output, pub cache_read, pub cache_write, pub cache_write_1h: u64 }
```

- `add_request`（44 行）累加總量並加入一筆 `requests`。
- `list_cost_usd`（137 行）＝總量以基本價計算，再對超過門檻的每次請求加上「該級價 − 基本價」。沒有分級時直接回傳總量的結果，不走訪 `requests`。
- 同步改 `LONG_PROMPT_TABLE`、`effective_price`（174 行）、`run_cost.rs:38`、`agent/src/request_cost.rs:15`，以及 `price_table/tests.rs`、`run_cost/tests.rs`、`history/request_usage/tests.rs:25`。
- 既有測試的**金額**一個都不能改；只能改欄位名稱。

### Commit C2：型錄價格

- `ModelPricing` 加 `catalog_providers: BTreeSet<String>`，由 `with_providers`（`model_pricing.rs:84`）填入 `origin` 為 `Catalog(_)` 的 id。三個呼叫處（`run_budget.rs:126`、`usage.rs:104`、`statusline.rs:95`）不用改。
- `effective_price`（`price_table.rs:171`）的第三個回傳值由 `bool` 改為 `PriceSource { List, Managed, Catalog }`。自訂供應商沒有 `modelPricing` 單價時，屬於 `catalog_providers` 就取型錄價。
- 新檔 `config/src/price_table/catalog.rs`：`pub(super) fn price(model: &str) -> Option<ModelPrice>`。型錄沒寫快取讀取或寫入的單價時，用輸入單價，不當作 0；5 分鐘與 1 小時寫入同價。沒有 `input` 或 `output` 就回 `None`。
- `run_cost.rs:43`：`Catalog` 的 `costBasis` 為 `list`。
- `model_cost`（161 行）：`Catalog` 不乘 `DATA_RESIDENCY_FACTOR`，那是 Claude 的費率。
- `usage.rs:131` `build_usage_section`：型錄價那一行寫「型錄價格（2026-12-31），僅供估算」。

## 6. 安全條文對照

| 條文 | 負責的程式 | 測試 |
|---|---|---|
| 型錄不連外（FR-01） | 只有 `provider_catalog.py fetch` 連網；Rust 只讀內嵌資料 | T1、T8 |
| 未核准、已排除的不列入（FR-02） | 腳本 | P1 |
| 模型主機與供應商相同（FR-03） | 腳本；另略過路徑不同者 | P2、T2 |
| 端點檢查（FR-04） | 腳本；`check_base_url` 再驗全部快照 | P3、T2 |
| 一般設定不放入 `env`（FR-06） | 腳本 | P3 |
| 輸入金鑰前顯示去向（FR-10） | `login::enter`；非 TTY 為 `auth/login.rs` | T5、T6 |
| 不因變數存在而連線（FR-11、14） | `attach` 只看設定與連線 | T9 |
| 只記變數名稱（FR-11） | `ConnectionKey::Env` | T9 |
| 專案層不能連線或更換供應商（FR-14） | 既有 `strip_project`；`strip_models` 加 `attach` | T10、T11 |
| 自訂 `baseURL` 不拿型錄的金鑰變數（FR-14） | `attach` 第 1 列 | T12 |
| 金鑰綁定端點（FR-15） | `provider_key_with` 第 2、3 點 | T13 |
| 子程序環境（FR-18） | `attach` 決定 `env`；`supplier::register` 在其後 | T16 |
| 輸出不含金鑰（FR-19） | `StatusSummary` 沒有金鑰欄位 | T17 |
| `ANTHROPIC_API_KEY`（FR-20） | `credentials.rs:138`；清單的 `ignoredEnv` | T18 |
| 控制字元（NFR-05） | 腳本拒絕；顯示前過濾 | P3、T20 |

## 7. 測試

工具：`tests/it/d330_support.rs`（`Stub::chat`、`Env::run`）、`d217_support`（`Sandbox`、`Tui`）。新檔 `tests/it/sa369_support.rs`：把 `OMMD_TEST_PROVIDER_CATALOG` 指向一份 jsonl，`acme`（已查證、`ACME_KEY`、模型 `m1`）的 `baseURL` 指向 stub，另有未查證的 `shady`。`auth login` 的 PTY 測試用 `d258_secret_echo/term.rs`：把 `mod term`、`mod support` 改為 `pub`，加 `Term::start_in(args, sandbox)`。

**環境注意：** `d217_support` 固定設定 `OMMD_AUTH_TOKEN`、`OMMD_BASE_URL`。T18 必須移除兩者，否則不論程式對錯都會通過。

腳本（`scripts/tests/test_provider_catalog.py`）：

| # | 步驟與預期 | 對照 |
|---|---|---|
| P1 | `new-reseller` 不列入並印出 id；同一 id 放入兩份清單 → 失敗。真實快照中，每個排除 id 都不是供應商 id | 放進核准清單 → 列入 |
| P2 | 不支援工具、`deprecated`、輸出沒有文字、協定不支援、協定不同、主機不同、路徑不同 → 都不列入 | 每種只差一個欄位的正常模型 → 列入 |
| P3 | `http://example.com/v1`、`ACME_REGION`、名稱含 ESC → 失敗且原檔不變 | 修正該欄位 → 成功 |
| P4 | 同一輸入執行兩次 → 逐位元相同；換掉主機 → 差異報告列出新舊主機 | — |

Rust（T1～T3 在 PR-A，T4～T21 在 PR-B，T22 以後在 PR-C）：

| # | AC | 步驟與預期 | 對照 |
|---|---|---|---|
| T1 | 01、19 | 以**損壞的**測試型錄執行一般 moda 對話 → 正常，證明啟動時沒有解析 | 同一份型錄執行 `doctor` → 失敗 |
| T2 | 04 | 快照每個 `baseURL` 通過 `check_base_url`；每個模型的 `context` 不為 0 | — |
| T3 | 05 | `doctor` 有日期與來源；`doctor --licenses` 與 `LICENSE` 檔逐字相同 | — |
| T4 | 06 | PTY：選單順序正確，沒有 `shady`；選最後一列 → 出現並標示；重開後輸入 `shad` → 找到並標示 | — |
| T5 | 07 | PTY：`acme` 的說明（主機、去向、文件）出現在金鑰提示之前，沒有警語 | `shady` → 有警語 |
| T6 | 07 | 非 TTY：stdin 保持開啟、不送內容，stderr 先出現主機；再送金鑰 → 成功 | — |
| T7 | 06 | PTY：把金鑰當作選擇送出 → 取消，畫面沒有金鑰，沒有內容留給 shell | — |
| T8 | 08 | 登入 `acme` 期間 stub 收到 0 個請求；`--model acme/m1` → 一個 `POST`、正確金鑰、沒有 `GET /models` | `acme/other` → 有 `GET /models` |
| T9 | 09 | 只設 `ACME_KEY` → 送往 moda，不含該值。選「使用環境變數」→ 送往 acme，`.credentials.json` 沒有該值。拿掉變數 → 報錯，0 個請求 | — |
| T10 | 10 | 使用者層 `"acme": {}` 加 `ACME_KEY` → 可用 | 寫在專案層（已信任）→ 送往 moda 並警告 |
| T11 | 14 | 已連線 `acme`，專案層寫 `model: "acme/m1"` → 忽略並警告 | 寫在使用者層 → 送往 acme |
| T12 | 11 | 使用者層 `acme` 的 `baseURL` 指向 stub B，沒寫 `env` → 只送到 B、沒有 `ACME_KEY`；`max_tokens` 為型錄的 `output` | 加上 `env` → B 收到金鑰 |
| T13 | 12 | 登入後把型錄改到 B → 報錯並列出 A、B，B 收到 0 個請求；重新登入 → 可用。使用者層 `baseURL` 指向 B、環境變數連線各測一次 | 只改路徑 → 不要求重新登入 |
| T14 | 12 | 手寫一筆沒有紀錄的舊憑證，設定檔定義 `acme` → 第一次使用後出現 `endpoint`；再改連接埠 → 報錯 | `auth status`、`doctor` 不寫檔 |
| T15 | 15 | `ollama` 指向 stub、金鑰留空 → 列出模型，沒有 `Authorization`。關閉 stub → 仍儲存。`http://192.0.2.1/v1` → 拒絕且未儲存。選擇之前 0 個請求 | 有填金鑰 → 有 `Authorization` |
| T16 | 16 | 以環境變數連線 → Bash 沒有 `ACME_KEY`，有 `HF_TOKEN`。`acme` 改有兩個變數、只有第二個有值 → 只移除第二個 | 貼上金鑰連線 → 兩個都有 |
| T17 | 17 | `auth status` 有主機、方法、查證狀態，沒有金鑰；登出後 `acme/m1` 送往 moda | — |
| T18 | 18 | 移除 `OMMD_AUTH_TOKEN`、`OMMD_BASE_URL`，以 `ANTHROPIC_BASE_URL` 指向 stub、設 `ANTHROPIC_API_KEY`，`providers.anthropic.env` 列出它 → 沒有任何請求含該值 | 拿掉 `providers.anthropic` → 請求含該值 |
| T19 | 08 | `Tui`：會話中 `/login` 連線 `acme`，接著 `/model acme/m1` → 送往 acme。再 `/logout acme` 後送訊息 → 報錯，**moda 沒有收到該則訊息** | `/login` 之前 `/model acme/m1` → 失敗 |
| T20 | 20 | 型錄名稱含 ESC → 選單與 `auth status` 沒有 ESC 序列 | 名稱的其他文字仍顯示 |
| T21 | 14、21 | `--list-models` 只多出 `acme` 的模型，stub 0 個請求；`usage.md` 的範例以 stub 實跑 | 登出後 → 沒有 `acme` |
| T22 | 13 | input 2、output 12，各 1M → `total_cost_usd` 14、`list`。`modelPricing` 覆寫 → 該值、`managed`。沒有價格 → `unknown`。價格為 0 → 0、`list` | — |
| T23 | 13 | 200k 分級：199k、201k 各一次請求 → 只有後者用高價；兩次 150k → 都用低價 | — |

NFR-325-02、03 由 swe 在 PR 說明附數字：release 執行檔前後大小，以及首次載入時間。

## 8. 會改變既有行為的地方

- `auth login --provider <未知 id>` 現在會照樣儲存；改為結束碼 1 並說明。FR-323-12 只允許已定義的供應商。
- 選單超過 9 列，`d258_secret_echo/commands.rs:71、89` 與 `session.rs:89` 以 `9` 代表無效選擇，改為 `999`。`login/tests.rs` 的 `parse_selection` 測試改測 `menu::select`。
- 設定檔已定義、id 又在型錄中的供應商（例如 `openrouter`），上下文與輸出上限改由型錄補上，請求可能開始帶 `max_tokens`。FR-325-14 要求如此。
- 舊憑證第一次使用時會改寫 `.credentials.json`。

## 9. 排除的方案

| 方案 | 理由 |
|---|---|
| 直接內嵌未壓縮的 JSON | 1.3 MB，超過 NFR-325-02 |
| repo 只存壓縮檔 | 看不出每次更新改了哪些主機，OQ-5 無法審查 |
| 產生 Rust 程式碼 | NFR-325-04 禁止，也拖慢編譯 |
| 連線另存一個檔 | 金鑰與端點無法一次更新 |
| `CredentialMethod` 加 `Env` | 舊版 ommd 會無法解析整個憑證檔 |
| 混合協定的模型先以供應商協定送出 | 會送到錯誤的路徑或格式 |
| 用全域變數保存連線，不更新 `Settings` | 同一會話內不同元件會看到不同結果 |

## 10. 建議執行的既有測試

`cargo test -p oh-my-moda-cli --test it <過濾字串>`，括號內為測試數：`d258_secret_echo`（20）、`d242_key_endpoint`（37）、`d330_`（27）、`sa365_`（21）、`sa221_auth_request_path`（6）、`sa064_login_cancel`（5）、`auth_status`（4）、`sa034_max_budget`（11）、`d240_model_pricing`（3）、`sa100_interactive_usage`（5）、`boot1b_model`（7）、`doctor`（6）；SA-366 合入後加 `sa366_`。`cargo test -p oh-my-moda-config` 全部。另跑 `python3 scripts/py/module_lint.py` 與 `python3 -I -m unittest scripts/tests/test_provider_catalog.py`。

## 11. 需要 lead 決定

沒有回覆就照預設。

1. **PR-B 等 SA-366 合入**。預設等；PR-A 現在就能派。
2. **混合協定的 384 個模型延到 SA-370**。REQ 分批沒有寫這一點。預設延後。
3. **授權全文以 `ommd doctor --licenses` 顯示**。REQ 只要求「附」。預設加這個旗標。
4. **舊憑證不自動變成連線**：現在就能用 `auth login --provider groq` 存金鑰。升級後預設要求重新登入，因為使用者沒看過它會送往哪個主機。
5. **`"openai": {}` 不綁定端點**：沒有登入步驟，沒有可比對的紀錄，CI 的 HOME 也常是新的。型錄更新若改了主機，金鑰會送往新主機，由每次更新 PR 的主機差異報告把關。需要 pm 知悉。
6. **`modelPricing` 的 `multiplier` 與 `*` 不套用在型錄價格**，與現行自訂供應商相同。需要 pm 同意。
7. **`/logout` 後，該會話內的供應商仍視為已定義**，請求報錯而不改送 moda。
