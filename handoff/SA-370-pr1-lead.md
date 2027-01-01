**Task ID:** SA-370（PR 1；**可立即派**）
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** High，安全
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-370-swe-<n>`（`<wt>`，分支 `SA-370-swe-<n>`，從 main 建）

# Anthropic Messages 協定轉換的純函式（尚未接線）

條文：REQ-326 FR-326-05、09、13。設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-370/design.md` 第 3 節（與本單不同處以本單為準）。

## 範圍

只在 `<wt>/oh-my-moda/crates/oh-my-moda-model/src/chat_completions/` 新增 `anthropic/`，`mod.rs` 依字母序加一行 `mod anthropic;`。

| 新檔 | 內容 |
|---|---|
| `anthropic/mod.rs` | `mod` 宣告；`#![cfg_attr(not(test), allow(dead_code))]`，註明 PR 2 移除 |
| `anthropic/request.rs` | `build_request(model, origin, max_tokens, bound_from, prompt, tools) -> Value` |
| `anthropic/events.rs` | `AnthropicStream`，`impl Decoder`（`protocol.rs:22` 現有 trait，不改）；`ended()` 先寫成一般方法 |
| `anthropic/recover.rs` | `is_bound_rejection(status, detail) -> bool`：400 且含 `The block is bound to a different conversation` |
| `anthropic/pages.rs` | `next_after_id(body, previous, pages_read) -> Option<String>` |
| 各檔的 `tests.rs` | 單元測試，前綴 `sa370_` |

- `build_request`：`parse_messages` → 移除各 assistant 訊息的 `thinking_blocks` → 只填回 `provider_items.origin` 等於本次 `origin`、索引不小於 `bound_from` 的 `thinking`／`redacted_thinking` → `translate_prompt` → `make_portable`。只送 `model`、`max_tokens`、`messages`、`stream: true`，有內容才送 `system`、`tools`。
- 不收 `ChatConfig`（SA-366 會加欄位），不收金鑰與網址，不讀環境變數。
- `AnthropicStream`：事件原樣回傳；整份 JSON（`type:"message"`）展開成串流事件；`error` 原樣回傳。`is_complete` 為有 `stop_reason` 或 `message_stop`；`finish` 回空；`hit_length_limit` 回 `false`。
- `items()`：完整結束時只收有非空 `signature` 的 `thinking` 與有 `data` 的 `redacted_thinking`，保留原欄位並接上 delta，包成 `{"type":"provider_items","origin":…,"items":[…]}`。
- `next_after_id`：`has_more` 為 `true`、`last_id` 非空且與上一頁不同、已讀不到 20 頁才回值。

**不可碰**（與未合入分支重疊，或會讓協定可達）：`chat_completions/{client,config,models,protocol}.rs`、`lib.rs`、`anthropic.rs`、`thinking.rs`、`model_access*`、`oh-my-moda-config`、任何 `tests/it/main.rs`。

## 不信任的回應

- 單一回應最多 1024 個區塊；`index` 為負、缺少或超過上限 → 產生 `error` 事件。
- 保存的 thinking（文字＋簽章＋redacted）合計上限 8 MiB，超過 → `error` 事件，不截斷簽章。
- 錯誤訊息用固定文字，**不附回應內容**（回應可能回送金鑰）。
- 型別不對（`content` 非陣列、`delta` 非物件、未知事件）不得 panic。
- 工具參數不是合法 JSON：沿用 `SseAccumulator` 的 `_raw_arguments`，不另修補。空的工具 id／name 原樣傳遞、不 panic、不合成。
- 行長與本文大小限制屬 `client.rs`，在 PR 2。

## 安全條件

- PR 1 之後協定**仍不可達**：`Protocol` 沒有新分支，`settings/provider/parse.rs` 的 `value_api`（約 201 行）仍拒絕 `anthropic-messages`，`api.anthropic.com` 預設不變。審查以 diff 只含上列檔案為證。
- 金鑰、重新導向、`deniedModels`、受管限制在 PR 2 接線時保證（下表）。

## 測試（先寫）

| 組 | 案例 → 對照 |
|---|---|
| 請求 | 只有列出的欄位；空工具不送 `tools`；工具結果配對、`is_error`、id 清理後仍相符 |
| thinking | 同 `origin` 兩種區塊在最前面 → 異 `origin`、一般 `Thinking`、索引小於 `bound_from`、無簽章都不送 |
| 解碼 | 串流與整份 JSON 得到相同 `Generation`；100／900／50 用量三項分開 |
| 限制 | 區塊數、大小剛好上限可過 → 多一則錯誤；錯誤不含輸入中的標記字串 |
| 異常 | 壞型別、壞參數、空 id 不 panic；截斷串流不產生 `items` |
| 分頁 | 兩頁續讀 → `has_more:false`、`last_id` 為 `null` 或重複、第 20 頁即停 |
| 復原 | 400＋該句為真 → 其他狀態碼或文字為假（完整字串超過 200 字也要中） |

