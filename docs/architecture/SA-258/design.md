# SA-258 公司帳號登入（`inferenceIdpOidc`）：實作設計

條文：`oh-my-moda/docs/requirements/sa/REQ-252-device-management-sign-in.md`、REQ-184 FR-184-09 的 IdP 例外與 AC-184-27～33。給執行的 swe 與審查的 lead。

行號以 main `cdb94e9fe` 為準；標「366」的檔案只在分支 `SA-366-swe-20262787`（含 #1097）。路徑省略 `oh-my-moda/crates/oh-my-moda-`。沒有編譯過，簽章是設計。

## 1. PR 與派工順序

| PR | 內容 | commit | 可以何時派 | 單獨出版時的狀態 |
|---|---|---|---|---|
| PR-A | 移除裝置碼與模擬登入，停用舊 `Device` 憑證 | 2 | **現在** | 不能公司登入，也不送舊 token |
| PR-B | 純搬移：OAuth 共用程式、`Credential` | 1 | SA-366 合入後 | 行為不變 |
| PR-C | `AnthropicModel`、`ModaModel` 改用 `Credential` | 1 | PR-B 之後 | 行為不變 |
| PR-D | 公司登入 | 4 | PR-A、PR-C 之後 | 完整可用 |

PR-D 不再拆。只合入「設定生效時拒絕其他金鑰」會讓已部署設定的公司無法使用；只合入「登入」則無法送出。

SA-369 PR-B 也改 `auth/login.rs`、`slash_commands/login.rs`，與 PR-D 不可同時進行。

## 2. CC 2.1.357 實測

`run.sh`、`probe.py`，輸出在 `cc-2.1.357/`。隔離、斷網，IdP 與閘道是本機 `https` stub，以 `NODE_EXTRA_CA_CERTS` 信任沙盒內產生的 CA。

| 項目 | CC 的行為 | 輸出 | ommd |
|---|---|---|---|
| 授權請求 | PKCE `S256`、`state`；**沒有 `nonce`** | `basic` | 照條文，加送 `nonce` |
| `id_token` 檢查 | 只擋到期或快到期；簽章、`iss`、`aud`、`nonce` 錯誤都接受，也不抓 JWKS | `bad-*`、`aud-list` | 照條文檢查 |
| discovery 的 `issuer` 不同 | 接受 | `discovery-issuer` | 照條文拒絕 |
| `state` 錯誤、路徑錯誤 | 400、404，繼續等待 | `bad-state` | 相同 |
| token 綁定 | **閘道網址**、`issuer`、`authorizationUrl`、`tokenUrl`、`clientId`、`resource`、`scopes`、token 類型 | `basic`、`endpoints` | 相同；條文只列 `issuer`／`tokenUrl` 與 `clientId` |
| `clientId` 改變 | 視為未登入，保留檔案 | `client-changed` | 相同 |
| 送出的標頭 | 只有 `Authorization: Bearer`；自訂的 `Authorization`、`x-api-key` 丟棄，其他自訂標頭保留；不執行 `apiKeyHelper` | `other-creds` | 相同 |
| `offline_access` | `id_token` 模式且自訂 `scopes` 時**不附加**；`access_token` 模式會附加 | `scopes-append`、`access-token`（未提交） | 見第 9 節第 3 點 |
| 更新時機 | 剩 30 秒仍直接送；到期或 401 才更新 | `left-30`、`expiring`、`gw-401-once` | 剩 30 秒內或 401 |
| 更新請求 | `grant_type`、`refresh_token`、`client_id`、`scope`（不含 `offline_access`） | `expiring` | 相同，有設定時加 `resource` |
| 同時三個行程 | 只更新一次 | `parallel` | 相同 |
| 更新回 400 `invalid_grant` | 刪除紀錄，要求重新登入 | `refresh-400` | 相同 |
| 更新回 500 | 保留紀錄，訊息說無法更新 | `refresh-500` | 相同 |
| 更新後仍 401 | 不再重試，保留新 token | `gw-401-always` | 相同 |
| 設定錯誤 | 登入與 `-p` 都失敗，指出欄位；啟動不受影響 | `missing-client`、`access-no-scopes`、`string-value` | 相同 |
| 環境變數另設 `ANTHROPIC_BASE_URL` | managed 優先 | `env-url-differs` | 現行 `settings_env` 已如此 |
| 明確指定公司登入 | 隱藏旗標 `auth login --organization-gateway`；非終端機時拒絕 | `flag-help`、`flag-no-tty` | 見第 9 節第 1 點 |

