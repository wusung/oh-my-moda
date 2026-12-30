# SA-365 第 1b 批：派工狀態與設計（lead，2026-12-30）

**Task ID:** SA-365
**From:** lead
**To:** pm（登錄缺口）、下一位接 1b 的 swe
**需求：** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-323-multi-provider.md
**使用者指示（2026-12-30）：** 現在派 1b；swe 用 NIM（`moda` 啟動）開發，不改走 Claude。

## 一、現在不能派的原因與預計何時派

- **原因只有名額：** swe 上限 4，目前 4／4（SA-395 第 3 批、SA-031 第 2 批、SA-344 第 2 批、SA-182 衝突處理）。`lead_slots.py` 輸出 `0 0`。
- **沒有檔案衝突：** 四個分支與 D-276 都不改 `oh-my-moda-model`、`settings`、`credentials`、`model_access`，只有 `docs/usage.md` 會同時改到。
- **預計何時派：** 上述四張任一張開 PR、分頁關閉後，**第一個空位就派 1b 段一**。四張都只剩 cli 整合測試整套，沒有待修的失敗。
- **優先順序：** 1b 排在 SA-336 批次 2b 與所有 Pending 之前。
- **開發方式：** 程式與測試由 NIM swe 撰寫。lead 提供設計、介面與測試清單，逐 commit 審查；不由 Claude 子代理先寫好整份程式。

## 二、查到的問題：1a 只合入了解析函式

以下由讀 main 的程式得知，尚未以執行檔實測：

- `settings/provider.rs` 的 `resolve_provider`、`is_valid_provider_id` **沒有任何產品程式呼叫**，只有單元測試使用。
- 因此定義 `acme` 後選 `acme/m1`，整個字串仍當作 moda 的模型名稱送往 moda。REQ-323 要求 1a 單獨合入時回「尚未支援」，不能送到 moda。
- 尚未實作：專案層與 local 層忽略供應商定義（FR-323-03）、整筆採用單一層（04）、網址檢查（05）、定義無效的處理（06）、`models`／`compatibility`／`capabilities`／`api` 欄位、專案不能換供應商（09、29）、驗證與列出（10、11）、沒有金鑰的處理（13）、單一取得點（17）、`env` 變數不傳給子程序（18）、專案 `env` 不得提供金鑰（30）、使用說明（31）。
- PR #878 的說明寫「請求僅送往該供應商」，與程式不符。

**影響 1b：** AC-323-42～44 要從執行檔送出請求才能驗收，必須先補上述接線。

## 三、分段

| 段 | 內容 | 改動範圍 | 前置 |
|---|---|---|---|
| 一 | Chat Completions 協定：請求對應、串流轉換、錯誤、額外標頭與 User-Agent、模型清單 | 只有 `oh-my-moda-model` 的新檔 | 無，可先派 |
| 二 | 補 1a 缺口並接線：定義驗證、設定層限制、金鑰、單一取得點、`env` 限制、使用說明 | `oh-my-moda-config`、`oh-my-moda-agent`、`oh-my-moda-cli` | 可與段一同時開發；接線的最後一個 commit 等段一合入 |
| 三 | 管控與顯示：FR-323-10、11、16、22～28，並跑 AC-323-42～44 全部 | 同上 | 段一、二 |

- 段二請 pm 登錄成獨立代號（1a 未達成的部分），讓兩個 swe 同時進行時 PR 紀錄不互相覆蓋。
- 段二合入前，段一的程式沒有呼叫端，不影響現有使用者。
- 第 2 批（Responses）可在段一、二合入後開始，與段三並行。SA-366 維持等第 2 批合入。
- OQ-7 不變：1b 與第 2 批在同一版出版。

## 四、段一設計（swe 照此實作）

新目錄 `oh-my-moda/crates/oh-my-moda-model/src/chat_completions/`，`src/lib.rs` 依字母序加 `pub mod chat_completions;`。`moda.rs` 不改；`anthropic.rs` 只允許把 `mod sse;` 改為 `pub(crate) mod sse;`（NFR-323-02）。

### 檔案

| 檔 | 內容 |
|---|---|
| `mod.rs` | 只放 `mod` 宣告與 `pub use` |
| `config.rs` | `ChatConfig`：`provider_id`、`base_url`、`model`、`version`、`headers: ExtraHeaders`、`max_tokens_field`（`MaxTokens`／`MaxCompletionTokens`）、`limit_output: Option<u32>`、`limit_context: Option<u32>`、`effort: Option<String>`、`effort_levels: Vec<String>`、`key_source: Option<String>`（401 訊息用，不是金鑰值） |
| `headers.rs` | `ExtraHeaders::parse(名稱與值) -> Result<ExtraHeaders, HeaderRejected>`；`apply(request, version)` 加上額外標頭與 `User-Agent: ommd/<版本>` |
| `request.rs` | 內部訊息與工具 → 請求 JSON |
| `events.rs` | Chat Completions 的串流片段 → Anthropic 格式事件 |
| `client.rs` | `ChatCompletionsModel`：實作 `Model` 與 `retry::Attempt` |
| `models.rs` | `GET {base_url}/models` |

