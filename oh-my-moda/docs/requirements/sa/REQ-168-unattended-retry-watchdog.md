# 功能描述

ommd（oh-my-moda）作為以 `-p` 非互動模式被 agent／CI 驅動的 CLI，呼叫模型 API 時會遇到暫時性錯誤（429 速率限制、529 過載、5xx、連線中斷）與用量上限。無人值守場景下，一次 429 即終止整個 agent 任務，等同不可用。

現行行為（2026-12-22 核對 main）：

- `crates/oh-my-moda-model/src/anthropic/retry.rs`（D-048）：只重試 HTTP 503／529 與尚未輸出內容的 `overloaded_error` 事件，預設 2 次（等待 1s、2s，無抖動）。429、其他 5xx、連線錯誤、read timeout 都不重試。
- `crates/oh-my-moda-model/src/moda.rs`（OpenAI 相容路徑）：無任何重試。
- `HttpStatusError` 只保留狀態碼與回應本文前約 200 字，未保留 `Retry-After`。

本 REQ 分兩種模式：

| 模式 | 條件 | 條文 | 任務 |
|---|---|---|---|
| 預設重試 | 未啟用 `CLAUDE_CODE_RETRY_WATCHDOG` | FR-168-16～FR-168-25、AC-168-01、AC-168-18～AC-168-31 | D-106 |
| watchdog（選用） | 啟用 `CLAUDE_CODE_RETRY_WATCHDOG` | FR-168-01～FR-168-15、AC-168-02～AC-168-17 | SA-168 |

Claude Code 自 2.1.186 起提供 `CLAUDE_CODE_RETRY_WATCHDOG` 家族環境變數：無人值守（unattended）重試守望模式，涵蓋長等待重試、用量上限等待／放棄、組織額度耗盡立即失敗、529 退避參數化、串流重連上限等語意。本 REQ 規格化 ommd 對應實作。

範圍限定：

- **包含**：未啟用 watchdog 時的預設重試（D-106）；watchdog 啟用判定、重試／等待語意、usage-limit 等待與放棄、spend-limit 立即失敗、529 退避參數、串流重連上限、與 fast mode／in-process teammate 的交互條款、可觀測性。
- **不包含**：dynamic workflows（REQ-160）的 usage-limit pause 語意——已 PM 裁決改 fail-fast；本 REQ 不推翻（workflow `agent()` 不套用本 REQ 的 wait-out，裁決 OQ-4／OQ-6）。fast mode 本身（REQ-085）、權限模型（REQ-153）亦不在此定義。stream-json `retry` 事件型別不在 M2 範圍（OQ-8）。
- **實測前置**：FR-168-03／FR-168-06／FR-168-08 標記 **blocked-by OQ-3**（moda gateway 實測）；實測通過前不得實作、不得派工。

# Claude Code 行為（含來源）

逐字引文（皆出自 CHANGELOG.md，URL：https://code.claude.com/docs/en/changelog，2026-12-05 讀取；版本發佈日期取自 github.com/anthropics/claude-code releases API）：

- "Changed `CLAUDE_CODE_MAX_RETRIES` to cap at 15; for unattended sessions, use `CLAUDE_CODE_RETRY_WATCHDOG` instead" —— 2.1.186（2026-06-22）
- "`CLAUDE_CODE_RETRY_WATCHDOG` now raises the default retry count for non-capacity transient errors to 300 and lifts the cap of 15 on `CLAUDE_CODE_MAX_RETRIES`" —— 2.1.199（2026-07-02）
- "Persistent retry mode (`CLAUDE_CODE_RETRY_WATCHDOG`) now fails immediately on organization spend-limit and out-of-credits errors instead of waiting indefinitely for a reset" —— 2.1.239（2026-08-21）
- "Fixed agent teams: an in-process teammate's transcript losing messages, or going blank, during long API retry waits (e.g. under `CLAUDE_CODE_RETRY_WATCHDOG`) as retry notices evicted real messages" —— 2.1.260（2026-09-03）
- "Fixed fast mode under `CLAUDE_CODE_RETRY_WATCHDOG` failing the turn on a usage-credits limit, or retrying an overload at fast speed, instead of falling back to standard speed" —— 2.1.271（2026-09-14）
- "Fixed `CLAUDE_CODE_RETRY_WATCHDOG` sessions failing on the first 5xx or dropped connection after a run of 429/529 waits, and sleeping uncapped and silently on a long `Retry-After` from a 5xx" —— 2.1.281（2026-09-23）
- "Fixed unattended sessions (`CLAUDE_CODE_RETRY_WATCHDOG`) retrying for hours after a very long response stream failed; Claude Code now streams again, and gives up after three timeouts" —— 2.1.288（2026-10-02）
- "Added `CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS` environment variable to set a longer base delay for the backoff when retrying an overloaded (529) request" —— 2.1.292（2026-10-06）
- "Added `CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS` to limit how long unattended retry mode (`CLAUDE_CODE_RETRY_WATCHDOG`) waits out 429 and 529 errors" —— 2.1.295（2026-10-08）
- "Added `CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS` environment variable to set a longer maximum delay for the backoff when retrying an overloaded (529) request" —— 2.1.296（2026-10-09）
- "Added `CLAUDE_CODE_RETRY_WATCHDOG_MAX_USAGE_LIMIT_WAIT_MS` so unattended retry mode (`CLAUDE_CODE_RETRY_WATCHDOG`) ends a request at a usage limit that resets too far away instead of waiting" —— 2.1.301（2026-10-15）
- "Added `CLAUDE_CODE_RETRY_WATCHDOG_USAGE_LIMIT_RECHECK_MS` so unattended retry mode (`CLAUDE_CODE_RETRY_WATCHDOG`) notices a usage limit that was lifted before its reset" —— 2.1.305（2026-10-20）
- "Fixed Claude Code retrying requests the API marked not to retry, which could hold a turn for minutes or, in unattended retry mode (`CLAUDE_CODE_RETRY_WATCHDOG`), indefinitely" —— 2.1.311（2026-10-26）
- "Changed the maximum of `CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS` from 64000 to 300000" —— 2.1.323（2026-11-12）
- "Added `CLAUDE_CODE_RETRY_WATCHDOG_MAX_SUBAGENT_MODEL_LIMIT_WAIT_MS` so unattended retry mode can end a subagent's wait at some usage limits instead of sleeping until they reset" —— 2.1.336（2026-12-03）

