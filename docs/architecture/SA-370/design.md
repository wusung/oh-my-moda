# SA-370：自訂供應商的 Anthropic Messages 協定（REQ-326）

作者：architect，2026-12-31。基準：main `a29c04576`，加上 SA-366 分支 `11fbb3778` 的 `Credential` 與 `ModelListFormat`。
依據：讀程式、型錄試算（`catalog_probe.py`、`probe-output.txt`）、2026-12-31 讀取的 Anthropic 官方文件。**沒有連線到 Anthropic，也沒有編譯 Rust。**
路徑省略 `oh-my-moda/crates/oh-my-moda-` 前綴；`cc/` 指 `model/src/chat_completions/`。`custom.rs`、`cc/client.rs` 的行號以 SA-366 分支為準，其餘以 main 為準。

## 1. 結論

- 在既有的 `cc/protocol.rs` 加第三種協定。重試、逾時、憑證、錯誤處理都沿用 `cc/client.rs`，**不改 moda 使用的 `model/src/anthropic.rs`**。
- 分三張 PR。PR-A 等 SA-366 全部合入；PR-B 等 PR-A；PR-C 等 PR-B 與 SA-369 PR-B。PR-B 與 SA-369 PR-B 都改 `custom.rs`，不可同時進行。
- **thinking 回送（FR-326-09）從第 2 批提前到 PR-A**，並新增一個條文沒有的「400 後去掉 thinking 重送一次」。原因見第 2 節。
- **effort（FR-326-10、AC-12）延到 SA-179。** 目前沒有 `--effort`，也沒有任何程式會填 `ChatConfig::effort`；AC-323-23 已有相同處理。

## 2. 文件查到、會影響設計的事實

| 事實 | 影響 |
|---|---|
| Claude 5 系列大多**沒有送 `thinking` 也會思考**，而且多數不能關閉 | PR-A 就會收到 thinking 區塊。工具迴圈中必須送回，不能等 PR-B |
| Opus 5.6、Sonnet 5.6、Fable 5.2 等會檢查 thinking 之前的 `system`、`tools`、訊息；**變過就回 400**：`The block is bound to a different conversation` | ommd 會在會話中改這些內容：MCP 說明與工具清單（`agent/src/loop_/mcp_refresh.rs:14、42`）、CLAUDE.md 重載（`claude_md_reload.rs:17`）、壓縮。沒有復原機制，會話會卡在 400 |
| 可以省略最舊的一段、最新的一段，或全部；**不可只抽掉中間的** | 復原時以「某一則之前全部不送」處理 |
| 官方建議只比對上面那句文字，錯誤沒有專用代碼 | 復原條件照此 |
| 另一種復原 `drop_block` 需要 `anthropic-beta` | FR-326-04 規定不送，所以不採用 |
| thinking 區塊在 `text`、`tool_use` 之前 | 直接放在 assistant 內容的最前面即可，不必記錄交錯順序 |
| 最上層 `cache_control` 有效，自動移到最後一個可快取的區塊 | FR-326-11 可照做 |
| 清單每頁預設 20 筆；`last_id`、`max_tokens`、`max_input_tokens` 可為 `null` | FR-326-13 照做 |

## 3. PR-A：協定、認證、清單、thinking 回送

### Commit A1：設定

| 檔案 | 改動 |
|---|---|
| `config/src/settings/provider/definition.rs:24` | 加 `pub const API_ANTHROPIC_MESSAGES: &str = "anthropic-messages";` |
| 同檔 `Compatibility` | 加 `#[serde(rename = "apiKeyHeader")] pub api_key_header: Option<ApiKeyHeader>`；`pub enum ApiKeyHeader { XApiKey, Bearer }`，序列化為 `x-api-key`、`bearer` |
| 同檔 | `impl ProviderSettings { pub fn api_name(&self) -> &str }`：有寫 `api` 就用它；沒寫時主機 `api.openai.com` → `responses`、`api.anthropic.com` → `anthropic-messages`、其他 → `chat-completions` |
| `parse.rs` `value_api` | 接受新值，錯誤訊息列出三個值 |
| `parse.rs` `parse_compatibility` | 解析 `apiKeyHeader`；其他值照 `maxTokensField` 的方式報錯 |
| `parse.rs` 新函式 `fn check_api(id: &str, ps: &ProviderSettings, notices: &mut Vec<String>) -> Result<(), String>` | 由 `parse_provider_entry` 在網址檢查之後呼叫。`api_name()` 是新協定時，`headers` 含 `x-api-key` 或 `anthropic-version`（不分大小寫）→ `Err`，只寫名稱；不是新協定而有 `apiKeyHeader` → 警告並忽略 |
| `agent/src/model_access/custom.rs:50` `protocol` | 改以 `provider.api_name()` 對應，刪除這裡的主機判斷 |