兩個情境的輸出沒有提交，因為檔名含 `token`，提交政策要求走 PR；用 `run.sh` 重跑情境 `access-token`、`no-id-token` 即可得到。結果：

- `access-token`：`scopes: "api.read"`、`resource` 有設時，授權請求為 `scope=api.read offline_access` 並帶 `resource`，換 token 的請求也帶 `resource`；閘道收到 access token。
- `no-id-token`：`id_token` 模式但回應沒有 `id_token` → 結束碼 1，不存檔。

沒有測：互動模式的 `/login`、`/status` 畫面。

## 3. 五個問題的答案

1. **與 SA-366 共用**：搬移 HTTP、回呼接收、隨機值與 PKCE、`id_token` 驗證、跨行程鎖、`Credential`（第 5 節）。帳號檔與更新流程不共用：ChatGPT 有多帳號、撤銷與 `earliest_refresh_at`，公司登入只有一筆綁定閘道的紀錄。
2. **端點來源**：`Endpoint` 加 `managed: bool`，由 `settings_env::source("ANTHROPIC_BASE_URL")` 是否等於 managed 檔的路徑決定（第 7 節 D1）。token 的綁定內容與目前設定不同時，視為未登入。
3. **https 與測試**：正式程式只接受 `https`，沒有測試開關。測試用 `rcgen` 產生 CA 與憑證，`NODE_EXTRA_CA_CERTS` 指向該 CA；main 已有 `tests/it/sa376_support.rs`。
4. **移除裝置碼**：PR-A。
5. **中間狀態**：第 1 節表格最後一欄。

## 4. PR-A：移除裝置碼

### Commit A1：移除流程

| 檔案 | 改動 |
|---|---|
| `agent/src/device_code_flow.rs`（249 行）、`device_code_flow/tests.rs`（200 行）、`agent/src/lib.rs:14` | 刪除 |
| `cli/src/args.rs:59` | 保留旗標，加 `hide = true` |
| `cli/src/app.rs:327-346` | 換成一行呼叫 `commands::auth::device_flow_removed()`；`async_main` 變短，下修 `module-baseline.json` |
| `cli/src/commands/auth/login.rs:39-41、85-102、115` | 刪 `run_device_login`；`--method device` 呼叫同一個函式。錯誤訊息的可用值改為 `api-key｜oauth` |
| `cli/src/commands/auth/mod.rs` | 新增 `pub(crate) fn device_flow_removed() -> !`：stderr 印「裝置碼登入已移除，請執行 `ommd auth login`」，結束碼 1 |
| `workspace_trust.rs:92`、`args/launch_paths.rs:59`、`setup/proxy_check.rs:56` | 前兩處保留（不詢問信任、不當作會話）；`proxy_check` 移除該條件，`:85` 的 `auth login` 改為 `false`，因為不再送請求 |
| `docs/usage.md:403、2182、2986` | 改寫；說明這個版本不支援公司登入 |

`--device-code-flow` 在 `async_main` 中排在 `--model` 檢查之後，那個檢查會連網。把呼叫移到 `main.rs` 既有的分派之前；`main.rs` 為 197 行，加一行後仍在 200 行內。

### Commit A2：舊 `Device` 憑證不送出

- `config/src/credentials.rs:95` 與 `agent/src/auth/mod.rs:80`：挑選憑證時移除 `Device`。`CredentialMethod::Device` 列舉保留，否則舊檔無法解析。
- `credentials.rs` 新增 `pub fn has_retired_device(content: &str) -> bool`。`resolve_with`（121 行）決定結果**沒有金鑰**且為預設供應商時，若有舊憑證就警告一次：「先前的裝置碼登入已停用，請執行 `ommd auth login`」。
- `agent/src/auth/store.rs:142` `upsert`：先移除同供應商的 `Device`。`remove_provider`、`remove_all` 已涵蓋登出。

`inferenceIdpOidc` 在這張 PR 仍是字串欄位，但已沒有讀取者，因此 A1 一併刪除 `config/src/idp.rs`、`settings.rs:185-187、228`、`from_file.rs:181`、`merge.rs:97-101`。managed 有這個鍵時，啟動警告「此版本不支援公司登入」，寫在 `merge.rs` 原本的位置（讀 managed 檔的原始 JSON）。

## 5. PR-B：純搬移

