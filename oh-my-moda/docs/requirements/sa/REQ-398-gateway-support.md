# REQ-398：閘道支援

**狀態：** 已採用（PM 2026-12-31）。**任務：** SA-372（SA-368 第 4 批）。OQ-1～4 全部照建議。
**前置：** REQ-323 1b。價格優先序與 REQ-397 一起看。
**來源（2026-12-31 讀取）：**
- https://code.claude.com/docs/en/llm-gateway-protocol.md （請求標頭）
- https://openrouter.ai/docs/guides/best-practices/prompt-caching.md 、https://openrouter.ai/api/v1/models
- https://docs.litellm.ai/docs/proxy/virtual_keys 、https://docs.litellm.ai/docs/proxy/model_management 、LiteLLM `proxy_server.py`（`/v1/model/info`）、`model_prices_and_context_window.json`
- https://opencode.ai/docs/console/go.md
- CC 2.1.357 實測（bwrap 斷網、假金鑰、loopback stub）：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-372/`

**相關：** REQ-323（FR-323-05、20、40、41）、REQ-325（`opencode-go`）、REQ-326（FR-326-11）、REQ-397。

# 功能描述
讓自訂供應商接上 LiteLLM、OpenRouter 這類閘道：讀清單裡的上下文與價格、換金鑰標頭名稱、加快取標記、送會話識別標頭。

# Claude Code 行為
- 文件："`x-claude-code-session-id`: A unique identifier for the current Claude Code session. Use it to aggregate all requests from one session without parsing request bodies"；子代理另有 `x-claude-code-agent-id`，巢狀時有 `x-claude-code-parent-agent-id`。
- 文件（模型探索）：逾時 3 秒，"any redirect is treated as failure so the credential can't leak to a redirect target"；失敗時退回快取。
- 實測（`out/headers.txt`、`custom.txt`、`nopersist.txt`）：每個 `/v1/messages` 都帶 `x-claude-code-session-id`，值是會話 UUID；resume 後相同；`--no-session-persistence` 每次是新的隨機 UUID；子代理帶同一個會話 id 加 agent id。`ANTHROPIC_CUSTOM_HEADERS` 設同名標頭**沒有**蓋掉它。
- OpenCode Go 文件：要求 "a stable session ID in `x-opencode-session` for each conversation"，並寫明認得 Claude Code 的原生標頭。
- `apiKeyHeader`、`discovery`、Chat Completions 的快取標記：CC 沒有對應功能，屬 ommd 自訂。

# 現況（main，2026-12-31）
原始碼中沒有任何會話識別標頭（搜尋 `x-claude-code`、`x-session` 無結果）。`ProviderSettings` 沒有本文的四個欄位。

# 功能需求（FR）

## 會話識別標頭
- **FR-398-01 送出的內容：** 只有三種隨機識別碼，沒有其他值：
  - 會話 id：ommd 的會話 UUID。不保存會話時用本次行程的隨機 UUID。
  - 子代理 id、上層子代理 id：隨機識別碼。
  - **不得**含或衍生自使用者名稱、電子郵件、帳號、主機名稱、作業系統、工作目錄、repo 或分支名稱、會話名稱、任務標題、`--from-pr`、檔案內容、提示文字、金鑰。不得以上述資料雜湊產生。
- **FR-398-02 Anthropic Messages 端點（moda 與 REQ-326 供應商）：** 照 CC，預設送 `x-claude-code-session-id`，子代理加 `x-claude-code-agent-id`、`x-claude-code-parent-agent-id`。主回合與輔助請求（壓縮、標題、分類器、`count_tokens`）都送；清單請求（`GET /v1/models`）不送（PM 2027-01-01，照 CC 2.1.358）。
- **FR-398-03 Chat Completions 與 Responses 供應商：** `providers.<id>.sessionHeader` 是標頭名稱；設了才送，值是會話 id，子代理相同。型錄的 `opencode-go` 預設 `x-opencode-session`。
- **FR-398-04 穩定：** 同一會話、resume、`/model` 切換後值不變；`/clear` 與 fork 是新會話，值改變。
- **FR-398-05 不可改寫：** `headers`、`ANTHROPIC_CUSTOM_HEADERS`、`OMMD_CUSTOM_HEADERS` 的同名值不覆蓋它。只送給該端點，重新導向到其他來源時不帶。

## 金鑰標頭名稱
- **FR-398-06：** `providers.<id>.apiKeyHeader`（字串）。設定後金鑰放在這個標頭，不送 `Authorization`。`apiKeyPrefix`（字串，預設空）接在金鑰前，例如 LiteLLM 的 `"Bearer "`。用在對話、清單與所有輔助請求。
- **FR-398-07：** 名稱不得是 `Host`、`Content-Length`、`Transfer-Encoding`、`Connection`、`Content-Type`、`User-Agent`，不得與 `sessionHeader` 相同；名稱或前綴含換行或不合法字元時，定義無效（FR-323-06）。值一律遮蔽；重新導向到其他來源時不帶。

## 快取標記
- **FR-398-08：** `compatibility.cacheControl: true`（供應商層或模型層，與 REQ-326 同一個鍵）時，Chat Completions 請求在 system 訊息最後一個文字區塊、最後一則 `user` 或 `tool` 訊息最後一個文字區塊加 `"cache_control": {"type": "ephemeral"}`。這兩則改用區塊陣列，其他照 FR-323-20。預設 `false`，請求與現行完全相同。
- **FR-398-09 用量：** 讀 `cached_tokens` 與 `cache_write_tokens`（或 `cache_creation_input_tokens`），寫入量依快取寫入單價計，並從一般輸入量扣除，不重複計算。
- **第 2 批補充（lead 採用，PM 2027-01-01）：**
  - 沒有 system 訊息時只標一處；目標訊息沒有非空文字區塊（只有圖片、空工具結果）時不標，不往前找。
  - `cacheControl` 非布林：該供應商停用並警告（比照 `maxTokensField`）。
  - 寫入量只取一個，依序 `prompt_tokens_details.cache_write_tokens`、同層 `cache_creation_input_tokens`、`usage.cache_creation_input_tokens`，不相加。

## 閘道清單
- **FR-398-10：** `providers.<id>.discovery`：`openai`（預設，現行行為）、`openrouter`、`litellm`。不認得的值警告並視為 `openai`。型錄的 `openrouter` 預設 `openrouter`。

| 欄位 | `openrouter`（`{baseURL}/models`） | `litellm`（`{baseURL}/model/info`） |
|---|---|---|
| 模型名稱 | `data[].id` | `data[].model_name` |
| 上下文 | `context_length` | `model_info.max_input_tokens` |
| 輸出上限 | `top_provider.max_completion_tokens` | `model_info.max_output_tokens` |
| 輸入、輸出單價（每 token） | `pricing.prompt`、`completion`（字串） | `input_cost_per_token`、`output_cost_per_token` |
| 快取讀、寫 | `input_cache_read`、`input_cache_write`、`input_cache_write_1h` | `cache_read_input_token_cost`、`cache_creation_input_token_cost` |

- **FR-398-11 驗證：** 只取上表欄位；其他欄位（含 `litellm_params`）不保存、不寫 log。負值（OpenRouter 有 `-1`）、非數字、null、換算後超過每 1M tokens 10000 美元、上下文不是正整數時，視為沒有該項。回應超過 10 MB 視為失敗。模型名稱輸出前過濾控制字元。
- **FR-398-12 查詢：** 啟動時只查**本次選用**的自訂供應商，在背景執行，逾時 3 秒，不跟隨重新導向，每個行程一次。結果存 `~/.ommd/cache/`（不含金鑰與標頭值）；失敗時用快取，沒有快取就照現行行為。第一個請求不等它。`--list-models`、`/model` 查詢時一併更新。
- **FR-398-13 優先序：**
  - 上下文與輸出上限：使用者 `limit` → 閘道清單 → 型錄 → 現行假設值。
  - 價格：managed `modelPricing` → 使用者 `cost` → 閘道清單 → 型錄 → 未計價。
  - 閘道清單的價格 `costBasis` 為 `list`，`/usage` 標示「閘道回報的價格，僅供估算」。`multiplier` 依 FR-397-11 套用。
- **FR-398-14 清單不放寬限制：** 清單中的模型仍受 `availableModels`、`deniedModels` 限制。

# 非功能需求
- NFR-398-01：沒有設定新欄位時，自訂供應商的請求與現行相同。
- NFR-398-02：清單查詢不讓首次輸入或 `-p` 的第一個請求變慢。
- NFR-398-03：`docs/usage.md` 說明會話識別標頭讓端點能把同一會話的請求歸在一起。

# 驗收條件（AC）
環境：隔離 HOME、本機 stub、假金鑰。啟動目錄、使用者名稱、會話名稱都含 `CANARY`。

| AC | FR | 內容（含對照） |
|---|---|---|
| 398-01 | 01、02 | moda stub 收到 `x-claude-code-session-id` 等於 `--session-id` 給的 UUID；所有標頭值不含 `CANARY`。子代理另有 agent id |
| 398-02 | 03 | `sessionHeader: "x-s"` → 有 `x-s`；不設 → stub 沒有任何會話標頭。`opencode-go` 不設也有 `x-opencode-session` |
| 398-03 | 04 | resume、`/model` 後值相同；`/clear`、`--fork-session` 後不同；`--no-session-persistence` 兩次不同 |
| 398-04 | 05 | `headers` 與 `OMMD_CUSTOM_HEADERS` 設同名 → 值仍是會話 id；跨來源 307 → 新主機沒有請求 |
| 398-05 | 06 | `apiKeyHeader: "x-litellm-api-key"`、`apiKeyPrefix: "Bearer "` → stub 在該標頭收到 `Bearer <假金鑰>`，沒有 `Authorization`。不設 → `Authorization: Bearer` |
| 398-06 | 07 | `apiKeyHeader: "Host"` → 供應商停用並警告，stub 無請求；所有輸出不含假金鑰 |
| 398-07 | 08 | `cacheControl: true` → 恰有兩個 `cache_control`，位置如 FR。`false` → 請求本體沒有該鍵 |
| 398-08 | 09 | 回應含 `cached_tokens: 100`、`cache_write_tokens: 50`、`prompt_tokens: 1000` → 一般輸入 850 |
| 398-09 | 10～13 | `openrouter` stub：`context_length` 123456、單價 `0.000002`／`0.000012` → 狀態列上下文 123456、1M／1M 的 `total_cost_usd` 14、`list`。`litellm` 同值結果相同。加 `cost` 或 `modelPricing` → 改用它 |
| 398-10 | 11 | 單價 `-1`、`"abc"`、`1` → 視為未計價；回應含 `litellm_params` 的 `CANARY` → 快取檔與 log 沒有 |
| 398-11 | 12 | stub 清單睡 10 秒 → `-p` 第一個對話請求在 1 秒內送出。307 → 目標主機無請求 |

# 開放問題（待 PM 裁決，附建議）

| OQ | 問題 | 建議答案 |
|---|---|---|
| OQ-1 | FR-398-02 超出「自訂供應商」範圍：moda 端點現在沒送 CC 的會話標頭 | **納入本項第 1 批**：對標 CC 的缺口，改動小；要分開也可另立代號 |
| OQ-2 | Chat Completions 供應商要不要預設送（OpenRouter 支援 `x-session-id`） | **不預設**（`opencode-go` 除外）：CC 沒有這類供應商；使用者可自己設 `sessionHeader` |
| OQ-3 | 快取標記的位置與數量；LiteLLM 是否接受 `tool` 訊息上的標記**未實測** | 兩個斷點；實作時以 stub 驗收，LiteLLM 實機標「未實測」 |
| OQ-4 | 價格相信閘道回報值，可能讓 `--max-budget-usd` 偏低 | 接受：閘道由使用者自己指定；要固定單價用 `cost` 或 `modelPricing` |

# 建議分批
1. 會話識別與金鑰標頭（FR-01～07）。2. 快取標記（FR-08、09）。3. 閘道清單（FR-10～14）。

# 變更紀錄
- 2026-12-31：初版（SA-372）。

# CC 2.1.358 實測：非 Messages 請求的會話標頭（SA-372；sa 2027-01-01，`docs/architecture/SA-372/`）

| 請求 | `X-Claude-Code-Session-Id` | `x-app` |
|---|---|---|
| `POST /v1/messages` | 帶 | 帶 |
| `POST /v1/messages/count_tokens` | 帶 | 帶 |
| `GET /v1/models`（`CLAUDE_CODE_ENABLE_GATEWAY_MODEL_DISCOVERY=1`） | **不帶** | 不帶 |
| `HEAD /api/hello` | 不帶 | 不帶 |

`ANTHROPIC_CUSTOM_HEADERS` 的自訂標頭：`/v1/messages`、`count_tokens`、`/v1/models` 都帶。同一互動會話的值與 `/status` 的 Session ID 相同。派工取值「清單請求不送會話標頭」與 CC 一致。