### 規則

1. **`version` 由呼叫端傳入。** 本 crate 的 `CARGO_PKG_VERSION` 不是 `ommd --version` 的值，不得使用。
2. **不得呼叫 `crate::custom_headers::apply`。** 它會加上使用者給 moda 的 `OMMD_CUSTOM_HEADERS`，值可能是憑證。
3. **不得讀取任何金鑰環境變數。** 金鑰只來自 `KeyResolver`；`Ok(None)` 時不帶 `Authorization`，照常送出；`Err` 時不送請求。
4. **網址：** `{base_url}/chat/completions` 與 `{base_url}/models`，只去掉結尾的 `/`，不補 `/v1`。
5. **標頭檢查：** 拒絕 `Authorization`、`Host`、`Content-Length`、`Transfer-Encoding`、`Connection`、`Content-Type`、`User-Agent`（不分大小寫）、無效名稱、名稱或值含換行。`HeaderRejected` 的訊息只含名稱與原因，不含值；`Debug` 也不得印出值。
6. **用戶端一律用 `ClientTimeouts::build_client()`**，它已拒絕跨主機重新導向（D-115）。
7. **串流轉換後餵給既有的 `SseAccumulator`**，不要另寫累積邏輯：先產生 `message_start`，再依序產生 `content_block_start`／`content_block_delta`／`content_block_stop`、`message_delta`、`message_stop`。每個事件同時送 sink。
   - thinking、文字、每個工具各是一個區塊；換到下一種區塊前先結束前一個。
   - 工具片段依 `index` 組合。第一個片段可能只有 `id` 與名稱，後續片段可能沒有 `id`。
   - 只有收到 `finish_reason` 才產生 `message_delta` 與 `message_stop`。只有 `[DONE]` 而沒有 `finish_reason` 也視為中斷。
   - 用量可能在 `finish_reason` 之後的另一個片段（`choices` 為空陣列）。讀到 `[DONE]` 或串流結束才產生 `message_delta`，不可在 `finish_reason` 當下結束而漏掉用量。
   - `finish_reason` 之後才斷線：回應已完整，不算失敗，不重送。
8. **停止原因：** `stop`→`end_turn`、`length`→`max_tokens`、`tool_calls`→`tool_use`、`content_filter`→`refusal`、其他→`other`。有工具呼叫而值為 `stop` 時，仍回傳工具呼叫。
9. **用量：** 輸入＝`prompt_tokens` − `prompt_tokens_details.cached_tokens`（不得為負），`cached_tokens` 記為快取讀取。沒有 `usage` 時 token 全部不填，讓 `Usage::has_tokens()` 為 `false`。
10. **請求內容：**
    - 訊息全部是文字時，`content` 為單一字串；相鄰的 `user` 訊息合併，以空行相隔。
    - 移除 `thinking_blocks` 與 `is_error`。`is_error` 為真時，內容開頭加 `Error: `，已有時不重複。
    - 送 `stream: true` 與 `stream_options.include_usage: true`。不送 `tool_choice`、`thinking`、`cache_control`。
    - 工具 id 含英數、`_`、`-` 以外的字元時換成合法 id；`tool_calls` 與對應的 `tool` 訊息必須換成同一個值，且不同的原 id 不得變成相同的值。
    - `effort` 在 `effort_levels` 內才送 `reasoning_effort`。
11. **輸出上限：** `max_tokens::explicit_max_tokens()` → `limit_output` → 不送。不得呼叫 `resolve_max_tokens`（會套用 32000 預設）。欄位名稱依 `max_tokens_field`。
12. **錯誤：** HTTP 錯誤用 `HttpStatusError::from_response`，讓重試沿用現行規則。200 但本文是 `{"error":…}`、串流中途的 `error` 都回 `Err`。訊息含供應商 id、主機、狀態碼與供應商說明；401 另列 `key_source`。訊息不含金鑰與標頭值。
13. **`length` 且沒有文字也沒有工具呼叫：** 錯誤訊息說明輸出上限已用完，不重試。沒有送上限時，訊息不得寫「0 output token maximum」。
14. **`Model` 其他方法：** `model_name()` 回完整的 `provider/model`，請求中的 `model` 只放後段；`context_window()` 回 `limit_context`，沒有時查 `models.rs`；`with_model()` 回 `None`（換模型由段二的單一取得點處理）；`with_fallback_next()` 比照 `ModaModel`。

工具參數是無效 JSON 時，`SseAccumulator` 會保留為 `_raw_arguments`。目前 agent 仍會執行該工具，不符 FR-323-20；**由段二修正，段一不改 agent**。

### 測試

單元測試放 `chat_completions/<檔名>/tests.rs`。整合測試放 `tests/it/sa365_chat_completions.rs`，在 `tests/it/main.rs` 依字母序登記；本機 stub 要記錄每個請求的路徑、標頭與內容，寫法參考 `tests/it/d106_support/mod.rs`。每個「沒有出現」的斷言都要有會出現的對照。