首行寫「**大量刪除：** 純搬移」。以腳本依行號切檔。除下表「參數化」外不改內容，既有測試只改 `use`。

| 來源（366） | 目的 | 參數化 |
|---|---|---|
| `agent/src/auth/chatgpt/endpoints.rs`：`Reply`、`post_form`、`get`、`client`、`send`、`error_code` | `agent/src/auth/oauth/http.rs` | 無；`Reply::tokens` 留在 ChatGPT |
| `chatgpt/callback.rs` | `auth/oauth/callback.rs` | `bind(port: Option<u16>)`、`receive(path: &str, check: impl Fn(&Url) -> Verdict<T>)`；`enum Verdict<T> { Done(T), KeepWaiting }` |
| `chatgpt/authorize.rs`：隨機值、`code_challenge`、state 檢查 | `auth/oauth/attempt.rs` 的 `Secrets { state, nonce, verifier }`、`challenge()`、`state_matches(&Url)` | 無 |
| `chatgpt/id_token.rs` | `auth/oauth/id_token.rs` | `Expected` 加 `issuer: &str`、`audience: Audience`（`Only`＝現行，`Contains`） |
| `chatgpt/refresh.rs`：`session_lock`、`try_lock` | `auth/oauth/lock.rs` | `lock(path: &Path)`；錯誤文字留在呼叫端 |
| `cli/src/commands/auth/chatgpt.rs`：`has_browser`；`chatgpt/paste.rs` | `cli/src/commands/auth/browser.rs`、`auth/paste.rs` | 無 |
| `model/src/chat_completions/credential.rs` | `model/src/credential.rs` | `pub(super)` 改 `pub(crate)` |

ChatGPT 的 `check` 一律回 `Done`，行為與現在相同（第一個回呼就結束）。

## 6. PR-C：模型用戶端改用 `Credential`

| 位置 | 改動 |
|---|---|
| `model/src/anthropic.rs:220`、`moda.rs:63` | `key_resolver` 改為 `credential: Option<Arc<dyn Credential>>`。`with_key_resolver` 保留，內部包成 `Resolved`；新增 `with_credential` |
| `anthropic.rs:393`、`moda.rs:129` `get_api_key` | 改為 `async` |
| `anthropic.rs:429-466` `generate_with_events` | 建立 `payload` 後抽出 `run_once(&self, token, payload, sink)`；`Err` 時呼叫 `renew_after`，有新 token 就再執行一次。形狀同 366 的 `chat_completions/client.rs:169-175` |
| `moda.rs:205-209` | 同上 |
| `anthropic.rs:351` `list_models` | 同上；401 檢查需要 `HttpStatusError`，把錯誤改成 `HttpStatusError::from_response`，**訊息文字維持不變** |

401 都發生在輸出之前，重送不會重複顯示文字。`Resolved::renew` 回 `None`，所以既有供應商的請求數不變。

## 7. PR-D：公司登入

### Commit D1：設定與端點

`config/src/idp.rs`（重建，約 150 行）：

```rust
pub struct IdpOidc { pub client_id: String, pub issuer: Option<String>, pub endpoints: Option<(String, String)>,  // authorizationUrl, tokenUrl
                     pub bearer: BearerType, pub scopes: String, pub resource: Option<String>,
                     pub redirect_host: String, pub redirect_port: Option<u16>, pub offline: bool }
pub enum BearerType { IdToken, AccessToken }
/// Err＝第一個有問題的欄位名稱與原因，不含值。
pub fn parse(value: &Value) -> Result<(IdpOidc, Vec<String> /* 未知欄位 */), String>;
/// 送出 token 的對象；保存時一併寫入，之後逐欄比對。
#[derive(Serialize, Deserialize, PartialEq)]
pub struct Binding { gateway, issuer, authorization_url, token_url, client_id, resource, scopes, bearer }
pub enum Company { Off, Ready { idp: IdpOidc, binding: Binding }, Broken(String) }
impl Settings { pub fn company(&self, endpoint: &Endpoint) -> Company; }
```