【來源: https://code.claude.com/docs/en/changelog（2026-12-05 讀取）；日期取自 GitHub releases：v2.1.186=2026-06-22、v2.1.199=2026-07-02、v2.1.239=2026-08-21、v2.1.260=2026-09-03、v2.1.271=2026-09-14、v2.1.281=2026-09-23、v2.1.288=2026-10-02、v2.1.292=2026-10-06、v2.1.295=2026-10-08、v2.1.296=2026-10-09、v2.1.301=2026-10-15、v2.1.305=2026-10-20、v2.1.311=2026-10-26、v2.1.323=2026-11-12、v2.1.336=2026-12-03】

補充脈絡（PM 裁決後之定案，2026-12-05，詳見「裁決紀錄」）：

- `CLAUDE_CODE_RETRY_WATCHDOG` truthy 集合＝`1`／`true`／`yes`／`on`（ASCII case-insensitive）；falsy＝未設定、空字串、`0`／`false`／`no`／`off`；其餘任意值 → 啟動 fail fast（OQ-2）。
- 各等待上限／退避參數之預設值：changelog 未載；採 ommd 自訂保守預設（OQ-1，見下表），全數可 env 覆寫；此為 ommd 自訂值、非 CC 實測值，日後 CC 公布預設值時以 CC 為準再評估調整。
- "some usage limits"（2.1.336，subagent 限額）：以 per-model 為主（對齊變數名）；per-org／per-workspace 僅在 gateway 實測可分辨時納入（OQ-5）。
- watchdog 只作用於 API 重試層，不改變權限語意（`--permission-prompts`／trust／deny／plan mode）。
- "usage limit" 的機器可辨識訊號（HTTP status／error type／header）：未載；須 moda gateway 實測對齊（OQ-3）；spend-limit 與暫時性 usage-limit 無法區分時，一律按 spend-limit（立即失敗）處理。
- watchdog 是否套用於 teammate／subagent 各自的 API 呼叫：由各自進程的 env 決定（changelog 以 subagent 為粒度描述等待上限）。

## 預設重試（未啟用 watchdog）官方依據

以下皆 2026-12-22 讀取。來源代號：[E]＝https://code.claude.com/docs/en/errors （Automatic retries、Tune retry behavior）；[V]＝https://code.claude.com/docs/en/env-vars ；[G]＝https://code.claude.com/docs/en/llm-gateway-protocol （Response headers）；[M]＝https://code.claude.com/docs/en/model-config （Fallback model chains）。

| 項目 | 官方值 | 來源 |
|---|---|---|
| 預設重試次數 | 最多 10 次，指數退避 | [E][V] |
| `CLAUDE_CODE_MAX_RETRIES` | 預設 10，上限 15（2.1.186 起） | [E][V] |
| 529 提前停止 | 529 可能在用完次數前停止；例：以 API key 使用 Opus 時，第 3 個 529 即停止，有 fallback model 就切換 | [V] |
| 529 退避 | 起始 500 ms、上限 32000 ms（未設定環境變數時） | [E][V] |
| 其他錯誤的退避起始值與上限 | **官方未載明** | — |
| 隨機抖動 | **官方未載明** | — |
| `Retry-After` | 整數秒；至少等這麼久；未啟用 watchdog 時，值大於 60 就停止重試並立即顯示錯誤 | [G] |
| `Retry-After` 為 HTTP date 時 | 只要求 gateway 回整數秒；收到日期時的處理**官方未載明** | [G] |
| `x-should-retry` | `false`＝不可重試；`true`＝可重試（判斷依據之一） | [G] |
| 429 | 暫時性節流會重試；gateway 額度上限的 429 不重試 | [E] |
| 5xx、overloaded、請求逾時 | 在回應尚未串流前重試 | [E] |
| 只收到 thinking 時的伺服器錯誤或斷線 | thinking 已完成、文字與工具呼叫尚未開始：最多重試 2 次 | [E] |
| 連線中斷 | 尚未完成任何回應區塊前，以同樣退避重送 | [E] |
| 串流停滯（有標頭、無內容） | 最多重送 1 次 | [E] |
| 等不到回應標頭（first-byte deadline） | 重送後再次逾時就結束回合 | [E] |
| 已完成文字區塊或工具呼叫後的錯誤 | 不重送，避免重複執行工具 | [E] |
| TLS 憑證驗證失敗 | 大多不重試 | [E] |
| 401／403 | 只在憑證由 `apiKeyHelper` 提供時，重跑腳本後重試 | [E] |
| 400／404 的一般情形 | 未列在重試清單；另有數種針對特定 400 的改寫重送 | [E][G] |
| 429 與 fallback model | 速率限制與傳輸錯誤不觸發切換 | [M] |
| 重試中的提示 | `retrying in Ns · attempt x/y` 倒數 | [E] |
| 重試用盡後 `-p` 的結束碼、`-p` 是否印重試提示 | **上述頁面未載明** | — |