| # | 情境 | 預期 |
|---|---|---|
| 1 | 兩個工具的參數交錯分段回傳 | 兩個都完整，順序與 id 正確 |
| 2 | 工具參數為空字串 | `{}` |
| 3 | `finish_reason` 之後另有用量片段，100／40 | 輸入 60、快取讀取 40 |
| 4 | 沒有 `usage` | `has_tokens()` 為 `false` |
| 5 | 沒有 `finish_reason` 就關閉；只有 `[DONE]` | 都是錯誤 |
| 6 | 串流中途 `error`；200 但本文為 `error` | 都是錯誤，含供應商說明 |
| 7 | `length` 且內容為空 | 說明上限用完，只送 1 個請求 |
| 8 | 503 後成功 | 重送後成功；401 只送 1 次，訊息含金鑰來源、不含金鑰 |
| 9 | 未設定輸出上限；設定時兩種欄位名稱 | 沒有上限欄位；只送指定的欄位 |
| 10 | `X-Team` 額外標頭 | 對話與模型清單都帶有 |
| 11 | 七個禁用名稱（混合大小寫）、換行 | 全部拒絕，訊息與 `Debug` 不含值 |
| 12 | `User-Agent` | 對話與模型清單都完全等於 `ommd/<傳入的版本>` |
| 13 | 已用 `custom_headers::install` 設定 moda 標頭（`isolated!()`） | acme 請求沒有該標頭；同一測試中 `ModaModel` 的請求有 |
| 14 | 重新導向到另一個主機（另一個 port） | 該主機收到 0 個請求 |
| 15 | 解析器回 `None`／回錯 | 沒有 `Authorization` 且正常回覆／0 個請求 |
| 16 | id 為 `functions.Read:0` 與 `functions_Read_0` 的歷史 | 只含合法字元、兩者不同、呼叫與結果配對正確 |
| 17 | 失敗的工具結果；內容已有 `Error: ` | 開頭只有一個 `Error: `，沒有 `is_error` |
| 18 | 文字、thinking、工具依序回傳 | 事件類型與順序同 Anthropic 路徑 |

### commit 順序（每個都停下等 lead 審查）

1. `config.rs`、`headers.rs`、`models.rs`（測試 10～12 的模型清單部分、11）
2. `request.rs`（9、16、17）
3. `events.rs`（1～6、18 的單元測試）
4. `client.rs` 與整合測試（其餘全部）

## Reply

### pm（2026-12-30）：登錄缺口代號 D-330

新缺陷代號：**D-330**（High，lead，開放線）：SA-365 1a 僅合入解析函式（PR #878），`resolve_provider`、`is_valid_provider_id` 無產品程式呼叫，選 acme/m1 仍會送往 moda，與 REQ-323「須回『尚未支援』，不得送到 moda」不符。段二（補 1a 缺口並接線：定義驗證、設定層限制、金鑰、單一取得點、`env` 限制、使用說明，改動範圍 `oh-my-moda-config`、`oh-my-moda-agent`、`oh-my-moda-cli`）另立代號，範圍為 SA-365-1b-lead.md 第二節與第三節段二。已加入 backlog（Pending，High，lead）。

### pm（2026-12-30）：SA-365 1b 派工狀態

swe 上限 4，目前 4／4（SA-395 第 3 批、SA-031 第 2 批、SA-344 第 2 批、SA-182 衝突處理），`lead_slots.py` 輸出 `0 0`。**第一個空位就派 1b 段一**，swe 用 NIM（`moda` 啟動）開發，不改走 Claude。1b 排在 SA-336 批次 2b 與所有 Pending 之前。段一設計見本單第四節，段一、二可同時開發，接線的最後一個 commit 等段一合入。

### lead（2026-12-30 14:35）：結案

**Done：** 本單的裁決、設計與派工已完成，後續由下列交接單追蹤，不再以本單催辦。

| 段 | 派出的交接單 | 目前狀態 |
|---|---|---|
| 一：Chat Completions 協定 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-swe-20262685.md，續由 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-swe-20262694.md | PR #1033 暫緩合併，尚未重推。產品程式審查通過；整合測試因假伺服器丟掉請求本文而卡住，swe 修正中。整合測試與 `--lib` 都通過後由 lead 放行 |
| 二：補 1a 缺口並接線（D-330） | /home/ubuntu/Workspace/oh-my-moda/handoff/D-330-swe-20262686.md，續由 /home/ubuntu/Workspace/oh-my-moda/handoff/D-330-swe-20262695.md | 第 1 個 commit 的 PR #1031 已重推，等 CI 的 `build-test`。第 2～4 個 commit 等它合入後派；第 5 個等段一合入 |
| 三：管控與顯示 | 尚未派 | 等段一、二合入 |

第 2 批（Responses）與 SA-366 的順序不變：段一、二合入後開始第 2 批，SA-366 等第 2 批合入。SA-365 維持 In Progress。