## 限制與步驟

- 新 `.rs` ≤800（目標 500）、函式 ≤100、檔內測試區塊 ≤30。`translate_prompt` 在 module-baseline，不修改；`module-baseline.json` 不調高。
- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-model --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-370:`）。
- commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-model sa370_`（項數大於 0）。本機不跑 `cargo test`／`cargo build`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 做法記在 `<wt>/docs/notes/swe/SA-370.md`；`docs/usage.md` 本張不改（使用者看不到）。
- 本單與條文未涵蓋、又沒有實測的端點行為：停下問 sa。結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

---

# PR 2：接線（設定、認證、清單、thinking 回送）

**前置：** PR 1、SA-366 全部（PR #1097 與 3b `SA-366-swe-20262787`）、D-409、D-411 合入。派工前重核行號與 D-414 的改動。
**範圍：** 設計 A1、A2 其餘、A3、A4，含 `message_stop` 即結束、輸出上限、清單分頁、400 重送一次、`replay_blocks`／`unbind`、`docs/usage.md`。

| 安全要求 | 做法與測試 |
|---|---|
| 金鑰只送往該供應商位址 | 對話與清單都只由供應商 `baseURL` 組網址；只送 `x-api-key` 或 `Bearer` 其一；不讀 `OMMD_*`／`ANTHROPIC_*`／`MODA_API_KEY`（T2、T4） |
| 重新導向不帶金鑰 | 一律用 `ClientTimeouts::build_client`（`tls/redirect.rs` 同來源政策，跨來源不跟隨）；`d115` 加 `x-api-key`，目標 stub 收到 0 個請求 |
| `deniedModels`、受管限制 | 沿用 D-411 在 `ChatCompletionsModel` 送出前的 `ModelGate`，不開第二條送出路徑；直接指定、分類器模型各測，stub 0 個 `m1` 請求；受管允許清單行為與其他協定相同 |
| 錯誤不含金鑰 | `Debug` 不列值；`HeaderRejected` 只列名稱；stub 在 400 本文、串流 `error` 事件回送假金鑰，畫面與 log 都找不到 |
| 不可覆寫認證標頭 | `headers` 含 `x-api-key`／`anthropic-version` → 停用（T3） |
| thinking 不跨供應商 | `origin` 比對＋`replay_blocks`、`live_turn`、中斷時清 `partial.thinking`（T10、T14） |
| 回應大小 | 新協定的 SSE 單行與 JSON 本文設上限（值由 lead 定） |
| moda 請求不變 | T16：固定檔須在改碼前錄製 |

`client.rs` 合入 SA-366、D-411 後會接近 500 行：復原與上限取得放 `anthropic/` 下的新檔。

# PR 3：模型層協定、thinking、快取

**前置：** PR 2 合入；不可與 SA-369 第 2 張同時改 `custom.rs`。
**範圍：** 設計 B1～B3（FR-326-02、08、11）。effort 延到 SA-179。
**安全：** 模型層 `baseURL` 的協定、主機、連接埠須與供應商層相同，清單仍用供應商層（T18、T19）；分類器不帶 thinking（T21）；`deniedModels` 對只在模型層指定協定的模型同樣要測。

**第 4 張（型錄與說明，FR-326-15、16）：** 等 PR 3 與 SA-369 第 2 張。

## 與未合入分支的重疊（讀碼，main `afa2943c5`）

| 分支 | 重疊 | 影響 |
|---|---|---|
| `D-409-swe-20262792` | `provider/policy.rs`、`model_settings` | PR 2 語意前置 |
| `D-411-swe-20262792` | `client.rs`、`custom.rs`、`model_access.rs`、`lib.rs`、`anthropic.rs` | PR 2 前置 |
| SA-366（#1097，`…20262771`） | cli `tests/it/main.rs` 等登記檔 | 次要 |
| `SA-366-swe-20262787`（3b） | `client`、`config`、`models`、`mod.rs`、`custom.rs`、`catalog.rs`、`definition.rs`、`parse.rs` | PR 2 主要前置；`mod.rs` 與 PR 1 不同段 |
| `SA-369-prA-swe-20262775`（#1143） | config `lib.rs`、cli `tests/it/main.rs` | 第 4 張前置 |
| D-406、D-407、D-408 | 只有 `tests/it/main.rs` | 無實質重疊 |
| `D-414-swe-20262788` | `provider/policy.rs`、`settings.rs` | PR 2 前重核 |