額度用盡與暫時性 429 的辨識欄位（非 Claude Code 文件，2026-12-22 讀取）：

- Anthropic API：額度上限也回 429 `rate_limit_error`；Messages API 另帶 `error.details.error_code` = `enforced_spend_limit_reached`，且沒有 `retry-after`。帳務問題為 402 `billing_error`。官方要求不要比對 `message` 文字。【來源: https://platform.claude.com/docs/en/api/errors 、https://platform.claude.com/docs/en/api/rate-limits 】
- OpenAI：帳務類錯誤的 `error.type` 可為 `insufficient_quota`，細項看 `error.code`；重試無法恢復。【來源: https://platform.openai.com/docs/guides/error-codes 】
- LiteLLM proxy：預算用盡時 `type` = `budget_exceeded`，狀態碼可設定，未取得時用 429。【來源: https://github.com/BerriAI/litellm main 分支 `litellm/proxy/auth/auth_exception_handler.py`、`litellm/proxy/_types.py`】本機部署的版本未實測。

# 使用者故事

- 作為以 `ommd -p` 於 CI 或腳本中驅動 agent 的使用者，當模型端回 429/529 或短暫 5xx 時，我要 ommd 依政策等待後自動重試，而不是立即以非零碼退出整個任務。
- 作為長時間無人值守運作的 agent，遇到用量上限時，我要 ommd 等待重置後繼續（可設定上限），或在等待過久時明確失敗，而不是永遠掛起。
- 作為組織管理員，當組織 spend limit／out-of-credits 時，我要請求立即失敗並給出明確錯誤，而不是無意義地等待永遠不會到來的重置。
- 作為 fast mode 使用者，usage-credits 耗盡時我要本回合以標準速度完成並明確降級，而非以 fast 速度重試被拒。
- 作為 in-process teammate 的使用者，長時間 API 重試等待不得清空或覆蓋 teammate 的既有 transcript。
- 作為 agent 驅動者，我要 `--debug` 輸出可看見每次等待的原因分類、已等待時長與上限，以便診斷卡住的任務。

# 功能需求 (FR)

## A. watchdog 模式（FR-168-01～FR-168-15）

FR-168-02～FR-168-15 只在 watchdog 啟用時適用；未啟用時依 B 節。

- FR-168-01：支援環境變數 `CLAUDE_CODE_RETRY_WATCHDOG`。truthy＝`1`／`true`／`yes`／`on`（ASCII case-insensitive）；falsy＝未設定、空字串、`0`／`false`／`no`／`off`；**其餘任意值 → 啟動 fail fast**，錯誤訊息列出合法集合（OQ-2）。未啟用時（falsy），採 B 節的預設重試（FR-168-16～FR-168-25）。
- FR-168-02：watchdog 啟用時，非容量性暫時錯誤（連線重置、5xx（含 529 以外之 5xx 與 429/529 之外可重試錯誤）、暫時性網路失敗）的預設重試次數上限為 300；`CLAUDE_CODE_MAX_RETRIES` 明示設定時覆寫之；watchdog 啟用時 `CLAUDE_CODE_MAX_RETRIES` 不再受 15 上限約束（對齊 2.1.186／2.1.199）。
- FR-168-03：（**blocked-by OQ-3**；gateway 實測通過前不得實作）對 API 明示標記不可重試的請求（如 400/`invalid_request_error`、或回應標頭指示不可重試——精確標記以實測為準），watchdog 不得重試，立即以上游錯誤返回（對齊 2.1.311）。
- FR-168-04：capacity 錯誤（429/529）採「等待後重試」而非立即失敗；等待總時長不得超過 `CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS`。預設值 **1800000**（30 分鐘；ommd 自訂保守值，非 CC 實測值，可 env 覆寫；OQ-1）。
- FR-168-05：529 指數退避參數化：`CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS`（base delay，預設 **1000**）與 `CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS`（cap，預設 **60000**；env 允許設至 300000，超過截斷並於 `--debug` 警告；OQ-1）可調整 529 退避序列（對齊 2.1.292／2.1.296／2.1.323）。
- FR-168-06：（**blocked-by OQ-3**；gateway 實測通過前不得實作）usage-limit 等待：遇 usage limit（含 reset 時間資訊）時，等待至 reset 後重試；若距 reset 超過 `CLAUDE_CODE_RETRY_WATCHDOG_MAX_USAGE_LIMIT_WAIT_MS`（預設 **3600000**＝60 分鐘；ommd 自訂，可 env 覆寫；OQ-1），結束本次請求並以明確錯誤返回（含 reset 時間），不無限等待（對齊 2.1.301）。
- FR-168-07：`CLAUDE_CODE_RETRY_WATCHDOG_USAGE_LIMIT_RECHECK_MS`（預設 **60000**；ommd 自訂，可 env 覆寫；OQ-1）設定時，ommd 以該間隔重新查詢 usage/limit 狀態；limit 提前解除即立即恢復請求，不等待原預估 reset 時間（對齊 2.1.305）。
- FR-168-08：（**blocked-by OQ-3**；gateway 實測通過前不得實作）組織 spend-limit／out-of-credits（永久性額度錯誤、非暫時性）→ 立即失敗、明確錯誤訊息、retry 計數為 0，不得進入等待（對齊 2.1.239）。**若 gateway 訊號無法區分 spend-limit 與暫時性 usage-limit，一律按 spend-limit 處理（立即失敗）**（OQ-3 裁決準則 c）。
- FR-168-09：subagent（in-process teammate／Agent tool 的子代理）遇 model 專屬 usage limit 時，等待上限為 `CLAUDE_CODE_RETRY_WATCHDOG_MAX_SUBAGENT_MODEL_LIMIT_WAIT_MS`（預設 **600000**＝10 分鐘；ommd 自訂，可 env 覆寫；OQ-1）；超過即結束該次等待，以明確錯誤／null 收尾該 subagent 呼叫，主對話不受影響（對齊 2.1.336）。「model 專屬」以 **gateway 可辨識之最細粒度**表述：per-model 為主；per-org／per-workspace 僅在 OQ-3 實測證明 gateway 可分辨時納入；無法分辨時不虛構粒度（OQ-5）。null 語意對齊 REQ-160 agent() 語義。
- FR-168-10：長回應串流（streaming）中途失敗時，最多重新串流 3 次後放棄並報錯（對齊 2.1.288）；重試不得向使用者重複輸出已串流部分（須冪等呈現或明確標示）。
- FR-168-11：一連串 429/529 等待之後遇到的第一個 5xx 或斷線，仍須依重試政策處理，不得直接失敗（對齊 2.1.281）；5xx 攜帶的 `Retry-After` 不得被無上限且無提示地 sleep——須受 `MAX_WAIT_MS`／內部上限約束並記 log。
- FR-168-12：fast mode 下遇 usage-credits limit：本回合降級為標準速度完成，不得以 fast 速度重試觸發同一限制（對齊 2.1.271）。**本 FR 為交互宣告：直接沿用 REQ-085 AC-085-04（usage-credits → 本回合降級標準速度、cooldown 後恢復），不新增 watchdog 專用分支**（OQ-9）。若實作發現 AC-085-04 降級路徑與 watchdog 等待互斥（如 429-wait 進行中觸發降級），停止該項實作並回報 SA/PM 另案裁決，不得自創語意。
- FR-168-13：watchdog 啟用期間，in-process teammate 的 transcript 不得因重試等待而遺失或清空；retry 通知不得擠出既有訊息（對齊 2.1.260；依賴 REQ-158）。
- FR-168-14：等待／重試事件必須可觀測：`--debug` log 記錄每次等待的原因分類（capacity／usage-limit／transient-5xx／stream-timeout）、已等待時長、剩餘上限、第幾次重試；不得記錄 prompt、憑證或回應內容。**M2 不新增 stream-json `retry` 事件型別；可觀測性僅走 `--debug` log**（OQ-8；理由：改 REQ-012 stream-json 輸出契約之波及面超出 M2 範圍；日後若有 SDK 消費者需求，走變更控制另案）。
- FR-168-15：watchdog 啟用不改變權限語意：`--permission-prompts`、trust、deny 規則、plan mode 之判定一律不受影響（watchdog 僅位於 API 呼叫層）。