`custom.rs` 的 `headers()` 也要做同樣的名稱檢查：SA-369 之後，`baseURL` 可能來自型錄，解析設定檔時還不知道協定。

### Commit A2：請求、解碼、清單

`cc/anthropic/`（新目錄；`cc/mod.rs` 加 `mod anthropic;`）：

```rust
// request.rs（約 110 行）
pub(crate) fn build_request(config: &ChatConfig, prompt: &str, tools: Option<&[Value]>) -> Value;
// events.rs（約 130 行）
pub(crate) struct AnthropicStream { origin: String, blocks: BTreeMap<i64, Value>, stop_reason: Option<String>, stopped: bool }
impl AnthropicStream { pub fn new(origin: &str) -> Self }
impl Decoder for AnthropicStream { … }
```

`build_request`：

1. `parse_messages(prompt)`；每則 assistant 訊息的 `thinking_blocks` 先移除（A3 才填入自己的區塊）。
2. 序列化後交給 `crate::anthropic::translate_prompt`，再呼叫 `tool_call_id::make_portable`。
3. 只放 `model`、`max_tokens`、`messages`、`stream: true`；有內容時才放 `system`、`tools`（`translate_tools`；空清單不送）。
4. `max_tokens` = `explicit_max_tokens().or(config.limit_output).unwrap_or(DEFAULT_MAX_TOKENS)`。

`AnthropicStream`：

- `feed`：事件原樣回傳。端點回整份 JSON（`type: "message"`）時，展開成 `message_start`、各區塊的 `content_block_start`／`delta`／`stop`、`message_delta`、`message_stop`。`type: "error"` 原樣回傳，`SseAccumulator` 會轉成錯誤。
- `is_complete`：有 `stop_reason` 或 `message_stop`。`finish` 回空清單。`hit_length_limit` 回 `false`（`max_tokens` 一定有送，由 `acc.finish` 處理）。

| 位置 | 改動 |
|---|---|
| `cc/protocol.rs` `Protocol` | 加 `AnthropicMessages`，補齊每個 `match`；路徑 `messages`、上限欄位 `max_tokens` |
| `cc/protocol.rs` `Decoder` | 加 `fn ended(&self) -> bool { false }`；新協定在 `message_stop` 後回 `true` |
| `cc/client.rs` `read_sse` | 每行處理後 `chat.ended()` 就回傳；緩衝區是沒有換行的完整 `message_stop` 時也結束。`anthropic/sse.rs` 的 `is_message_stop` 改 `pub(crate)` 共用。不改的話，連線不關閉時會等到逾時（D-244） |
| `cc/config.rs` | `pub enum KeyHeader { #[default] Bearer, XApiKey }` 與欄位 `pub key_header: KeyHeader`；`Debug` 一併列出 |
| `cc/headers.rs` 新函式 `pub(super) fn authorize(request, config: &ChatConfig, key: Option<&str>) -> RequestBuilder` | 依 `key_header` 只送一種；沒有金鑰就都不送。協定為新協定時加 `anthropic-version: 2023-06-01`。取代 `client.rs` `request` 與 `models.rs` `request` 的兩處 `bearer_auth` |
| `cc/client.rs` `context_window` 欄位 | 型別改 `OnceCell<ModelLimits>`，欄位改名 `limits`；`parse_limits` 已同時回兩個上限，並把 0 與 `null` 當作沒有 |
| `cc/client.rs` 新函式 `async fn output_limit(&self) -> Option<u32>` | 其他協定回 `config.limit_output`。新協定：明確設定或 `limit_output` 有值就用；否則取清單的上限（最多等 `model_limits::FETCH_TIMEOUT`），以 `default_from_limits` 計算。**由 `generate_with_events` 在送出前呼叫**，結果經 `ChatAttempt` 傳給 `request`，寫入複製的 `config.limit_output` |
| `cc/models.rs` `list_models` | 新協定：`has_more` 為 `true` 且 `last_id` 有值時，以 `?after_id=` 續讀並合併 `data`。最多 20 頁；`last_id` 與上一頁相同就停。任一頁失敗即回錯，不回傳部分清單。`after_id` 用 `query()` 編碼 |
| `cc/client.rs` `max_tool_name_len` | 新協定回 `tool_name_limit::ANTHROPIC_MESSAGES` |
| `custom.rs:27` `config` | 填 `key_header`：新協定預設 `XApiKey`，`apiKeyHeader` 模型層優先於供應商層；其他協定固定 `Bearer` |