- `settings.rs` 的欄位為 `inference_idp_oidc: Option<Value>`，**保留原始值**。現行 `from_file.rs:181` 遇到型別錯誤會變成未設定，等於退回其他金鑰。`null` 視為未設定。
- 只取自 managed 檔。其他層有值時照現行警告。
- `model_access/key_policy.rs:30` `Endpoint` 加 `pub managed: bool`。`Settings::endpoint()`（`model_access.rs:94`）在來源為 `AnthropicBaseUrl` 時設為 `settings_env::source(ANTHROPIC_BASE_URL) == managed_settings_path()`，其他一律 `false`。
- `company()`：沒有設定 → `Off`。格式錯誤 → `Broken`。端點不是 managed 的 `ANTHROPIC_BASE_URL`，或不是 `https` → `Broken`：來源是 `OMMD_BASE_URL` 或 `model.endpoint` 時指出該設定；managed 有頂層 `ANTHROPIC_BASE_URL` 時指出應寫在 `env`。
- **關鍵防線：`access_at`（`model_access.rs:127`）第一行檢查 `company(endpoint)`，不是 `Off` 就回 `AccessDenied::Company(String)`。** 所有同步取得金鑰的路徑都經過這裡，漏改的呼叫處會報錯，不會送出使用者的金鑰。`endpoint_for_user_credential`、`resolve_key` 同樣處理。

自訂供應商（`acme/m1`、`chatgpt/…`）使用自己的端點與金鑰，不受影響。

### Commit D2：登入、保存、更新

`agent/src/auth/company/`（新目錄）：

```rust
// store.rs（約 120 行）：~/.ommd/company/account.json，目錄 0700、檔案 0600；暫存檔與鎖檔都在同一目錄，改名取代。
// 目錄是符號連結時拒絕寫入。remove() 只刪檔案，不刪目錄（見下方「沙箱隱藏」）。不放進 .credentials.json：舊版改寫時會丟掉，也與 SA-369 同改一檔
pub struct Saved { pub binding: Binding, pub token: String, pub refresh_token: Option<String>, pub expires_at: i64,
                   pub token_endpoint: String, pub subject: Option<String>, pub account: Option<String> }  // Debug 遮蔽
pub fn load(dir: &Path) -> Result<Option<Saved>>;   pub fn save(..);   pub fn remove(..) -> Result<bool>;
// login.rs（約 190 行）
pub struct Login { … }
impl Login {
    pub async fn start(idp: &IdpOidc, binding: &Binding) -> Result<Self, LoginError>;    // discovery → 監聽 → 組網址
    pub fn url(&self) -> &Url;   pub fn port(&self) -> u16;
    pub async fn finish(self, dir: &Path, pasted: impl Future<Output = String>) -> Result<Saved, LoginError>;
}
// refresh.rs（約 140 行）
pub async fn usable(dir: &Path, binding: &Binding, now: i64) -> Result<Saved, CompanyError>;
pub async fn after_rejection(dir: &Path, binding: &Binding, rejected: &str, now: i64) -> Result<Option<Saved>, CompanyError>;
pub enum CompanyError { NotSignedIn, Ended, Unreachable(String), Storage(String) }
```

登入規則：

- discovery：`<issuer 去掉結尾 />/.well-known/openid-configuration`；內容的 `issuer` 須與設定**完全相同**；取得的授權、token、JWKS 網址都須為 `https`。不跟隨轉址。
- 監聽 `127.0.0.1`。`redirectHost: localhost` 只影響送給 IdP 的網址。指定埠被占用 → 錯誤含埠號。
- 回呼：`state` 缺少、重複或不符 → 回 400，`KeepWaiting`。`error` → 失敗，錯誤碼經 `strip_terminal_controls` 並限長。
- `id_token`：`aud` 含 `clientId`、`exp`、`nonce`；有設 `issuer` 時檢查 `iss`；有 discovery 時驗簽章。演算法接受 `RS256` 與 `ES256`（`oauth/id_token.rs` 增加 EC P-256），`none` 與 `HS*` 拒絕。
- `access_token` 模式：回應有 `id_token` 就照樣檢查並取帳號名稱；沒有就略過。
- 到期時間：所送 token 的 `exp` → `expires_in` → 都沒有時，有 refresh token 就視為已到期（下次先更新），沒有就登入失敗。
- 全部通過才存檔。取消、逾時（5 分鐘，由呼叫端傳入）不寫檔，監聽隨 `Login` 結束而關閉。

更新規則：