## B. 預設重試（未啟用 watchdog；D-106）

標示「ommd 自訂」者為官方未載明而由本 REQ 決定的值，不得寫成 Claude Code 官方值。

- FR-168-16（次數）：未啟用 watchdog 時，可重試錯誤預設最多重試 **10** 次（不含首次請求）。`CLAUDE_CODE_MAX_RETRIES` 可覆寫，合法值為正整數，大於 15 時以 **15** 計；非數字、負數或 0 依 NFR-168-03 啟動即報錯。同一請求的所有錯誤類型共用這個次數。
- FR-168-17（可重試的錯誤）：下列錯誤在符合 FR-168-18 時重試：
  - HTTP 429，但額度用盡除外（FR-168-20）。
  - HTTP 408 與所有 5xx（含 500／502／503／504／529），以及串流中的 `overloaded_error`、`api_error` 事件。
  - 連線錯誤：連不上、連線逾時、連線重置、DNS 暫時失敗、回應未完整就中斷（含串流在 `message_stop` 前結束）。
  - read timeout（閒置逾時，`OMMD_MODEL_READ_TIMEOUT_SECS`）：每個請求最多重試 **1** 次，並計入 FR-168-16 的次數。
- FR-168-18（只在輸出前重試）：尚未收到任何文字或 tool_use 內容時才可重試；一旦收到，不得重送，直接回報錯誤。只收到 thinking 時仍可重試，但最多 **2** 次（ommd 自訂：官方的 2 次只適用於 thinking 已完成，本 REQ 對未完成者也用 2 次），且畫面不得留下重複的 thinking。非串流請求在完整解析回應前視為尚未輸出。
- FR-168-19（不重試的錯誤）：下列錯誤首次即回報：
  - HTTP 400／401／402／403／404，以及 408／429 以外的其他 4xx。`apiKeyHelper` 重跑後重試與針對特定 400 的改寫重送不在本 REQ 範圍，既有行為不變。
  - 任何帶 `x-should-retry: false` 的回應。`x-should-retry: true` 不會讓本條或 FR-168-20 的錯誤變成可重試（ommd 自訂）。
  - TLS 憑證驗證失敗。
  - 2xx 但本文無法解析。
- FR-168-20（額度用盡不重試）：429 符合下列任一欄位時視為額度用盡，不重試：
  - `x-should-retry: false`
  - `error.details.error_code` = `enforced_spend_limit_reached`
  - `error.type` 或 `error.code` = `insufficient_quota`
  - `error.type` 或 `error.code` = `budget_exceeded`

  只比對欄位值，不得比對 `message` 文字；須由完整回應本文解析，不得用截斷後的摘要。**無法區分時視為暫時性 429，照 FR-168-16 重試**：預設模式的次數與等待都有上限，誤判只會延後回報。此預設處理只適用於 B 節，不改變 FR-168-08 與 OQ-3 準則 (c) 對 watchdog 的裁決。