**與條文文字不同的一點：** 知道上下文、不知道輸出上限時，`default_from_limits` 用 `min(32000, 上下文／2)`。照字面固定送 32000，上下文 16K 的模型每次都會被拒絕。

### Commit A3：thinking 回送與復原

沿用 Responses 的 `ThinkingBlock::ProviderItems { origin, items }`：已會寫入會話檔、`--resume` 會讀回、不會進入 stream-json。

| 位置 | 改動 |
|---|---|
| `cc/anthropic/events.rs` `items()` | 完整結束時，若有 `signature` 不為空的 `thinking` 或有 `data` 的 `redacted_thinking`，回一個 `{"type":"provider_items","origin":"<供應商>/<模型>","items":[…]}`。區塊保留收到的所有欄位，只把 `thinking_delta`、`signature_delta` 接上。`client.rs` `finish` 已會呼叫 `items()` |
| `cc/anthropic/request.rs` `build_request` | `origin` 相同才取出 `items` 中的兩種區塊，寫回該訊息的 `thinking_blocks`，由 `translate_prompt` 放在最前面。一般的 `Thinking` 一律不送 |
| `model/src/thinking.rs` `pub fn is_bound(blocks: &[Value]) -> bool` | 有 `provider_items` 且其中含 `thinking` 或 `redacted_thinking` |
| `thinking.rs:158` `replay_blocks` | `is_bound` 時回空清單。**沒有這一行，換到 moda 後會送出 Anthropic 的 thinking 與簽章** |
| `cc/client.rs` `run_once` | 復原，見下 |
| `cc/client.rs` `ChatAttempt::send` 的 `partial` | 新協定時清空 `thinking`：中斷時沒有 `provider_items`，留下的區塊無法辨認來源 |
| `model/src/traits.rs` `Model` | 加 `fn binds_thinking(&self) -> bool { false }`；`ChatCompletionsModel` 在新協定時回 `true` |
| `agent/src/loop_/interrupted.rs:20`（`generate_once` 取得 `recorder` 之後） | 每次呼叫模型前 `recorder.set_thinking_bound(model.binds_thinking())` |
| `agent/src/history/live_turn.rs` `take_reply` | 上述旗標為 `true` 時不保留 thinking。`is_replayable()` 會濾掉 `ProviderItems`，只留下沒有來源的區塊 |
| `agent/src/history/compaction.rs` | `CompactionState` 加 `pub bound_until: usize`，壓縮時設為當時的總筆數；`commit_compaction` 與 `read_active_history` 都要設。`ActiveHistory::sent` 與 `history.rs:400` `snapshot` 對索引小於它的項目呼叫 `thinking::unbind` |
| `thinking.rs` `pub fn unbind(blocks: &mut Vec<ThinkingBlock>)` | `is_bound` 時清空整個清單；否則不動，moda 的歷史不受影響 |

復原：

```rust
/// 這個索引之前的訊息不送 thinking；複製的實例共用。
bound_from: Arc<AtomicUsize>
```

1. `build_request` 以 `ChatConfig::bound_from: usize` 得知起點，索引以 `parse_messages` 的結果計。
2. 錯誤是 HTTP 400，且 `HttpStatusError::detail` 含 `The block is bound to a different conversation`，且這次請求確實含有自己的區塊 → 把 `bound_from` 設為目前的訊息數，重送**一次**。
3. 用 `detail`，不可用 `snippet`：`snippet` 只有 200 字元，這句話可能被截斷。
4. 之後產生的區塊索引較大，仍會送出。`--resume` 後起點歸零，至多再多一次 400。
5. 其他 400 一律不重送。

### Commit A4：端到端測試與說明

`docs/usage.md:6603、6657` 補第三個協定；`parse.rs` 的可用值說明一併更新。測試見第 6 節。

## 4. PR-B：模型層協定、thinking、快取

### Commit B1：模型層的 `api`、`baseURL`