- 剩餘 30 秒以內，或收到 401 才更新。以 `oauth/lock.rs` 鎖 `~/.ommd/.company.lock`，取得鎖後重讀檔案；別的行程已更新就直接使用。放在獨立 task 執行，呼叫端取消也會存完。
- 登入與登出也取同一個鎖，避免登出後被進行中的更新寫回。
- 回應沒有新 refresh token → 沿用舊的。
- `id_token` 模式但回應沒有 `id_token` → `Ended`。有的話檢查 `aud`、`iss`、`exp`，`sub` 須與登入時相同；不要求 `nonce`，不驗簽章（直接由 token 端點以 TLS 取得）。
- 400 且為 `invalid_grant` → 刪除紀錄，`Ended`。其他失敗 → 保留紀錄；token 尚未到期且不是因 401 觸發時照用，否則 `Unreachable`。
- 保存的 `Binding` 與目前不同 → `NotSignedIn`，不刪檔。

### Commit D3：送出

| 位置 | 改動 |
|---|---|
| `model/src/credential.rs` | `trait Credential` 加 `fn exclusive(&self) -> bool { false }`；`true`＝只送這個 Bearer |
| `model/src/anthropic/response.rs:26`、`anthropic.rs:354`、`model_limits.rs:113`、`moda.rs:162` | `exclusive` 時只設 `Authorization: Bearer`，不設 `x-api-key`。`max_tokens.rs:46`、`limits_for` 的 `api_key: Option<&str>` 改為 `Option<Auth<'_>>`（`struct Auth { token, exclusive }`） |
| `model/src/custom_headers.rs:48` | 加 `apply_exclusive(request)`：略過自訂的 `Authorization`、`x-api-key`，其他保留 |
| `agent/src/model_access/company.rs`（新，約 90 行） | `pub fn credential(settings, endpoint: Endpoint, with_setup_token) -> Arc<dyn Credential>`：`Off` → `Resolved(resolver(…))`；`Ready` → `Session`，`token()` 呼叫 `usable`、`renew()` 呼叫 `after_rejection`，並以 `api_error::remember` 登記遮蔽；`Broken` → 一律回錯 |
| `agent/src/model_access.rs:58、67` | `with_key_resolver(resolver(…))` 改 `with_credential(company::credential(…))`。所有 moda 用戶端都由這兩處建立，包括子代理、分類器、備援與 `moda_session` |
| `cli/src/startup.rs:46` `download_file` | 改用同一個 `credential` 取得 token；`exclusive` 時用 `apply_exclusive`。`:94` 的檢查改用下一列的函式 |
| `agent/src/model_access/company.rs` `pub fn start_problem(settings, interactive: bool) -> Option<String>` | `Off` → 現行 `model_access_or_setup_token` 的錯誤；`Broken` → 原因；`Ready` 且沒有紀錄或綁定不同 → 非互動時回未登入訊息，互動時 `None` |
| `cli/src/setup/endpoint_trust.rs:11` | `exit_if_blocked` 改用 `start_problem(settings, false)`；`check_session_start` 傳 `!args.print`。`setup.rs:439` 由互動啟動呼叫，傳入相同值 |
| `cli/src/commands/list_models.rs:40`、`interactive/model_command.rs:97` | 公司登入時略過 `api_key.is_some()` 檢查，直接 `list_models()` |
| `agent/src/tool/sandbox/credentials.rs:27` | 清單加 `.ommd/company`（整個目錄） |
| `agent/src/tool/sandbox/credentials.rs` `pub fn ensure_own_dirs(home: &Path)`（SA-366 若已加入就只加一筆） | 建立清單中屬於 ommd 的目錄（`.ommd/chatgpt`、`.ommd/company`），用 `oh_my_moda_config::env::ensure_dir_700`；已存在或是符號連結時不動，失敗時忽略。**由 `sandbox/bwrap.rs` 的 `prepare()` 在 `Credentials::for_command`（:157）之前呼叫** |

### Commit D4：命令與端到端測試