- FR-168-21（退避與抖動）：第 n 次重試（n 從 1 起算）的基準等待為 `min(500 ms × 2^(n-1), 32000 ms)`，再加上 0～25% 的均勻隨機抖動。529 的 500／32000 為官方值；套用到其他錯誤與抖動比例為 ommd 自訂。抖動只加不減，10 次重試的總等待為 159.5～199.4 秒，可撐過 30 秒冷卻。`CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS`／`CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS` 在預設模式暫不讀取，另案評估。
- FR-168-22（`Retry-After`）：可重試的回應帶整數秒 `Retry-After` 時：
  - 0～60：等待 `max(Retry-After, 基準等待)`，再加抖動（以該值的 0～25% 計），不得早於 `Retry-After` 重送。
  - 大於 60：停止重試，立即回報原錯誤，並在訊息中附上伺服器要求的等待秒數。
  - 不是非負整數（含 HTTP date）：忽略，改用 FR-168-21（ommd 自訂）。

  因此單次等待不超過 75 秒，預設 10 次的總等待不超過 750 秒。
- FR-168-23（提示與中斷）：每次等待都須顯示原因（例：HTTP 429）、等待秒數與次數，格式對齊 `retrying in Ns · attempt x/y`。互動模式顯示在工作中進度列；`-p` 寫到 stderr，不得寫入 stdout，也不得新增 stream-json 事件（OQ-8）。等待可立即中斷：互動模式按 Ctrl+C 或 Esc 取消該回合並回到輸入列；`-p` 收到 SIGINT／SIGTERM 時以非零碼結束。中斷後不得再送出請求。
- FR-168-24（用盡後）：重試用盡時回報最後一次的原錯誤（含狀態碼與端點訊息）與已重試次數；`-p` 結束碼非零（ommd 自訂）。須保留錯誤型別，讓 REQ-174 與 REQ-091 的分類不受影響。
  - 429 與傳輸錯誤用盡後，仍不得觸發 fallbackModel（REQ-174 FR-174-07 不變）。
  - 5xx／overloaded 且 fallback 鏈還有下一個模型時，同一模型最多重試 **2** 次就切換（ommd 自訂：參照官方「第 3 個 529 停止」的例子，並維持 D-048 現行次數），避免等完 10 次才切換。沒有下一個模型時用滿 FR-168-16 的次數。
- FR-168-25（適用路徑）：anthropic（`/v1/messages`）與 moda（OpenAI 相容 `/chat/completions`）兩條模型請求路徑都適用，且共用同一套分類與退避邏輯。主對話、subagent 與其他經由這兩條路徑的模型呼叫都適用；呼叫端若已有總時限，仍以該時限為準。workflow `agent()`（REQ-160，尚未實作）是否套用待 PM 裁決，不影響 D-106。

# 非功能需求 (NFR)

- NFR-168-01：重試／等待計數邏輯須以單元測試覆蓋（fake clock／mock transport）；不得依賴真實 sleep 或真實 API。
- NFR-168-02：嵌套重試（外層 turn 重試 × 內層串流重連）的計數器須一致，不得因各層各自計數導致無界迴圈；總嘗試次數有可證明的上界。預設模式下，單一請求最多送出 1＋重試上限次（預設 11、最多 16）；`/goal` 回合層的自動重試（REQ-091，最多 3 次）另計，兩層相乘仍為有限值。
- NFR-168-03：（已定案，OQ-7）所有 wait／retry 數值變數（`CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS`、`USAGE_LIMIT_RECHECK_MS`、`MAX_USAGE_LIMIT_WAIT_MS`、`MAX_SUBAGENT_MODEL_LIMIT_WAIT_MS`、`OVERLOADED_RETRY_BASE_DELAY_MS`、`OVERLOADED_RETRY_MAX_DELAY_MS`、`CLAUDE_CODE_MAX_RETRIES`）之值非數字、負數或 **0** → **啟動即報錯**，訊息含變數名、實際值、合法範圍；不得 clamp＋繼續、不得靜默忽略、不得 panic。理由：無人值守下「靜默用錯值」比「啟動即失敗」危害大；0 等於靜默退化為無等待。
- NFR-168-04：debug log 事件命名穩定（`retry.wait`、`retry.give_up`、`retry.resume`），供 agent 驅動除錯與 grep；無秘密外洩。
- NFR-168-05：watchdog 等待期間，consumer 端（TUI／stream-json）須維持可取消（Ctrl-C／SIGTERM 立即終止等待並以非零碼退出），不得因 sleep 不可中斷。
- NFR-168-06：不得在任何 log／錯誤訊息輸出 API key、usage 額度細節中的帳戶識別資訊。

# 驗收條件（可測試）

以下皆使用 fake clock + mock HTTP transport 驗證。AC-168-02～AC-168-17 為 watchdog 模式（SA-168）；AC-168-01 與 AC-168-18～AC-168-31 為預設重試（D-106）。