| 位置 | 改動 |
|---|---|
| `definition.rs` `ProviderModel` | 加 `api: Option<String>`、`#[serde(rename = "baseURL")] base_url: Option<String>` |
| `parse.rs` `parse_models`、`MODEL_KEYS` | `api` 用 `value_api`；`baseURL` 只檢查是字串，內容留到選用時判斷，否則會停用整個供應商 |
| `custom.rs` 新函式 `fn endpoint(provider: &ProviderSettings, model: &str) -> Result<Endpoint, String>` | `struct Endpoint { protocol: Protocol, base_url: String }`。模型層優先。**`baseURL` 先過 `check_base_url`，再比對協定、主機、連接埠（含預設埠）與供應商層完全相同**，不同就回錯並說明。模型層只寫 `baseURL` 時，協定沿用供應商層。由 `config` 呼叫 |
| `custom.rs` `endpoint` | 協定為新協定而供應商的 `headers` 含兩個禁用名稱 → 只有這個模型不可用 |
| `cc/config.rs` | 加 `pub list: Option<ListEndpoint>`；`pub struct ListEndpoint { pub base_url: String, pub protocol: Protocol, pub key_header: KeyHeader }`。`None` 時與請求相同 |
| `cc/models.rs` | 網址、認證、分頁都依 `list`。`custom.rs` `config` 在模型層有設定時填入供應商層的值 |
| `agent/src/model_access/catalog.rs:70` `check` | 在「寫在 `models` 內就回 `Ok`」**之前**呼叫 `custom::endpoint`，有錯就回錯。`switch` 與 `model_for` 已會處理 `build` 的錯誤 |

`check_base_url` 已由 `oh_my_moda_config::settings` 匯出。SA-369 的 `endpoint_of` 若已合入，比對就用它。

### Commit B2：thinking

| 位置 | 改動 |
|---|---|
| `definition.rs` `ReasoningCapability` | 加 `#[serde(rename = "type")] kind: Option<ReasoningKind>`；`enum ReasoningKind { Adaptive, Budget }`。`parse_reasoning`、`REASONING_KEYS` 同步 |
| `definition.rs` `Compatibility` | 加 `thinkingDisplay: Option<bool>`、`cacheControl: Option<bool>`（後者 B3 使用） |
| `cc/config.rs` | `pub enum ThinkingRequest { Adaptive { summarized: bool }, Budget(u32) }`、欄位 `pub thinking: Option<ThinkingRequest>` |
| `custom.rs` 新函式 `fn thinking(settings, provider, target) -> Option<ThinkingRequest>` | 使用者有開啟且 `supported` 為 `true` 才有值。開啟的判斷與 `reasoning_summary` 共用（`configured_budget`）。類型：模型層 → 供應商層 → `Adaptive`。`summarized` 預設只在主機為 `api.anthropic.com` 時為 `true`。由 `config` 呼叫 |
| `cc/anthropic/request.rs` | `Adaptive` → `{"type":"adaptive"}`，需要時加 `display: "summarized"`。`Budget(n)` → 呼叫 `thinking::apply_budget`（改 `pub(crate)`），沿用上下限與工具回合的檢查 |
| `cc/client.rs` `thinking_enabled` | 新協定回 `config.thinking.is_some()`（狀態列使用） |
| `traits.rs` `fn for_classifier(&self) -> Option<Arc<dyn Model>> { None }` | `ChatCompletionsModel` 在新協定時回去掉 `thinking` 的複本。**由 `agent/src/classifier.rs:150` 在 `model_for` 之後呼叫**，`None` 時用原本的模型。FR-180-15 規定分類器不帶 thinking，現在自訂供應商沒有這項處理 |
| `custom.rs` 兩則說明，各顯示一次，寫法仿 `chatgpt.rs` 的 `note_once` | `Adaptive` 且設了 `MAX_THINKING_TOKENS` 正數：預算不適用。使用者有開啟但 `supported` 不是 `true`：這個模型沒有標示支援 |

### Commit B3：快取

`cc/config.rs` 加 `pub cache_control: bool`；`custom.rs` `config` 填入（模型層 → 供應商層 → 主機為 `api.anthropic.com`）；`request.rs` 為 `true` 時在最上層加 `cache_control: {"type":"ephemeral"}`。只在新協定有效。

## 5. PR-C：型錄與說明文件

試算結果（與 SA-369 同一份資料）：

| 項目 | SA-369 | 加入本協定後 |
|---|---|---|
| 供應商 | 285 | 296 |
| 模型 | 7,927 | 8,311（多 384，與 SA-369 延後的數量相同） |
| gzip | 157,476 bytes | 164,058 bytes（上限 500 KB） |