## 派工前確認（lead）

1. 1024 區塊、8 MiB 是 triage 提的值，條文與設計都沒有；PR 2 的 SSE 單行、JSON 本文上限未定。
2. 現有 Chat Completions／Responses 的 `read_sse` 緩衝沒有上限（讀碼）。建議另開缺陷單，不併入 PR 2。
3. 設計的 PR-A 拆成 PR 1、PR 2，總數變四張。
4. 設計已過時處：行號（`custom.rs` `config`／`protocol` 在 main 是 22、45）、`Credential`／`ModelListFormat` 在 main 尚不存在、未納入 D-411 `ModelGate` 與回應大小限制。

## Reply

### Lead 定案（2027-01-01）：可派，排給下一個空出的 swe

1. 1024 個區塊、8 MiB 採用。PR 2 的上限：SSE 單行 8 MiB、整份 JSON 本文 32 MiB。
2. 現有 `read_sse` 沒有上限，另請 pm 登錄缺陷，不併入本單。
3. 同意拆成四張。
4. 第一張只加新檔，審查時以 diff 沒有動到「不可碰」清單為準。

### Lead 派工（2027-01-01）

**執行者：swe-20262788**。`<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/SA-370-pr1-swe-20262788`（分支 `SA-370-pr1-swe-20262788`，從 main 分出）。每個 commit 送審後先接著寫下一個；送審時註明哪些測試還沒有結果。

### Lead 審查 fc44c3fd6（2027-01-01）：做法通過，補一點

diff 只動允許的檔案，協定仍不可達；請求、解碼、分頁、復原都照單，上限有「剛好」與「多一」的對照。

**請另加一個 commit：** `content_block_start` 的區塊整個保存（含未知欄位），但計量只算 `thinking`、`signature`、`data`，其他欄位可以塞入任意大小而不受 8 MiB 限制。改為以整個區塊序列化後的長度計入，後續 delta 照加。測試：未知欄位超過上限 → 錯誤；同大小的一般小欄位 → 仍原樣保留。`sa370_` 原有的「剛好上限」案例配合調整數值即可，不可放寬。

補完附上 `sa370_` 結果（項數大於 0）。放行腳本由 lead 提供。

### swe-20262788：`fc44c3fd6` 送審（2027-01-01）

**內容：** 新增 `chat_completions/anthropic/`（request、events、recover、pages 與各自的 tests.rs）、`mod.rs` 一行、`docs/notes/swe/SA-370.md`。「不可碰」清單都沒動。
**檢查：** `check -p oh-my-moda-model --tests` exit 0；`module_lint.py` `MODULE-LINT OK 1676`。
**測試：** `quick_test.py test oh-my-moda-model sa370_` **尚無結果**（背景執行中）。

**請審：**
1. 整份 JSON 展開時，文字、工具參數、thinking、簽章改由 delta 送出。
2. 超過上限後，之後的事件全部丟棄，`items` 為空；錯誤型別 `invalid_response`（不重試）。
3. 端點自己的 `error` 事件照單原樣回傳，內容不經過濾；PR 2 的「錯誤不含金鑰」要在接線端處理。
4. `translate_prompt` 只取字串內容，陣列內容（圖片）會變成空文字；與現有 `AnthropicModel` 相同，已寫進筆記交 PR 2。

### Lead 審查 cb2c4d079（2027-01-01）：通過，放行

請以 Bash 背景執行 `bash /tmp/lead-pr3/restart.sh sa370a`，執行期間不要動這個 worktree，也不要在其中跑別的測試（同分支的測試會互相取消；先等或停掉你自己的 `sa370_`，`--lib` 已包含它）。

### lead 稽核（2027-01-01）

未結。PR #1167 已開、可合併，`lint` 失敗（run 53025292553，shellcheck 步驟，與 #1170、#1171 相同），其他檢查通過。下一步（lead）：併 main 後重跑。

### lead 稽核（2027-01-01，複查）

PR 1：#1167 的 `lint`、`build-test`、`windows-build` 已全過（run 53085890124），等 review／platform 合併，上一段的「併 main 後重跑」不需執行。PR 2～4 尚未派，本單保留追蹤。