- AC-168-01：watchdog 未設定 + 首次 429（無 `Retry-After`）、第二次 200 → 重試 1 次後回合正常完成，共送出 2 個請求。
- AC-168-02：watchdog=1 + usage-limit 429（附 reset = now+5min）+ `MAX_USAGE_LIMIT_WAIT_MS=600000` → 等待至 reset 後自動重試並成功；期間有 `retry.wait` log。
- AC-168-03：同上但 `MAX_USAGE_LIMIT_WAIT_MS=60000` → 立即結束請求，錯誤訊息含 usage limit 與 reset 時間；無無限等待。
- AC-168-04：usage limit 於第 3 次 recheck 提前解除（mock 第 3 次回 200）+ `USAGE_LIMIT_RECHECK_MS=1000` → 於該 recheck 點恢復請求，不等原 reset。
- AC-168-05：組織 spend-limit／out-of-credits 錯誤 → 第一次即失敗；retry 計數 = 0。附加：gateway 訊號無法區分 spend-limit 與暫時性 usage-limit 時，同樣立即失敗、retry 計數 = 0（OQ-3 裁決準則 c）。
- AC-168-06：API 標記不可重試的 400 → 0 次重試，錯誤原樣上拋。
- AC-168-07：529 退避：`OVERLOADED_RETRY_BASE_DELAY_MS=1000`、`MAX_DELAY_MS=5000` → 觀察到的退避序列符合 base×2^n 並以 5000 封頂；`MAX_DELAY_MS=400000` → 截斷為 300000 並於 debug log 警告。
- AC-168-08：連續 429 等待後首個回應為 5xx → 仍按重試政策處理；5xx 帶 `Retry-After: 3600` → 不得無聲 sleep 3600s（須受 MAX_WAIT_MS 或內部上限約束，且有 log）。
- AC-168-09：串流中途 timeout 連續 3 次 → 放棄並報錯；第 2 次後成功 → 成功，且使用者端無重複輸出。
- AC-168-10：subagent 遇 model usage limit + `MAX_SUBAGENT_MODEL_LIMIT_WAIT_MS=X` → 等待超過 X 後該 subagent 終止並回報錯誤；主對話繼續。
- AC-168-11：fast mode + usage-credits limit → 本回合降級標準速度完成、fast 標記變灰、cooldown 後恢復（對齊 REQ-085 AC-085-04 語義；本 REQ 不另設 watchdog 專用分支）。
- AC-168-12：watchdog 長等待期間 in-process teammate transcript 訊息數不減少（對齊 2.1.260）。
- AC-168-13：watchdog 啟用 + permission deny 規則命中 → 仍 deny；`--permission-prompts` 行為不變。
- AC-168-14：`CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS=abc`（及 `=0`、負數、及 `CLAUDE_CODE_MAX_RETRIES=0`）→ 啟動即報錯，訊息含變數名、實際值、合法範圍；不 clamp、不靜默、不 panic（NFR-168-03 定案）。
- AC-168-15：`--debug` 輸出含每次等待的原因分類、已等待時長、上限、第幾次重試；grep 不到任何憑證字串；stream-json 輸出不含新增 `retry` 事件型別（REQ-012 契約不變）。
- AC-168-16：等待中送 SIGINT → 立即終止並以非零碼退出（<1s，fake clock 下驗證 sleep 被中斷）。
- AC-168-17：`CLAUDE_CODE_RETRY_WATCHDOG=ture`（typo）→ 啟動即 fail fast，訊息列出合法 truthy 集合（`1`／`true`／`yes`／`on`，ASCII ci）；`CLAUDE_CODE_RETRY_WATCHDOG=TRUE`／`Yes`／`ON` → 視為 truthy 啟用；`0`／`false`／`no`／`off`／空字串 → 不啟用（OQ-2）。

預設重試（watchdog 未設定）：

- AC-168-18（次數）：持續回 429 → 共送出 11 個請求後失敗；`CLAUDE_CODE_MAX_RETRIES=3` → 4 個；`=20` → 16 個。
- AC-168-19（`Retry-After`）：429 帶 `Retry-After: 30` → 30 秒前不重送，37.5 秒內重送；`Retry-After: 61` → 只送出 1 個請求，立即失敗，訊息含 61 秒；`Retry-After` 為 HTTP date → 依一般退避重試。
- AC-168-20（5xx 與連線錯誤）：500、502、504、連線重置各自在首次發生、第二次 200 → 回合正常完成。
- AC-168-21（read timeout）：首次 read timeout、第二次 200 → 正常完成；連續 2 次 read timeout → 共 2 個請求後失敗。
- AC-168-22（已輸出不重試）：收到文字後斷線、收到 tool_use 後收到 `overloaded_error` → 都只送出 1 個請求；文字不重複，工具不重複執行。
- AC-168-23（只有 thinking）：只收到 thinking 後斷線、第二次 200 → 正常完成，畫面無重複 thinking；持續如此 → 共 3 個請求後失敗。
- AC-168-24（不重試）：400、401、402、403、404、TLS 憑證驗證失敗，以及帶 `x-should-retry: false` 的 429 與 503 → 各只送出 1 個請求。
- AC-168-25（額度用盡）：429 本文分別帶 `error.details.error_code=enforced_spend_limit_reached`、`error.type=insufficient_quota`、`error.type=budget_exceeded` → 各只送出 1 個請求；該欄位位於本文 200 字之後時結果相同。429 本文只有 `message` 提到額度 → 視為暫時性並重試。
- AC-168-26（退避）：持續 503、無 fallback → 第 1～10 次等待各落在基準值的 100%～125%（基準 0.5、1、2、4、8、16、32、32、32、32 秒），總等待不少於 159.5 秒；不同亂數種子得到不同的等待序列。
- AC-168-27（30 秒冷卻）：端點在前 30 秒都回 429（無 `Retry-After`），之後回 200 → 回合正常完成。
- AC-168-28（提示）：等待期間，互動模式畫面與 `-p` 的 stderr 都有原因、秒數與 `attempt x/y`；`-p --output-format json` 的 stdout 仍是單一合法 JSON，stream-json 無新增事件型別。
- AC-168-29（中斷）：等待中送 SIGINT 或 SIGTERM 給 `-p` → 1 秒內以非零碼結束，且不再送出請求；互動模式等待中按 Ctrl+C → 1 秒內回到輸入列，程序不結束。
- AC-168-30（用盡與 fallback）：429 用盡 → 錯誤含 HTTP 429 與端點訊息，`-p` 結束碼非零，fallback 模型收到 0 個請求（既有測試 `fallback_not_triggered_on_429` 維持通過）。主模型持續 529 且有 fallback → 主模型收到 3 個請求後切換。
- AC-168-31（兩條路徑）：AC-168-01、18～21、24～26 對 anthropic 與 moda 路徑各執行一次，結果相同。