- 9 個供應商使用本協定，與 FR-326-15 相同；`subq`、`xxapi` 也因模型層設定而有模型可用。
- 20 個供應商有模型層設定：142 個模型改用本協定、116 個改用 Responses、13 個改用 Chat Completions，94 個使用另一路徑（可與前者重疊）。
- 另一個主機的 22 個模型仍略過。

| 位置 | 改動 |
|---|---|
| `scripts/py/provider_catalog.py` | 規則照本目錄的 `catalog_probe.py`：模型列加 `api`、`baseURL`、`thinking`（只在為 `budget` 時寫） |
| `config/src/provider_catalog.rs` `Model` | 加 `api`、`base_url: Option<String>`、`budget_thinking: bool` |
| `config/src/settings/provider/connect.rs` `provider_model` | 帶出 `api`、`base_url`、`capabilities.reasoning.type`。使用者寫的欄位優先 |
| `custom.rs` | `endpoint`、`thinking` 改用 `settings.provider_model(id, model)`，不直接讀 `provider.models` |
| `docs/usage.md` | FR-326-16 的兩個範例與兩項聲明 |

`anthropic` 只能用 `ommd auth login --provider anthropic` 輸入金鑰；`ANTHROPIC_API_KEY` 依 FR-325-20 不使用。

## 6. 測試

模型 crate：新檔 `model/tests/it/sa370_anthropic.rs`，stub 沿用 `sa365_responses.rs` 的寫法。CLI：新檔 `cli/tests/it/sa370_{protocol,thinking,models}.rs`，沿用 `d330_support`。各自在 `main.rs` 依字母序登記。

| # | AC | 測試 | 對照（只差一個條件） |
|---|---|---|---|
| T1 | 01 | `baseURL` 含 `/x`，寫明 `limit` → 只有 `/x/messages`；端點回 404 → 報錯，仍只有這個路徑 | `api: "chat-completions"` → `/x/chat/completions` |
| T2 | 04 | 預設有 `x-api-key`，沒有 `authorization`；有版本標頭；沒有 `anthropic-beta` | `bearer` → 相反 |
| T3 | 05 | `X-Api-Key` 標頭 → 停用、stub 0 個請求、訊息不含值 | 同一設定改為 `chat-completions` → 可用 |
| T4 | 06 | 三個環境變數為假值、`acme` 沒有金鑰 → 任何標頭與內容都沒有這些值 | 設 `acme` 的 `env` → 只有該值 |
| T5 | 07 | 兩個工具呼叫，一個失敗 → 結果配對、`is_error` 正確 | 都成功 → 都不是 `true` |
| T6 | 08 | 清單兩頁，`m9` 在第二頁 → 可選用，`max_tokens` 8000 | 第一頁 `has_more: false` → 不可選用，且沒有第二個清單請求 |
| T7 | 08 | 清單的值為 0 → 32000 | 寫 `limit.output` → 用該值 |
| T8 | — | stub 送出 `message_stop` 後不關閉連線 → 5 秒內結束 | 沒有 `message_stop` 就關閉 → 報錯 |
| T9 | 11 | 回應含 `thinking`（內容為空、有簽章）、`redacted_thinking`、工具呼叫 → 下一個請求兩個區塊原樣在最前面 | 沒有簽章 → 不送 |
| T10 | 11 | 換模型、**換到 moda**、壓縮後 → 請求中搜尋不到簽章 | 沒有換 → 有 |
| T11 | 11 | `--resume` 且同一模型 → 仍含 | `--resume` 並換模型 → 不含 |
| T12 | — | 回一次綁定錯誤的 400 → 自動重送一次且不含區塊，使用者看不到錯誤；再下一輪只含新的區塊 | 其他內容的 400 → 不重送，只有 1 個請求 |
| T13 | — | 連續兩次綁定錯誤 → 共 2 個請求，然後報錯 | — |
| T14 | — | 串流到一半中斷回合，再換到 moda → 請求沒有簽章 | moda 自己的會話中斷 → 與修改前相同 |
| T15 | 13 | 100／900／50 → 三項分別記錄 | 缺快取欄位 → 0 |
| T16 | 15 | moda 的對話、thinking、工具各一輪，與**修改前在 main 錄下的固定檔**逐位元相同 | — |
| T17（PR-B） | 02 | `m1`、`m2` 兩種協定來回切換 → 路徑、格式、工具配對正確 | — |
| T18（PR-B） | 03 | `m2` 指到另一連接埠 → 該 stub 0 個請求，`m1` 正常 | 只改路徑 → 可用 |
| T19（PR-B） | 02 | 查詢 `m2` 的上下文 → 清單請求送到供應商層，用供應商層的認證 | — |
| T20（PR-B） | 09 | `adaptive`、`budget`、沒有標示三種 → 欄位正確；說明只出現一次 | 沒有開啟 thinking → 都沒有欄位、沒有說明 |
| T21（PR-B） | — | auto 模式的分類器請求沒有 `thinking` | 同一輪的主請求有 |
| T22（PR-B） | 10 | 單元測試 `custom::config`：`api.anthropic.com` → 兩個預設為 `true` | 其他主機 → `false`；明確設定 → 照設定 |
| T23（PR-C） | 14 | 腳本測試與快照內容：9 個供應商、模型層 `api`、沒有主機不同的模型 | — |