| 位置 | 改動 |
|---|---|
| `cli/src/commands/auth/company.rs`（新，約 130 行） | `pub(crate) async fn login(settings) -> Result<Finished>`：形狀同 366 的 `chatgpt::sign_in`，共用 `browser.rs`、`paste.rs`；印出 IdP 與閘道主機 |
| `cli/src/commands/auth/login.rs` `run` | 沒有 `--provider` 且 `company()` 不是 `Off` → 公司登入；此時有 `--method`、`--sso`、`--console` → 報錯。`--provider moda` → 報錯並說明。其他供應商照舊。新增隱藏旗標 `--organization-gateway`：`Off` 時報錯「須由 managed settings 提供 `inferenceIdpOidc`」 |
| 非終端機 | 公司登入不讀 stdin；沒有終端機時結束碼 1，指示在終端機執行 |
| `cli/src/interactive/auth_command.rs`（366）`sign_in` | 沒有參數且 `company()` 不是 `Off` → `company::login`。`paste.rs` 的取消鍵加入 `Esc` |
| `auth_command.rs` `sign_out`、`commands/auth/logout.rs` | 沒有指定供應商時，一併 `company::store::remove` |
| `cli/src/commands/auth/status.rs` | 加 `company`（`Off` 時不輸出）：`signedIn`、`account`、`expiresAt`、`gateway` 主機、`problem`。公司登入生效時 `loggedIn` 只看它；已到期且沒有 refresh token → `false` |
| `cli/src/interactive/status_view.rs:94、129` | `company()` 不是 `Off` 時加 `Gateway sign-in` 列：帳號或 `not signed in` |
| `cli/src/commands/doctor.rs:193` | `match` 補 `AccessDenied::Company` |
| `cli/src/setup/proxy_check.rs` `command_sends_requests` | `auth login` 在公司登入時會送請求 |
| `docs/usage.md:2982` | 重寫章節：設定範例、IdP 要登記的導回網址、SSH 轉送方式 |

訊息（中文，指令名稱照 ommd）：未登入「尚未登入公司閘道，請執行 `/login`，或在終端機執行 `ommd auth login`」；`Ended`「公司登入已結束，…」；`Unreachable`「無法更新公司登入，請檢查網路…」。

## 8. 安全條文與測試

### 條文對照

| 條文 | 負責的程式 | 測試 |
|---|---|---|
| 只讀 managed（252-02） | `idp.rs`；`Endpoint.managed` | T3、T4 |
| 格式錯誤不退回其他金鑰（252-02、06） | `Option<Value>`＋`access_at` | T5 |
| 端點只能是 managed 的 `https`（252-03、184-09） | `company()` | T4 |
| `state`、`nonce`、PKCE（252-04） | `oauth/attempt.rs`、`company/login.rs` | T6、T7 |
| 只送公司 token（252-05） | `exclusive`、`apply_exclusive` | T2 |
| 不得假登入（252-06、09） | PR-A；`auth/login.rs` | T1、T5 |
| 綁定不符不送出（252-07） | `usable` 比對 `Binding` | T11 |
| 同時更新只送一次（252-07） | `oauth/lock.rs` | T9 |
| 不寫 log（252-07） | `Debug` 遮蔽、`api_error::remember` | 所有案例共用檢查 |
| 舊 `Device` 不送出（252-10） | PR-A A2 | T12 |

### 測試工具

新檔 `tests/it/sa258_support.rs`：

- `Https`：由 `sa376_support::start` 改成可傳入處理函式，記錄每個請求的標頭與內容。
- `Idp`：discovery、授權、token、JWKS。**以 `rcgen` 的 P-256 金鑰在執行時簽 `ES256`**，因為 `nonce` 每次不同，不能用固定檔；也不必在 repo 放私鑰。cli 的 dev-dependency 加 `ring`（已在 `Cargo.lock`）。
- `RS256` 由 `id_token` 的既有單元測試與固定檔涵蓋。
- 環境用 `network_support::Sandbox`，設 `OMMD_MANAGED_SETTINGS_FILE` 與 `NODE_EXTRA_CA_CERTS`。**它固定帶 `OMMD_BASE_URL` 與 `OMMD_AUTH_TOKEN`**：前者以 `without` 移除，後者寫死在 `command()`，要對回傳的 `Command` 呼叫 `env_remove`。`OMMD_BASE_URL` 沒移除時，每個案例都會因端點不符而失敗，「不送出」的測試就會無條件通過。
- 登入用 PTY（`d217_support::Tui`、`d258_secret_echo/term.rs`），從畫面取網址後由測試扮演瀏覽器。
- 每個案例結束都檢查 stdout、stderr、debug log 不含任何發出的 token（AC-252-08、AC-184-33）。

### 案例