# 相依

- REQ-012-non-interactive（`-p` 非互動語義；watchdog 主要服務此場景）
- REQ-085-fast-mode（FR-168-12／AC-168-11 的降級路徑，直接沿用 AC-085-04）
- REQ-158-agent-teams（FR-168-13 in-process teammate）
- REQ-006-subagents／REQ-003-task-tool（subagent 執行環境，FR-168-09）
- REQ-160-dynamic-workflows（邊界：workflow `agent()` 的 usage-limit fail-fast 維持；wait-out 不套用，見下；REQ-160 不修訂）
- REQ-081-usage-command（usage/limit 狀態來源之一）
- REQ-174-fallback-model-chain（FR-168-24；429 不觸發 fallback 不變。REQ-174 OQ-7 另案評估的「無 chain 時重試同一模型」由本 REQ B 節承接）
- REQ-091-goal（回合層自動重試與暫停分類不變，見 NFR-168-02）
- REQ-153-permission-model（FR-168-15 不受影響）
- REQ-012 之 `--debug` 輸出管道（FR-168-14、NFR-168-04）
- moda gateway：429/529/usage-limit 的狀態碼與錯誤體透傳（OQ-3 實測，**FR-168-03／06／08 之前置**）

# 相關但不在本 REQ 範圍

- REQ-160-dynamic-workflows 的 usage-limit pause → fail-fast 裁決**不推翻**：watchdog wait-out 僅適用於一般 turn（`-p` 主對話）的 API 呼叫層；workflow `agent()` 維持 fail-fast。邊界再確認結果：REQ-160 **不修訂**；日後若要變更，須另案（含 PM 裁決＋REQ-160 修訂），不得在本 REQ 實作中夾帶（OQ-4／OQ-6）。
- stream-json `retry` 事件型別：M2 不新增（OQ-8）；可觀測性僅 `--debug` log。未來若有 SDK 消費者需求，走變更控制另案。
- REQ-162-otel-metrics：重試次數計入 telemetry 指標屬該 REQ 範疇。
- Fast mode 本體（REQ-085）、429→標準速降級實作為該 REQ 範圍；本 REQ 僅定義 watchdog 交互宣告。
- `CLAUDE_CODE_MAX_RETRIES` 的 CLI 旗標化、文件化屬 CLI 介面整備，另議。
- Bedrock／Foundry 等供應商特定的限額標頭差異不在此定義。

# 建議里程碑

**M2**（PM 裁決，2026-12-05）。M2 內順序：**SA-154 → SA-163 → SA-168**（不插隊；SA-168 於 SA-163 之後）。

D-106（預設重試）不受上述順序與下列前置限制，由 PM 改回 Pending 後即可排程。

**SA-168（watchdog）派工前置**（缺一不可）：
1. PM 裁決合入 main（`handoff/SA-168-pm-ruling.md`，commit `aa02761`）；
2. 本 REQ 依裁決修訂合入 main（本次修訂）；
3. **OQ-3 實測通過（僅 FR-168-03／06／08 需要）**；實測由 Lead 指派（需 moda 端配合或測試額度），報告落 `handoff/` 或 `docs/`，PM 依報告終裁；
4. Lead 排程。

# 裁決紀錄（2026-12-05，PM；原「開放問題」章節全部結案）

出處：`handoff/SA-168-pm-ruling.md`。

- **OQ-1 — 預設值**：採 ommd 自訂保守預設，全數可 env 覆寫，文件化為 ommd 自訂值（非 CC 實測值）；日後 CC 公布預設值時以 CC 為準再評估調整。
  | 變數 | 預設 | 說明 |
  |---|---|---|
  | `CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS` | 1800000（30 分） | 429/529 等待總上限 |
  | `CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS` | 1000 | 529 退避 base |
  | `CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS` | 60000 | 529 退避 cap；env 允許設至 300000（FR-168-05 不變） |
  | `CLAUDE_CODE_RETRY_WATCHDOG_USAGE_LIMIT_RECHECK_MS` | 60000 | usage-limit 提前解除偵測間隔 |
  | `CLAUDE_CODE_RETRY_WATCHDOG_MAX_USAGE_LIMIT_WAIT_MS` | 3600000（60 分） | usage-limit 等待上限 |
  | `CLAUDE_CODE_RETRY_WATCHDOG_MAX_SUBAGENT_MODEL_LIMIT_WAIT_MS` | 600000（10 分） | subagent model limit 等待上限 |
  不強制使用者明示（強制明示會使無人值守場景 lose-fail）；不沿用臆測的 CC 實測值。