T16 的固定檔必須在開始修改前先錄，並在 PR 說明寫出錄製時的 commit。

建議 swe 跑的既有測試：`sa365_chat_completions`、`sa365_responses`、`sa366_credential`、`sa366_subscription`、`d115_redirect_key_guard`、`d330_*`、`sa365_*`、`d217_*`，以及 `thinking`、`compaction` 的單元測試。`d115` 要加一筆 `x-api-key`：跨主機重新導向時不得送出。

## 7. 安全條文對照

| 條文 | 負責的程式 | 測試 |
|---|---|---|
| 金鑰只送往供應商的主機（FR-326-02） | `custom.rs` `endpoint` | T18 |
| 不使用其他來源的金鑰（FR-323-12） | 沿用 `Settings::provider_key`；`authorize` 沒有金鑰時不送標頭，不讀環境變數 | T4 |
| 只送一種認證標頭（FR-326-03） | `headers.rs` `authorize` | T2 |
| 不可覆寫認證與版本標頭（FR-326-04） | `parse.rs` `check_api`、`custom.rs` `headers`、`endpoint` | T3 |
| thinking 只送回原供應商與模型（FR-326-09） | `request.rs` 比對 `origin`；`thinking.rs` `replay_blocks`；`live_turn.rs`；`partial` | T10、T14 |
| 錯誤與 `Debug` 不含金鑰（NFR-326-03） | `api_error::remember` 已由 `resolver` 呼叫；`HeaderRejected` 只含名稱 | T3、T4 |
| moda 請求不變（NFR-326-01） | `anthropic.rs` 不改；`replay_blocks`、`unbind` 只在 `is_bound` 時動作 | T16 |

## 8. 會改變的既有行為

- `api.anthropic.com` 沒寫 `api` 時，原本用 Chat Completions，改用本協定。
- 自訂供應商的 Responses 與 Chat Completions 請求不變。

## 9. 排除的方案

| 方案 | 理由 |
|---|---|
| 讓 `AnthropicModel` 支援自訂供應商 | 它會自動補 `/v1`、讀 moda 的額外標頭，也沒有 401 更新；容易影響 moda 請求 |
| 在 `ThinkingBlock::Thinking` 加 `origin` | 要改所有建立與比對的地方，舊版會話檔也要處理；`ProviderItems` 已有這個功能 |
| 只送進行中回合的 thinking | 可避免多數 400，但違反 AC-11 的 `--resume` 仍含，也會降低快取命中 |
| 送 `prefix_mismatch_behavior: "drop_block"` | 需要 `anthropic-beta`，相容端點也可能拒絕 |
| 固定 `system` 與 `tools`，更新改寫在最後 | 官方建議的長期做法，但牽涉所有供應商的主迴圈，應另立任務 |

## 10. 需要 lead 決定

1. **thinking 回送提前到 PR-A，並加入 400 復原。** 條文沒有復原這一段，請轉 pm 補。預設照本設計。
2. **effort 延到 SA-179**，AC-326-12 一併移過去（請轉 pm）。預設延後。
3. **輸出上限用 `min(32000, 上下文／2)`**，與 FR-326-06 的字面不同（請轉 pm）。預設照本設計。
4. **PR-C 等 SA-369 PR-B**，不是條文寫的「第 1 張」。只有 PR-A 時，快照的新欄位沒有程式使用。
5. **moda 路徑可能有同樣的 400，沒有查證。** `anthropic.rs` 也會送回 thinking，而且沒有復原。moda 若提供 Opus 5.6 這類模型，會話中途 MCP 工具變動就可能卡住。建議併入 SA-375 實測。