| # | AC | 步驟與預期 | 對照 |
|---|---|---|---|
| T1（PR-A） | 252-05 | `--method device`、`--device-code-flow` 各一次 → 結束碼 1、stderr 指向 `auth login`、沒有 `Authentication successful`、憑證檔逐位元不變、stub 0 個請求；`--help` 沒有該旗標 | `auth login --provider moda` 仍可用 |
| T2 | 252-01、02、184-27 | 登入後 `-p` → `G` 收到 `Bearer <id_token>`，沒有 `x-api-key`。同時設 `ANTHROPIC_API_KEY`、`OMMD_API_KEY`、自訂 `Authorization`／`X-Api-Key`／`X-Extra` → 只有 `X-Extra` 送出。`access_token` 模式 → 收到 access token | 拿掉 `inferenceIdpOidc` → 收到 API key，證明那些金鑰原本會送出 |
| T3 | 252-03、184-30 | `inferenceIdpOidc` 只在使用者設定，`--organization-gateway` → 結束碼 1，IdP 0 個請求，檔案不變；已保存的 token 不送出 | 移到 managed → 開始登入 |
| T4 | 184-28、29、31、32 | 已登入，端點分別移到啟動環境、使用者、專案、local；改成頂層鍵；移除；加 `OMMD_BASE_URL=E`；改 `http` → 都是結束碼 1，所有 stub 0 個請求。移除端點的案例在獨立網路命名空間執行，並監聽 `127.0.0.1:4000` | 端點在 managed `env` → 成功 |
| T5 | 252-04 | 缺 `clientId`、字串值、`access_token` 缺 `scopes`、`http` 的 `issuer`、埠 `0` → 登入與 `-p` 都是結束碼 1 並指出欄位；環境有 API key 也不送出。`--version` 照常 | 修正該欄位 → 開始登入 |
| T6 | 252-09 | 錯誤 `state` → 400，token 端點 0 個請求，仍在等待；其他路徑 → 404 | 接著送正確 `state` → 成功 |
| T7 | 252-10 | `nonce`、`aud`、`exp`、`iss`、簽章、`alg: none`、discovery 的 `issuer` 各錯一項 → 結束碼 1、沒有檔案 | 全部正確；`aud` 為含 `clientId` 的陣列 → 成功 |
| T8 | 252-11 | 指定埠被占用 → 訊息含埠號。`Ctrl+C`、`Esc` → 埠可再次綁定、沒有檔案。逾時以單元測試傳入短時間 | — |
| T9 | 252-06 | 把保存的 `expires_at` 改成過去，同時執行三個 `-p` → 更新端點 1 個請求，三個都用新 token | 剩 10 分鐘 → 0 次更新 |
| T10 | 252-06、07 | 已到期且沒有 refresh token；更新回 400；回 500 → 都是結束碼 1、`G` 0 個請求。400 後檔案刪除，500 後保留。`G` 回一次 401 → 更新後重送成功；一直 401 → 共 2 個請求後報錯 | 更新成功 → 新 token |
| T11 | 252-14 | 登入後改 `clientId`、閘道網址、`bearerTokenType` 各一次 → 未登入，0 個請求 | 改回原值 → 不必重新登入 |
| T12（PR-A） | 252-13 | 只有 `Device` 憑證 → 結束碼 1、stub 0 個請求、提示重新登入；`auth logout` 後移除 | 換成 `ApiKey` 憑證 → 送出 |
| T13 | 252-12 | `auth status` 有帳號與到期時間、沒有 token；登出後 `loggedIn: false`，`-p` 0 個請求；IdP 沒有收到撤銷請求 | — |
| T14 | 252-07 | `Tui`：未登入時啟動，送訊息 → 顯示要 `/login`，會話仍在；`/login` 完成後再送 → 成功；`/status` 有 `Gateway sign-in` | — |
| T15 | 252-05 | 已登入，讓模型呼叫子代理 → 子代理的請求也只帶公司 token；`acme/m1` → 只帶 `acme` 金鑰 | — |
| T16 | — | 沙盒內 `cat ~/.ommd/company/account.json` 與同目錄的 `.tmp-FAKE` → 讀不到 | `~/.ommd/` 下的一般檔案 → 讀得到 |
| T17 | — | 未登入、`~/.ommd/company` 不存在。沙盒命令執行中，測試在主機寫入 `account.json`（暫存檔改名）→ 命令始終讀不到 | 同一命令讀 `~/.ommd/` 下期間新增的一般檔案 → 讀得到（證明命令確實看得到主機的變化） |
| T18 | — | 已登入，執行中改名取代 `account.json` → 讀不到；登出後目錄仍在 | 同 T17 |

AC-252-06 寫 `expires_in: 1`；T9、T10 改寫保存的時間，不必等待，結果較穩定。

## 9. 需要 lead 決定

沒有回覆就照預設。