- **OQ-2 — truthy 集合**：`1`／`true`／`yes`／`on`（ASCII case-insensitive）；falsy＝未設定、空字串、`0`／`false`／`no`／`off`；**其餘任意值 → 啟動 fail fast**，訊息列出合法集合。理由：`RETRY_WATCHDOG=ture` 這類 typo 若靜默視為 false，等同無保護裸跑。
- **OQ-3 — gateway 訊號（實測前置，非紙上裁決）**：FR-168-03／06／08 標記 blocked-by OQ-3；實測完成前不得派工實作。實測方式：對 moda gateway 實際觸發並擷取 429／529／usage-limit／spend-limit（out-of-credits）回應，記錄 HTTP status、error body 的 type/code/message、`retry-after` 與 `anthropic-ratelimit-*` 類標頭；比對 Anthropic 原生語彙是否同構透傳；實測由 Lead 指派，報告落 `handoff/` 或 `docs/`，PM 依報告終裁。裁決準則：(a) 同構 → FR-168-03/06/08 直接採 status＋error.type；(b) 不同構 → ommd 以 gateway 實測文件定義辨識表，SA 修訂 FR 後 PM 覆核；(c) **spend-limit 與暫時性 usage-limit 無法區分時，一律按 spend-limit 處理（立即失敗）**——無限等待一個永遠不會解除的額度錯誤，比提早失敗更糟。實測結果若顯示 gateway 完全無 usage-limit 訊號，FR-168-06／07 退化為「僅依 `retry-after`／reset 標頭等待」並由 SA 修訂 REQ 註明。
- **OQ-4 — workflow `agent()` 不套用 wait-out**：維持 REQ-160 fail-fast；watchdog wait-out 僅適用於一般 turn（`-p` 主對話）的 API 呼叫層。理由：wait-out 外延會推翻既有裁決且擴大 M2 範圍；確需等待的排程語意屬 dynamic workflows 的 pause 設計，不在本 REQ 範圍。
- **OQ-5 — 「some usage limits」範圍**：per-model 為主（對齊變數名 `MAX_SUBAGENT_MODEL_LIMIT_WAIT_MS`）；per-org／per-workspace 僅在 OQ-3 實測證明 gateway 可分辨時納入；無法分辨時 FR-168-09 以「gateway 可辨識之最細粒度」表述，不虛構粒度。
- **OQ-6 — 與 REQ-160 邊界再確認**：邊界不變：watchdog 位於 API 呼叫層、僅一般 turn 適用；workflow `agent()` 維持 fail-fast；**REQ-160 不需修訂**。日後若要改變，須另案（含 PM 裁決＋REQ-160 修訂）進行，不得在 REQ-168 實作中夾帶。
- **OQ-7 — 非法 env 值 → fail fast（不 clamp、不靜默）**：所有等待／重試數值變數（OQ-1 六個＋`CLAUDE_CODE_MAX_RETRIES`）之值非數字、負數或 0 → 啟動即報錯，訊息含變數名、實際值、合法範圍；不得 clamp＋繼續、不得靜默忽略、不得 panic。0 視為非法（0 次等待會靜默退化為現狀行為，違反明示性）。已寫入 NFR-168-03 定案。
- **OQ-8 — stream-json 不新增 `retry` 事件**：M2 不新增 `retry` 事件；可觀測性僅走 `--debug` log（FR-168-14／NFR-168-04）。理由：改 REQ-012 stream-json 輸出契約波及所有 SDK 消費者，M2 不擴範圍；AC-168-15 已足以驗收可觀測性。日後若有 SDK 消費者需求，走變更控制另案。
- **OQ-9 — fast mode 降級沿用 REQ-085 AC-085-04**：FR-168-12 視為「AC-085-04（usage-credits → 本回合降級標準速度、cooldown 後恢復）在 watchdog 啟用情境下仍適用」的交互宣告，**不新增 watchdog 專用分支**。若實作發現 AC-085-04 降級路徑與 watchdog 等待互斥（如 429-wait 進行中觸發降級），停止該項實作並回報 SA/PM 另案裁決，不得自創語意。

# 變更紀錄

- 2026-12-05 初版（SA；覆蓋 changelog 2.1.186／199／239／260／271／281／288／292／295／296／301／305／311／323／336；ommd 現況實測見文首）。
- 2026-12-05 依 PM 裁決修訂（SA-168 裁決，`handoff/SA-168-pm-ruling.md`）：OQ-1 預設值定案（寫入 FR-168-04/05/06/07/09）；OQ-2 truthy 集合與 fail fast（FR-168-01）；OQ-3 FR-168-03／06／08 標記 blocked-by＋spend-limit 無法區分時立即失敗（FR-168-08）；OQ-4／OQ-6 workflow `agent()` 不套用、REQ-160 不修訂；OQ-5 subagent 語意改為「gateway 可辨識最細粒度、per-model 為主」；OQ-7 NFR-168-03 定案為啟動 fail fast；OQ-8 明示 M2 不新增 stream-json `retry` 事件；OQ-9 FR-168-12 改為交互宣告；FR-168-09 OQ 引用編號修正（原誤引 OQ-6 → OQ-5）；AC-168-05/14/15 修訂、新增 AC-168-17；里程碑 M2（順序 SA-154 → SA-163 → SA-168）與派工前置四項；「開放問題」章節改為「裁決紀錄」。
- 2026-12-22 依 `handoff/D-106-clarify-sa.md` 修訂（D-106）：FR 分為 A. watchdog 模式與 B. 預設重試；FR-168-01 末句、FR-168-16、AC-168-01 由「不新增重試」改為對標 Claude Code 的預設重試；新增 FR-168-17～25、AC-168-18～31 與官方依據表；更新功能描述的過期現況（D-048 已有 503／529／overloaded 重試）；NFR-168-02 補預設模式的嘗試次數上界。OQ-1～OQ-9 未變更。