1. **「指定公司登入」用什麼旗標**：條文有這個情境（FR-252-06、AC-252-03），但沒有寫旗標。預設用 CC 的隱藏旗標 `--organization-gateway`。需要 pm 補進條文。
2. **綁定範圍**：預設照 CC，除了 `issuer`／`tokenUrl`、`clientId`，也綁閘道網址、`scopes`、`resource`、token 類型。比條文嚴。
3. **`offline_access`**：條文的 `appendOfflineAccess` 預設為 `true`，但 CC 在 `id_token` 模式且自訂 `scopes` 時不附加。預設照 CC 實測。需要 pm 確認。
4. **檢查比 CC 嚴**：`iss`、簽章等檢查照條文。IdP 的 discovery `issuer` 與設定不同時，CC 能登入而 ommd 不能。預設照條文，並在 `usage.md` 說明。
5. **PR-A 現在就派**：舊的字串格式從此不能登入。現行流程沒有綁定端點，也可能顯示假成功，預設不保留。

## 10. 發現的既有問題（不屬於本任務）

**SA-366 的 `~/.ommd/.chatgpt.json` 沒有列入沙盒的隱藏清單**（`agent/src/tool/sandbox/credentials.rs:27`）。檔案內有 access token 與 refresh token，沙盒內的命令讀得到。建議在 SA-366 合入前補一行，並加上與 T16 相同的測試。只讀過分支的程式，沒有實際執行。

## 11. 排除的方案

| 方案 | 理由 |
|---|---|
| 測試時允許 `http` 的 IdP | 正式執行檔會多一條放寬的路徑；自簽 CA 已足夠 |
| 比對端點網址是否等於 managed 的值 | 使用者可以設相同網址；REQ-184 要求依來源判斷 |
| 在每個送請求的地方各自檢查 | 容易漏；改由 `access_at` 統一拒絕 |
| 沿用 `KeyResolver`，在其中同步更新 | 會阻塞執行緒，也無法在 401 後重試 |
| 存進 `.credentials.json` | 舊版 ommd 改寫時會丟掉，且與 SA-369 改同一個結構 |
| 直接用 ChatGPT 的 `accounts.rs`、`refresh.rs` | 多帳號與撤銷的規則不同，共用後條件判斷更多 |

## 12. 建議執行的既有測試

`cargo test -p oh-my-moda-cli --test it <過濾字串>`：`d242_key_endpoint`（37）、`d245_invalid`（15，其中 `d245_invalid_proxy.rs`、`d245_invalid_all_proxy.rs` 的裝置碼案例在 PR-A 移除）、`sa376`（32）、`sa332`（8）、`d330_`（27）、`auth_status`（4）、`d258_secret_echo`（20）、`d116`（10）；SA-366 合入後加 `sa366_`。`cargo test -p oh-my-moda-model`、`-p oh-my-moda-config`、`-p oh-my-moda-agent auth` 全部。另跑 `python3 scripts/py/module_lint.py`。

## 附錄：沙箱隱藏（2026-12-31 追加）

以已部署的 ommd（`0.0.0-main.g2550f95e5`，Linux 7.0.0-56，bubblewrap 0.11.1）實測。程式與輸出在 `sandbox-hide/`；假金鑰、隔離 HOME、本機 stub。

| 情境 | 沙箱內的命令 |
|---|---|
| A 對照：檔案存在，沒有動作 | 讀不到 |
| B 檔案存在，執行中以改名取代 | **讀得到新內容** |
| B-對照：執行中原地覆寫 | 讀不到 |
| C 開始時檔案不存在，執行中建立 | **讀得到** |
| D 寫入後、改名前被 SIGKILL，留下的暫存檔 | **讀得到**，之後的每個命令都可以 |
| E 隱藏目錄（存在），執行中在目錄內改名取代 | 讀不到 |
| F 隱藏目錄，但開始時目錄不存在 | **讀得到** |
| G 隱藏目錄（存在但是空的），執行中寫入 | 讀不到 |

E、F、G 以 `denyRead` 指定目錄測試，與內建清單共用 `mounts.rs` 的 `Kind::Hidden`。

原因：隱藏是在路徑上掛載。改名取代會讓該檔案上的掛載失效；路徑不存在時 `mounts.rs` 不掛載。所以要同時做到兩點：

1. 隱藏整個目錄，暫存檔也在其中。
2. **沙箱啟動前目錄必須已存在，之後不得刪除或改名。** 只在登入時建立目錄不夠。
