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
| 預設重試後續 | 兩種模式；各條另註明 | FR-168-26～FR-168-29、AC-168-32～AC-168-48 | D-108、D-109、D-110（對應見 C 節） |
| watchdog（選用） | 啟用 `CLAUDE_CODE_RETRY_WATCHDOG` | FR-168-01～FR-168-15、AC-168-02～AC-168-17 | SA-168 |

Claude Code 自 2.1.186 起提供 `CLAUDE_CODE_RETRY_WATCHDOG` 家族環境變數：無人值守（unattended）重試守望模式，涵蓋長等待重試、用量上限等待／放棄、組織額度耗盡立即失敗、529 退避參數化、串流重連上限等語意。本 REQ 規格化 ommd 對應實作。

範圍限定：

- **包含**：未啟用 watchdog 時的預設重試（D-106）；watchdog 啟用判定、重試／等待語意、usage-limit 等待與放棄、spend-limit 立即失敗、529 退避參數、串流重連上限、與 fast mode／in-process teammate 的交互條款、可觀測性。
- **不包含**：dynamic workflows（REQ-160）的 usage-limit pause 語意——已 PM 裁決改 fail-fast；本 REQ 不推翻（workflow `agent()` 不套用 watchdog 的 wait-out，裁決 OQ-4／OQ-6；只套用 B 節預設重試，見 FR-168-25）。fast mode 本身（REQ-085）、權限模型（REQ-153）亦不在此定義。stream-json 的重試事件 `system/api_retry` 由 D-110 處理（FR-168-29），不屬 D-106 與 SA-168。
- **實測前置**：OQ-3（moda gateway 實測）是**整個 SA-168** 的前置（PM 2026-12-22）；實測通過前，A 節不得實作、不得派工。FR-168-03／06／08 的 blocked-by 標記保留。B、C 節不受此限（FR-168-29 的 `usage_limit` 除外）。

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
- 各等待上限／退避參數之預設值：2026-12-05 時 changelog 未載，曾採 ommd 自訂值；官方文件現已公布，2026-12-22 起改採官方值（裁決紀錄 OQ-1）。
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

watchdog 與後續項目的官方依據（2026-12-22 讀取；代號同上，另 [H]＝https://code.claude.com/docs/en/headless ）：

| 項目 | 官方值 | 來源 |
|---|---|---|
| `CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS` | 未設定時等待無上限；須為正整數；時間用完後，下一個 429／529 結束請求 | [E][V] |
| `CLAUDE_CODE_RETRY_WATCHDOG_MAX_USAGE_LIMIT_WAIT_MS` | 預設無上限；reset 時間超過上限時請求立即失敗 | [E] |
| `CLAUDE_CODE_RETRY_WATCHDOG_MAX_SUBAGENT_MODEL_LIMIT_WAIT_MS` | 預設無上限；與前一項同時設定時取較小值 | [E] |
| `CLAUDE_CODE_RETRY_WATCHDOG_USAGE_LIMIT_RECHECK_MS` | 未設定或超出 60000～10800000 時不檢查 | [E][V] |
| `CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS` | 預設 500；合法範圍 500～32000；其他值視為未設定 | [V] |
| `CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS` | 預設 32000；合法範圍 32000～300000；其他值視為未設定 | [V] |
| 529 退避兩個變數的適用範圍 | "Has no effect when `CLAUDE_CODE_RETRY_WATCHDOG` is set to `1`, or when the rejected request was sent in fast mode"；MAX_DELAY："Has no effect in the same cases" | [E] |
| watchdog 啟用時 429／529 的退避數值 | **官方未載明** | — |
| 5xx 的 `Retry-After` 在 watchdog 下的等待上限 | 2.1.281 只寫已修正無上限等待；數值**官方未載明** | changelog |
| 三個等待上限變數與 `CLAUDE_CODE_MAX_RETRIES` 的無效值處理 | **官方未載明** | — |
| 連線中斷且尚無任何區塊完成（含 thinking） | 以同樣退避重送，"even if some text had already started streaming" | [E] |
| 重送時已顯示的部分文字如何處理 | **官方未載明** | — |
| 已完成文字區塊或工具呼叫，或 thinking 完成後已開始其一，之後中斷 | 不重送；保留已完成內容，從已完成的工具呼叫繼續回合，並顯示 `… The response above may be incomplete.` | [E] |
| 同上，只有文字、沒有工具呼叫 | 互動模式：使用者回覆 `continue`。非互動模式主對話與 subagent：自動從部分輸出繼續，用完次數才顯示通知；次數**官方未載明** | [E] |
| 模型已完成回應後才中斷 | 保留完整回應，回合正常結束 | [E] |
| 通知在 `-p` 的位置 | text：最後一段文字，後接通知；json／stream-json：放在 `result` 欄位 | [E] |
| stream-json 的重試事件 | 可重試的錯誤在重試前送出 `system/api_retry` 事件，欄位見 FR-168-29 | [H]（Handle API retries） |
| `error` = `overloaded` | API 回 529 時的 `api_retry` 事件；額度 429 為 `rate_limit` | https://code.claude.com/docs/en/agent-sdk/typescript （SDKAssistantMessageError） |
| subagent 的重試進度 | 另以 `tool_progress` 事件的 `subagent_retry` 欄位提供 | 同上（SDKToolProgressMessage） |
| 連線錯誤、逾時、408、一般 5xx 對應的 `error` 值 | 只列出可能值，逐項對應**官方未載明** | — |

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
- FR-168-04：capacity 錯誤（429/529）採「等待後重試」而非立即失敗；每個請求的 429／529 等待總時長不得超過 `CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS`；**未設定時無上限**（官方值；OQ-1）。時間用完後，下一個 429／529 結束請求並回報原錯誤。無上限不適用於額度用盡：FR-168-08 仍立即失敗。
- FR-168-05：watchdog 啟用時，429／529 每次重試的等待沿用 FR-168-21 的公式與固定值（500 ms 起、32000 ms 封頂、加 0～25% 抖動；官方未載明 watchdog 下的數值，此為 ommd 自訂）；有 `Retry-After` 時不得早於該秒數重送，且大於 60 秒也不停止重試，只受 FR-168-04 限制。`CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS`／`CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS` **在 watchdog 啟用時無作用**（官方原文見依據表），改屬預設重試模式（FR-168-26）。
- FR-168-06：（**blocked-by OQ-3**；gateway 實測通過前不得實作）usage-limit 等待：遇 usage limit（含 reset 時間資訊）時，等待至 reset 後重試；若距 reset 超過 `CLAUDE_CODE_RETRY_WATCHDOG_MAX_USAGE_LIMIT_WAIT_MS`，立即結束本次請求並以明確錯誤返回（含 reset 時間）（對齊 2.1.301）。**未設定時無上限**，等到 reset 為止（官方值；OQ-1）。
- FR-168-07：`CLAUDE_CODE_RETRY_WATCHDOG_USAGE_LIMIT_RECHECK_MS` 合法範圍為 **60000～10800000**；**未設定時不檢查**（官方值；OQ-1），無效值依 NFR-168-03 視為未設定。設定時，ommd 以不短於該值的間隔重新查詢 usage/limit 狀態；limit 提前解除即立即恢復請求，不等待原預估 reset 時間（對齊 2.1.305）。
- FR-168-08：（**blocked-by OQ-3**；gateway 實測通過前不得實作）組織 spend-limit／out-of-credits（永久性額度錯誤、非暫時性）→ 立即失敗、明確錯誤訊息、retry 計數為 0，不得進入等待（對齊 2.1.239）。**若 gateway 訊號無法區分 spend-limit 與暫時性 usage-limit，一律按 spend-limit 處理（立即失敗）**（OQ-3 裁決準則 c）。
- FR-168-09：subagent（in-process teammate／Agent tool 的子代理）遇 model 專屬 usage limit 時，等待上限為 `CLAUDE_CODE_RETRY_WATCHDOG_MAX_SUBAGENT_MODEL_LIMIT_WAIT_MS`；**未設定時無上限**，與 `CLAUDE_CODE_RETRY_WATCHDOG_MAX_USAGE_LIMIT_WAIT_MS` 同時設定時取較小值（官方值；OQ-1）；超過即結束該次等待，以明確錯誤／null 收尾該 subagent 呼叫，主對話不受影響（對齊 2.1.336）。「model 專屬」以 **gateway 可辨識之最細粒度**表述：per-model 為主；per-org／per-workspace 僅在 OQ-3 實測證明 gateway 可分辨時納入；無法分辨時不虛構粒度（OQ-5）。null 語意對齊 REQ-160 agent() 語義。
- FR-168-10：長回應串流（streaming）中途失敗時，最多重新串流 3 次後放棄並報錯（對齊 2.1.288）；重試不得向使用者重複輸出已串流部分（須冪等呈現或明確標示）。
- FR-168-11：一連串 429/529 等待之後遇到的第一個 5xx 或斷線，仍須依重試政策處理，不得直接失敗（對齊 2.1.281）；5xx 攜帶的 `Retry-After` 不得被無上限且無提示地 sleep——單次等待最多 **60 秒**（ommd 自訂；官方未載明數值），並記 log。`CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS` 只管 429／529，不能當作此處的上限。
- FR-168-12：fast mode 下遇 usage-credits limit：本回合降級為標準速度完成，不得以 fast 速度重試觸發同一限制（對齊 2.1.271）。**本 FR 為交互宣告：直接沿用 REQ-085 AC-085-04（usage-credits → 本回合降級標準速度、cooldown 後恢復），不新增 watchdog 專用分支**（OQ-9）。若實作發現 AC-085-04 降級路徑與 watchdog 等待互斥（如 429-wait 進行中觸發降級），停止該項實作並回報 SA/PM 另案裁決，不得自創語意。
- FR-168-13：watchdog 啟用期間，in-process teammate 的 transcript 不得因重試等待而遺失或清空；retry 通知不得擠出既有訊息（對齊 2.1.260；依賴 REQ-158）。
- FR-168-14：等待／重試事件必須可觀測：`--debug` log 記錄每次等待的原因分類（capacity／usage-limit／transient-5xx／stream-timeout）、已等待時長、剩餘上限、第幾次重試；不得記錄 prompt、憑證或回應內容。stream-json 另有 `system/api_retry` 事件，見 FR-168-29（D-110；取代原「M2 不新增」）。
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
- FR-168-25（適用路徑）：anthropic（`/v1/messages`）與 moda（OpenAI 相容 `/chat/completions`）兩條模型請求路徑都適用，且共用同一套分類與退避邏輯。主對話、subagent 與其他經由這兩條路徑的模型呼叫都適用；呼叫端若已有總時限，仍以該時限為準。workflow `agent()`（REQ-160，尚未實作）也適用：可辨識的額度錯誤（FR-168-20）不重試，照 FR-160-13 fail fast；無法辨識的 429 視為暫時性錯誤，照預設重試。即使啟用 watchdog，`agent()` 仍只用預設重試，不套用 wait-out（OQ-4）。此項隨 SA-160 實作，不屬 D-106。

## C. 預設重試後續（不屬 D-106）

本節是 B 節之後的追加項目，D-106 不得一併實作；實作前以 B 節現文為準。三項都排在 D-106 之後。

| 條文 | 驗收 | 任務 |
|---|---|---|
| FR-168-26 | AC-168-32、AC-168-33 | D-108 |
| FR-168-27、FR-168-28 | AC-168-34～AC-168-40 | D-109 |
| FR-168-29 | AC-168-42～AC-168-47 | D-110 |
| FR-168-25 的 `agent()` | AC-168-41 | SA-160 |
| FR-168-29 的 `usage_limit` | AC-168-48 | SA-168 |

- FR-168-26（529 退避變數）：未啟用 watchdog 時，讀取下列變數並套用到 HTTP 529 與 `overloaded_error` 的退避，取代 FR-168-21 末句的「暫不讀取」。其他錯誤的退避不受影響；抖動、次數與 `Retry-After` 規則不變。以 fast mode 送出的請求不套用。無效值依 NFR-168-03 視為未設定，不截斷。
  - `CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS`：預設 500，合法範圍 500～32000。
  - `CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS`：預設 32000，合法範圍 32000～300000。
- FR-168-27（部分文字後斷線仍重送）：串流請求發生連線中斷（含在 `message_stop` 前結束），且**尚無任何內容區塊完成**（thinking、文字、tool_use 都算）時，即使已收到部分文字也要重送。這是 FR-168-18 的例外；次數與退避沿用 FR-168-16、FR-168-21。只適用於連線中斷；同一時點的伺服器錯誤與 read timeout 仍依 FR-168-18。未完成的 tool_use 一律丟棄，不得執行。被放棄的部分文字不得寫入對話歷史或 session 檔，也不得送回模型。

  已收到的部分文字處理如下（官方未載明，皆為 ommd 自訂）：
  - 互動模式：開始等待重試時，從畫面移除該段部分文字，改顯示重試提示；重送後從頭顯示新回應。已捲入終端歷史而無法移除的部分，在其後印一行 `(connection lost; response restarted)`，不得讓兩段文字看似連續。
  - `-p` text：stdout 只輸出最後成功的回應，不得出現被放棄的文字；重試提示走 stderr。因此文字在所屬區塊完成前不得寫入 stdout。
  - stream-json：未加 `--include-partial-messages` 時，只在回應完成後送出 `assistant` 事件，被放棄的文字不得出現。加上時，已送出的 `stream_event` 無法收回；重送的串流以新的 `message_start` 開始，前一個沒有 `message_stop` 的訊息即為作廢，消費端須丟棄。此規則寫入該旗標的 `--help` 說明。
- FR-168-28（中斷後保留已完成內容）：串流在下列時點之後、回應完成之前，因連線中斷、5xx／overloaded 或 read timeout 中斷時，不重送，也不切換 fallback 模型，改為保留內容並繼續。取代 FR-168-18 對這些時點的「直接回報錯誤」。
  - 時點：已完成一個文字區塊或 tool_use；或 thinking 完成後已開始文字或 tool_use。
  - 保留：已完成的區塊，以及中斷時的部分文字（部分文字也保留為 ommd 自訂）。未完成的 tool_use 丟棄，不執行。寫入歷史的內容須能直接用於下一次請求。
  - 有已完成的 tool_use：每個只執行一次，送回結果並繼續回合。
  - 只有文字，互動模式：顯示通知並結束回合，使用者可回覆 `continue`。
  - 只有文字，`-p` 主對話與 subagent：自動請模型從部分輸出繼續，每回合最多 **3** 次（ommd 自訂）；用完才顯示通知，並視為錯誤，`-p` 結束碼非零（ommd 自訂）。
  - 通知文字依原因對齊官方：`API Error: Server error mid-response.`、`API Error: Connection lost mid-response.`、`API Error: The response stopped arriving.`，後接 ` The response above may be incomplete.`。
  - 通知位置：互動模式顯示在該段回應之後；`-p` text 印出最後一段文字後接通知；json／stream-json 放在 `result` 欄位，已完成的區塊仍以 `assistant` 事件送出。
  - 模型已完成回應（已收到帶 `stop_reason` 的 `message_delta`）後才中斷：保留完整回應，回合正常結束，不顯示通知。
- FR-168-27、FR-168-28 只影響串流請求；moda 路徑目前為非串流，不受影響。兩者在 watchdog 啟用時也適用，因此 FR-168-10 的重新串流只用於 FR-168-28 時點之前的失敗。
- FR-168-29（stream-json 重試事件；D-110）：`--output-format stream-json` 時，主對話的模型請求每次決定重試後、**開始等待前**，向 stdout 送出一行 `system/api_retry` 事件並立即 flush。本條是 FR-168-23 與 AC-168-28「不新增 stream-json 事件」的例外，D-110 實作後以本條為準；FR-168-23 的 stderr 提示照舊。

  欄位名稱與型別依官方（[H] Handle API retries，2026-12-22 讀取），不得增減：

  | 欄位 | 型別 | 內容 |
  |---|---|---|
  | `type` | 字串 | 固定 `"system"` |
  | `subtype` | 字串 | 固定 `"api_retry"` |
  | `attempt` | 整數 | 本請求的第幾次重試，從 1 起算；與 FR-168-23 提示的 x 相同 |
  | `max_retries` | 整數 | 此失敗原因允許的重試總數；計算方式見下 |
  | `retry_delay_ms` | 整數 | 到下次嘗試的毫秒數；為實際等待值，已含 `Retry-After` 與抖動 |
  | `error_status` | 整數或 null | 失敗嘗試的 HTTP 狀態碼；沒有 HTTP 回應時為 null |
  | `error` | 字串 | 錯誤分類，對應見下 |
  | `uuid` | 字串 | 每個事件唯一 |
  | `session_id` | 字串 | 與同一輪 `system/init` 相同 |
  | `no_response` | 物件，選用 | 只在失敗的嘗試逾時前未收到回應標頭時提供：`waited_ms`＝該次等了多久，`retry_wait_ms`＝重試將等多久（read timeout 設定值），皆為整數 |
  | `usage_limit` | 物件，選用 | 只在 watchdog 等待用量上限重置時提供：`resets_at`＝重置時間（Unix 秒），選用 `rate_limit_type`＝上限名稱。屬 SA-168，D-110 不實作 |

  選用欄位不適用時省略，不得輸出 null。

  `error` 與 `error_status` 對應（除 429、529 外，官方未載明，為 ommd 自訂）：

  | 失敗原因 | `error` | `error_status` |
  |---|---|---|
  | HTTP 429 | `rate_limit` | 429 |
  | HTTP 529 | `overloaded` | 529 |
  | 串流中的 `overloaded_error` 事件 | `overloaded` | 529 |
  | HTTP 5xx（529 以外） | `server_error` | 實際狀態碼 |
  | 串流中的 `api_error` 事件 | `server_error` | 500 |
  | HTTP 408 | `unknown` | 408 |
  | 連線錯誤（含回應途中斷線） | `unknown` | null |
  | read timeout（不論是否已收到標頭） | `unknown` | null |

  官方另列的 `authentication_failed`、`oauth_org_not_allowed`、`account_on_hold`、`billing_error`、`invalid_request`、`model_not_found`、`max_output_tokens`、`cloud_credential_error` 對應到 ommd 不重試的錯誤，因此目前不會出現。

  其他規則：
  - `max_retries`（ommd 自訂算法）：等於 `attempt - 1` 加上此原因目前還允許的重試次數（含本次），因此 `attempt` 不會大於它。例：持續 503 為 1/10、2/10…；首次即 read timeout 為 1/1；4 次 503 後 read timeout 為 5/5。watchdog 下 429／529 不受次數限制時，填非容量錯誤的次數上限（預設 300），此時 `attempt` 可能大於它（SA-168）。
  - 不會重試時不送事件：不可重試的錯誤、`Retry-After` 大於 60 秒、次數用盡，以及切換到 fallback 模型。
  - 等待中被中斷時，已送出的事件不收回，也不再送出請求。
  - text 與 json 輸出不變，不含此事件；互動模式不送。
  - anthropic 與 moda 兩條請求路徑都適用。
  - subagent 與輔助模型呼叫（例：prompt hook、auto 模式分類器）的重試不送此事件（ommd 自訂；官方以 `tool_progress` 的 `subagent_retry` 表示 subagent 重試，不在本 REQ 範圍）。
  - 事件不得含 prompt、憑證、端點網址或端點回應本文；只能有上表欄位。

# 非功能需求 (NFR)

- NFR-168-01：重試／等待計數邏輯須以單元測試覆蓋（fake clock／mock transport）；不得依賴真實 sleep 或真實 API。
- NFR-168-02：嵌套重試（外層 turn 重試 × 內層串流重連）的計數器須一致，不得因各層各自計數導致無界迴圈；總嘗試次數有可證明的上界。例外：watchdog 啟用且 `CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS` 未設定時，429／529 的等待依官方語意無上限；此時每次重試前仍須等待至少 500 ms，且隨時可取消（NFR-168-05）。FR-168-28 的自動繼續每回合最多 3 次。預設模式下，單一請求最多送出 1＋重試上限次（預設 11、最多 16）；`/goal` 回合層的自動重試（REQ-091，最多 3 次）另計，兩層相乘仍為有限值。
- NFR-168-03（無效值；OQ-7，2026-12-22 部分修改）：
  - **啟動即報錯**：`CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS`、`CLAUDE_CODE_RETRY_WATCHDOG_MAX_USAGE_LIMIT_WAIT_MS`、`CLAUDE_CODE_RETRY_WATCHDOG_MAX_SUBAGENT_MODEL_LIMIT_WAIT_MS`、`CLAUDE_CODE_MAX_RETRIES` 的值為非數字、負數或 **0** 時適用。訊息含變數名、實際值、合法範圍；不得改用其他值後繼續、不得靜默忽略、不得 panic。官方未載明這些變數的無效值處理，沿用原裁決。
  - **視為未設定**：`CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS`、`CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS`、`CLAUDE_CODE_RETRY_WATCHDOG_USAGE_LIMIT_RECHECK_MS` 的值不是純數字或超出合法範圍時適用（官方行為）。同時在 stderr 印一行警告，含變數名、實際值、合法範圍（警告為 ommd 自訂）；不得截斷到邊界值，不影響執行與結束碼。
- NFR-168-04：debug log 事件命名穩定（`retry.wait`、`retry.give_up`、`retry.resume`），供 agent 驅動除錯與 grep；無秘密外洩。
- NFR-168-05：watchdog 等待期間，consumer 端（TUI／stream-json）須維持可取消（Ctrl-C／SIGTERM 立即終止等待並以非零碼退出），不得因 sleep 不可中斷。
- NFR-168-06：不得在任何 log／錯誤訊息輸出 API key、usage 額度細節中的帳戶識別資訊。

# 驗收條件（可測試）

以下皆使用 fake clock + mock HTTP transport 驗證。AC-168-02～AC-168-17 為 watchdog 模式（SA-168）；AC-168-01 與 AC-168-18～AC-168-31 為預設重試（D-106）；AC-168-32～AC-168-48 為後續項目，不屬 D-106，任務對應見 C 節。

- AC-168-01：watchdog 未設定 + 首次 429（無 `Retry-After`）、第二次 200 → 重試 1 次後回合正常完成，共送出 2 個請求。
- AC-168-02：watchdog=1 + usage-limit 429（附 reset = now+5min）+ `MAX_USAGE_LIMIT_WAIT_MS=600000` → 等待至 reset 後自動重試並成功；期間有 `retry.wait` log。
- AC-168-03：同上但 `MAX_USAGE_LIMIT_WAIT_MS=60000` → 立即結束請求，錯誤訊息含 usage limit 與 reset 時間；無無限等待。
- AC-168-04：usage limit 於第 3 次 recheck 提前解除（mock 第 3 次回 200）+ `CLAUDE_CODE_RETRY_WATCHDOG_USAGE_LIMIT_RECHECK_MS=60000` → 於該 recheck 點恢復請求，不等原 reset。未設定，或設為 `1000`（超出範圍，stderr 有警告）→ 不檢查，等到原 reset。
- AC-168-05：組織 spend-limit／out-of-credits 錯誤 → 第一次即失敗；retry 計數 = 0。附加：gateway 訊號無法區分 spend-limit 與暫時性 usage-limit 時，同樣立即失敗、retry 計數 = 0（OQ-3 裁決準則 c）。
- AC-168-06：API 標記不可重試的 400 → 0 次重試，錯誤原樣上拋。
- AC-168-07：watchdog=1 + 持續 529 → 各次等待落在 FR-168-21 基準值的 100%～125%；另設 `CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS=8000`、`CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS=300000` → 等待序列的範圍不變。未設定 `CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS` 時，fake clock 前進 2 小時仍在重試；設為 `60000` → 累計等待不超過 60 秒，時間用完後的下一個 529 結束請求。
- AC-168-08：連續 429 等待後首個回應為 5xx → 仍按重試政策處理；5xx 帶 `Retry-After: 3600` → 單次等待不超過 60 秒，且有 log。
- AC-168-09：串流中途 timeout 連續 3 次 → 放棄並報錯；第 2 次後成功 → 成功，且使用者端無重複輸出。
- AC-168-10：subagent 遇 model usage limit + `MAX_SUBAGENT_MODEL_LIMIT_WAIT_MS=X` → 等待超過 X 後該 subagent 終止並回報錯誤；主對話繼續。兩個 usage-limit 等待上限都未設定 → 等到 reset 後恢復。
- AC-168-11：fast mode + usage-credits limit → 本回合降級標準速度完成、fast 標記變灰、cooldown 後恢復（對齊 REQ-085 AC-085-04 語義；本 REQ 不另設 watchdog 專用分支）。
- AC-168-12：watchdog 長等待期間 in-process teammate transcript 訊息數不減少（對齊 2.1.260）。
- AC-168-13：watchdog 啟用 + permission deny 規則命中 → 仍 deny；`--permission-prompts` 行為不變。
- AC-168-14：`CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS=abc`（及 `=0`、負數、及 `CLAUDE_CODE_MAX_RETRIES=0`）→ 啟動即報錯，訊息含變數名、實際值、合法範圍；不 clamp、不靜默、不 panic（NFR-168-03）。529 退避兩個變數與 recheck 的無效值不報錯，見 AC-168-04、AC-168-33。
- AC-168-15：`--debug` 輸出含每次等待的原因分類、已等待時長、上限、第幾次重試；grep 不到任何憑證字串；stream-json 除 `system/api_retry`（FR-168-29，D-110）外不新增其他重試事件型別。
- AC-168-16：等待中送 SIGINT → 立即終止並以非零碼退出（<1s，fake clock 下驗證 sleep 被中斷）。
- AC-168-17：`CLAUDE_CODE_RETRY_WATCHDOG=ture`（typo）→ 啟動即 fail fast，訊息列出合法 truthy 集合（`1`／`true`／`yes`／`on`，ASCII ci）；`CLAUDE_CODE_RETRY_WATCHDOG=TRUE`／`Yes`／`ON` → 視為 truthy 啟用；`0`／`false`／`no`／`off`／空字串 → 不啟用（OQ-2）。

預設重試（watchdog 未設定）：

- AC-168-18（次數）：持續回 429 → 共送出 11 個請求後失敗；`CLAUDE_CODE_MAX_RETRIES=3` → 4 個；`=20` → 16 個。
- AC-168-19（`Retry-After`）：429 帶 `Retry-After: 30` → 30 秒前不重送，37.5 秒內重送；`Retry-After: 61` → 只送出 1 個請求，立即失敗，訊息含 61 秒；`Retry-After` 為 HTTP date → 依一般退避重試。
- AC-168-20（5xx 與連線錯誤）：500、502、504、連線重置各自在首次發生、第二次 200 → 回合正常完成。
- AC-168-21（read timeout）：首次 read timeout、第二次 200 → 正常完成；連續 2 次 read timeout → 共 2 個請求後失敗。
- AC-168-22（已輸出後的處理；FR-168-18、27、28）：(a) 只收到部分文字（沒有區塊完成）後斷線、下一次 200 → 共 2 個請求，最終只有第二次的文字；(b) 同一時點收到 `overloaded_error` → 只送出 1 個請求並失敗；(c) 完成一個 tool_use 後收到 `overloaded_error` → 不重送原請求，工具執行恰 1 次，帶工具結果送出下一個請求繼續回合。三案文字與工具都不重複。已完成文字區塊後中斷見 AC-168-39。
- AC-168-23（只有 thinking）：只收到 thinking 後斷線、第二次 200 → 正常完成，畫面無重複 thinking；持續如此 → 共 3 個請求後失敗。
- AC-168-24（不重試）：400、401、402、403、404、TLS 憑證驗證失敗，以及帶 `x-should-retry: false` 的 429 與 503 → 各只送出 1 個請求。
- AC-168-25（額度用盡）：429 本文分別帶 `error.details.error_code=enforced_spend_limit_reached`、`error.type=insufficient_quota`、`error.type=budget_exceeded` → 各只送出 1 個請求；該欄位位於本文 200 字之後時結果相同。429 本文只有 `message` 提到額度 → 視為暫時性並重試。
- AC-168-26（退避）：持續 503、無 fallback → 第 1～10 次等待各落在基準值的 100%～125%（基準 0.5、1、2、4、8、16、32、32、32、32 秒），總等待不少於 159.5 秒；不同亂數種子得到不同的等待序列。
- AC-168-27（30 秒冷卻）：端點在前 30 秒都回 429（無 `Retry-After`），之後回 200 → 回合正常完成。
- AC-168-28（提示）：等待期間，互動模式畫面與 `-p` 的 stderr 都有原因、秒數與 `attempt x/y`；`-p --output-format json` 的 stdout 仍是單一合法 JSON，stream-json 無新增事件型別。
- AC-168-29（中斷）：等待中送 SIGINT 或 SIGTERM 給 `-p` → 1 秒內以非零碼結束，且不再送出請求；互動模式等待中按 Ctrl+C → 1 秒內回到輸入列，程序不結束。
- AC-168-30（用盡與 fallback）：429 用盡 → 錯誤含 HTTP 429 與端點訊息，`-p` 結束碼非零，fallback 模型收到 0 個請求（既有測試 `fallback_not_triggered_on_429` 維持通過）。主模型持續 529 且有 fallback → 主模型收到 3 個請求後切換。
- AC-168-31（兩條路徑）：AC-168-01、18～21、24～26 對 anthropic 與 moda 路徑各執行一次，結果相同。

預設重試後續（不屬 D-106）：

- AC-168-32（529 退避變數）：watchdog 未設定，`CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS=2000`、`CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS=64000`，持續 529、無 fallback → 前 7 次等待各落在 2、4、8、16、32、64、64 秒的 100%～125%；同樣設定下持續 503 → 仍為 0.5、1、2 秒起的序列。
- AC-168-33（無效值）：`CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS` 設為 `100`、`abc` 或 `0`，`CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS` 設為 `400000` → 都正常啟動並採預設值（不截斷為 300000），stderr 各有一行含變數名、實際值與合法範圍的警告。
- AC-168-34（部分文字後斷線）：收到部分文字、無區塊完成時斷線，第二次成功 → 共 2 個請求；最終歷史只有第二次的回應。相同時點改為 `overloaded_error` 或 read timeout → 不重送。thinking 已完成、文字已開始後斷線 → 不重送（AC-168-37）。
- AC-168-35（互動模式顯示）：AC-168-34 的重送情境以 pty 擷取畫面 → 等待時看不到被放棄的文字，或其後有 `(connection lost; response restarted)`；完成後新回應只出現一次。
- AC-168-36（`-p` 顯示）：同一情境下，text 的 stdout 與只收到第二次回應時逐位元相同；stream-json 未加 `--include-partial-messages` 時不含被放棄的文字，加上時第二個 `message_start` 前沒有第一則訊息的 `message_stop`。
- AC-168-37（保留工具呼叫）：收到一個完成的 tool_use 與一個未完成的 tool_use 後斷線 → 完成者恰執行 1 次，未完成者不執行；下一個請求含該工具結果，回合繼續，並顯示 `Connection lost mid-response`。thinking 完成後只收到部分文字就斷線 → 該文字保留，不重送原請求。
- AC-168-38（只有文字，互動模式）：完成一個文字區塊後斷線 → 文字保留，顯示通知，回到輸入列；使用者送出 `continue` 後，請求的歷史含該段文字。
- AC-168-39（只有文字，`-p`）：完成一個文字區塊後斷線，下一次成功 → 自動繼續並以 0 結束，無通知；持續中斷 → 自動繼續 3 次後以非零碼結束，text 印出最後一段文字後接通知，json 的 `result` 含通知。
- AC-168-40（回應已完成）：收到帶 `stop_reason` 的 `message_delta` 後斷線 → 回合正常結束，無重送、無通知。
- AC-168-41（workflow `agent()`；隨 SA-160 驗收）：`agent()` 遇無法辨識的 429 後成功 → 回傳正常結果；遇 `error.type=budget_exceeded` → 只送出 1 個請求，該 agent 標記 failed。啟用 watchdog 時兩者結果相同，持續 429 於預設次數用盡後失敗。
- AC-168-42（D-110；事件內容）：`-p --output-format stream-json --verbose`，首次 503、第二次 200 → 首行為 `system/init`，其後恰一個 `api_retry`，再來是 `assistant` 與 `result`。該事件的鍵恰為 `type`、`subtype`、`attempt`、`max_retries`、`retry_delay_ms`、`error_status`、`error`、`uuid`、`session_id`；值為 `attempt=1`、`max_retries=10`、`error_status=503`、`error="server_error"`，`retry_delay_ms` 為 500～625 的整數，`session_id` 與 init 相同。
- AC-168-43（D-110；分類）：429、529、`overloaded_error` 事件、502、`api_error` 事件、408、連線重置、read timeout 各發生一次後成功 → `error` 與 `error_status` 符合 FR-168-29 對應表；null 以 JSON null 輸出，不得省略。
- AC-168-44（D-110；`no_response`）：未收到標頭即 read timeout → 事件含 `no_response.waited_ms` 與 `no_response.retry_wait_ms`（整數），`max_retries=1`；收到標頭後才 read timeout、連線被拒、503 → 都沒有 `no_response` 鍵。
- AC-168-45（D-110；時機與次數）：事件在等待開始前即可從 stdout 讀到，早於下一個請求；`Retry-After: 30` 的 429 → `retry_delay_ms` 為 30000～37500。持續 503、無 fallback → 恰 10 個事件，`attempt` 為 1～10，`uuid` 皆不同，之後為 `is_error=true` 的 `result`。400、額度用盡 429、`Retry-After: 61` → 0 個事件。
- AC-168-46（D-110；其他輸出不變）：同樣先 503 後 200，`--output-format text` 與 `json` 的 stdout 不含 `api_retry`，json 仍為單一合法物件；三種格式的 stderr 都仍有 FR-168-23 的提示。
- AC-168-47（D-110；安全與路徑）：prompt、API key 與錯誤回應本文各放入唯一標記字串 → `api_retry` 行都不含這些字串。AC-168-42、43、45 對 anthropic 與 moda 路徑各執行一次，結果相同（串流事件兩項只適用 anthropic）。subagent 請求重試時沒有 `api_retry` 事件。
- AC-168-48（SA-168；`usage_limit`）：watchdog=1，等待用量上限重置 → 事件含 `usage_limit.resets_at`（Unix 秒）；未啟用 watchdog，或啟用但因 503 重試 → 沒有 `usage_limit` 鍵。

# 相依

- REQ-012-non-interactive（`-p` 非互動語義；watchdog 主要服務此場景；`system/api_retry` 的事件序列見 FR-012-07）
- REQ-085-fast-mode（FR-168-12／AC-168-11 的降級路徑，直接沿用 AC-085-04）
- REQ-158-agent-teams（FR-168-13 in-process teammate）
- REQ-006-subagents／REQ-003-task-tool（subagent 執行環境，FR-168-09）
- REQ-160-dynamic-workflows（邊界：workflow `agent()` 的 usage-limit fail-fast 維持；wait-out 不套用；預設重試適用，見 FR-168-25 與 FR-160-13）
- REQ-081-usage-command（usage/limit 狀態來源之一）
- REQ-174-fallback-model-chain（FR-168-24；429 不觸發 fallback 不變。REQ-174 OQ-7 另案評估的「無 chain 時重試同一模型」由本 REQ B 節承接）
- REQ-091-goal（回合層自動重試與暫停分類不變，見 NFR-168-02）
- REQ-153-permission-model（FR-168-15 不受影響）
- REQ-012 之 `--debug` 輸出管道（FR-168-14、NFR-168-04）
- moda gateway：429/529/usage-limit 的狀態碼與錯誤體透傳（OQ-3 實測，**FR-168-03／06／08 之前置**）

# 相關但不在本 REQ 範圍

- REQ-160-dynamic-workflows 的 usage-limit pause → fail-fast 裁決**不推翻**：watchdog wait-out 僅適用於一般 turn（`-p` 主對話）的 API 呼叫層；workflow `agent()` 對額度錯誤維持 fail-fast（OQ-4／OQ-6）。2026-12-22 PM 裁決 `agent()` 套用預設重試，REQ-160 FR-160-13 已加註；fail-fast 語意不變。
- subagent 重試進度的 stream-json 事件（官方 `tool_progress` 的 `subagent_retry`）：見 REQ-012 FR-012-11（D-111）；主對話的 `system/api_retry` 見 FR-168-29。
- REQ-162-otel-metrics：重試次數計入 telemetry 指標屬該 REQ 範疇。
- Fast mode 本體（REQ-085）、429→標準速降級實作為該 REQ 範圍；本 REQ 僅定義 watchdog 交互宣告。
- `CLAUDE_CODE_MAX_RETRIES` 的 CLI 旗標化、文件化屬 CLI 介面整備，另議。
- Bedrock／Foundry 等供應商特定的限額標頭差異不在此定義。

# 建議里程碑

**M2**（PM 裁決，2026-12-05）。M2 內順序：**SA-154 → SA-163 → SA-168**（不插隊；SA-168 於 SA-163 之後）。

D-106（預設重試）不受上述順序與下列前置限制，可直接排程。D-108、D-109、D-110 都以 D-106 為前置，不受 SA-168 的前置限制。

**SA-168（watchdog）派工前置**（缺一不可）：
1. PM 裁決合入 main（`handoff/SA-168-pm-ruling.md`，commit `aa02761`）；
2. 本 REQ 依裁決修訂合入 main（本次修訂）；
3. **OQ-3 實測通過（整個 SA-168 的前置，PM 2026-12-22；不再只限 FR-168-03／06／08）**；實測由 Lead 指派（需 moda 端配合或測試額度），報告落 `handoff/` 或 `docs/`，PM 依報告終裁；
4. D-106 合入 main（共用錯誤分類與退避）；
5. Lead 排程。

# 裁決紀錄（2026-12-05，PM；原「開放問題」章節全部結案）

出處：`handoff/SA-168-pm-ruling.md`。

**2026-12-22 PM 裁決**（出處：`handoff/SA-168-official-defaults-sa.md`；與下列 2026-12-05 裁決不同處，以本段為準）：

1. workflow `agent()` 套用預設重試；可辨識的額度錯誤仍 fail fast，無法辨識的 429 照預設重試。watchdog 的 wait-out 仍不適用（OQ-4 不變）。部分取代 OQ-6 的「REQ-160 不需修訂」。
2. OQ-1 改採官方預設值，取代原表：

   | 變數 | 未設定時 | 合法範圍 | 適用模式 |
   |---|---|---|---|
   | `CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS` | 無上限 | 正整數 | watchdog |
   | `CLAUDE_CODE_RETRY_WATCHDOG_MAX_USAGE_LIMIT_WAIT_MS` | 無上限 | 正整數 | watchdog |
   | `CLAUDE_CODE_RETRY_WATCHDOG_MAX_SUBAGENT_MODEL_LIMIT_WAIT_MS` | 無上限 | 正整數 | watchdog |
   | `CLAUDE_CODE_RETRY_WATCHDOG_USAGE_LIMIT_RECHECK_MS` | 不檢查 | 60000～10800000 | watchdog |
   | `CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS` | 500 | 500～32000 | 預設重試 |
   | `CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS` | 32000 | 32000～300000 | 預設重試 |

3. OQ-7 部分修改：529 退避兩個變數與 recheck 的無效值視為未設定，並在 stderr 警告；其餘變數維持啟動即報錯。
4. OQ-3 準則 (c) 不變：spend-limit 立即失敗，無法區分時亦同。等待改為無上限後，這條更重要。

**2026-12-22 PM 裁決（二）**（出處：`handoff/D-110-api-retry-event-sa.md`）：

5. OQ-8 改為對齊官方：stream-json 新增 `system/api_retry` 事件（FR-168-29，D-110），不併入 D-106。理由：官方消費端已有此格式，且屬純新增。
6. 四個自訂值核准：watchdog 下 429／529 退避沿用 500 ms 起、32000 ms 封頂加抖動（FR-168-05）；watchdog 下 5xx 的 `Retry-After` 單次最多等 60 秒（FR-168-11）；只有文字時自動繼續每回合最多 3 次（FR-168-28）；被放棄的部分文字依三種方式顯示（FR-168-27）。
7. OQ-3 gateway 實測改為整個 SA-168 的前置，不再只限 FR-168-03／06／08。理由：等待變成無上限後，辨識不出額度錯誤就會一直等。
8. 任務編號：FR-168-26 → D-108；FR-168-27、28 → D-109；FR-168-29 → D-110。三者都排在 D-106 之後。

**2026-12-05 裁決：**

- **OQ-1 — 預設值**〔已由 2026-12-22 裁決 2 取代，保留供查〕：採 ommd 自訂保守預設，全數可 env 覆寫，文件化為 ommd 自訂值（非 CC 實測值）；日後 CC 公布預設值時以 CC 為準再評估調整。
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
- **OQ-3 — gateway 訊號（實測前置，非紙上裁決）**〔前置範圍已由 2026-12-22 裁決 7 擴大為整個 SA-168；裁決準則不變〕：FR-168-03／06／08 標記 blocked-by OQ-3；實測完成前不得派工實作。實測方式：對 moda gateway 實際觸發並擷取 429／529／usage-limit／spend-limit（out-of-credits）回應，記錄 HTTP status、error body 的 type/code/message、`retry-after` 與 `anthropic-ratelimit-*` 類標頭；比對 Anthropic 原生語彙是否同構透傳；實測由 Lead 指派，報告落 `handoff/` 或 `docs/`，PM 依報告終裁。裁決準則：(a) 同構 → FR-168-03/06/08 直接採 status＋error.type；(b) 不同構 → ommd 以 gateway 實測文件定義辨識表，SA 修訂 FR 後 PM 覆核；(c) **spend-limit 與暫時性 usage-limit 無法區分時，一律按 spend-limit 處理（立即失敗）**——無限等待一個永遠不會解除的額度錯誤，比提早失敗更糟。實測結果若顯示 gateway 完全無 usage-limit 訊號，FR-168-06／07 退化為「僅依 `retry-after`／reset 標頭等待」並由 SA 修訂 REQ 註明。
- **OQ-4 — workflow `agent()` 不套用 wait-out**：維持 REQ-160 fail-fast；watchdog wait-out 僅適用於一般 turn（`-p` 主對話）的 API 呼叫層。理由：wait-out 外延會推翻既有裁決且擴大 M2 範圍；確需等待的排程語意屬 dynamic workflows 的 pause 設計，不在本 REQ 範圍。
- **OQ-5 — 「some usage limits」範圍**：per-model 為主（對齊變數名 `MAX_SUBAGENT_MODEL_LIMIT_WAIT_MS`）；per-org／per-workspace 僅在 OQ-3 實測證明 gateway 可分辨時納入；無法分辨時 FR-168-09 以「gateway 可辨識之最細粒度」表述，不虛構粒度。
- **OQ-6 — 與 REQ-160 邊界再確認**〔「REQ-160 不需修訂」已由 2026-12-22 裁決 1 取代；wait-out 邊界不變〕：邊界不變：watchdog 位於 API 呼叫層、僅一般 turn 適用；workflow `agent()` 維持 fail-fast；**REQ-160 不需修訂**。日後若要改變，須另案（含 PM 裁決＋REQ-160 修訂）進行，不得在 REQ-168 實作中夾帶。
- **OQ-7 — 非法 env 值 → fail fast（不 clamp、不靜默）**〔529 退避兩個變數與 recheck 已由 2026-12-22 裁決 3 取代〕：所有等待／重試數值變數（OQ-1 六個＋`CLAUDE_CODE_MAX_RETRIES`）之值非數字、負數或 0 → 啟動即報錯，訊息含變數名、實際值、合法範圍；不得 clamp＋繼續、不得靜默忽略、不得 panic。0 視為非法（0 次等待會靜默退化為現狀行為，違反明示性）。已寫入 NFR-168-03 定案。
- **OQ-8 — stream-json 不新增 `retry` 事件**〔已由 2026-12-22 裁決 5 取代，保留供查〕：M2 不新增 `retry` 事件；可觀測性僅走 `--debug` log（FR-168-14／NFR-168-04）。理由：改 REQ-012 stream-json 輸出契約波及所有 SDK 消費者，M2 不擴範圍；AC-168-15 已足以驗收可觀測性。日後若有 SDK 消費者需求，走變更控制另案。
- **OQ-9 — fast mode 降級沿用 REQ-085 AC-085-04**：FR-168-12 視為「AC-085-04（usage-credits → 本回合降級標準速度、cooldown 後恢復）在 watchdog 啟用情境下仍適用」的交互宣告，**不新增 watchdog 專用分支**。若實作發現 AC-085-04 降級路徑與 watchdog 等待互斥（如 429-wait 進行中觸發降級），停止該項實作並回報 SA/PM 另案裁決，不得自創語意。

# 變更紀錄

- 2026-12-05 初版（SA；覆蓋 changelog 2.1.186／199／239／260／271／281／288／292／295／296／301／305／311／323／336；ommd 現況實測見文首）。
- 2026-12-05 依 PM 裁決修訂（SA-168 裁決，`handoff/SA-168-pm-ruling.md`）：OQ-1 預設值定案（寫入 FR-168-04/05/06/07/09）；OQ-2 truthy 集合與 fail fast（FR-168-01）；OQ-3 FR-168-03／06／08 標記 blocked-by＋spend-limit 無法區分時立即失敗（FR-168-08）；OQ-4／OQ-6 workflow `agent()` 不套用、REQ-160 不修訂；OQ-5 subagent 語意改為「gateway 可辨識最細粒度、per-model 為主」；OQ-7 NFR-168-03 定案為啟動 fail fast；OQ-8 明示 M2 不新增 stream-json `retry` 事件；OQ-9 FR-168-12 改為交互宣告；FR-168-09 OQ 引用編號修正（原誤引 OQ-6 → OQ-5）；AC-168-05/14/15 修訂、新增 AC-168-17；里程碑 M2（順序 SA-154 → SA-163 → SA-168）與派工前置四項；「開放問題」章節改為「裁決紀錄」。
- 2026-12-22 依 `handoff/D-106-clarify-sa.md` 修訂（D-106）：FR 分為 A. watchdog 模式與 B. 預設重試；FR-168-01 末句、FR-168-16、AC-168-01 由「不新增重試」改為對標 Claude Code 的預設重試；新增 FR-168-17～25、AC-168-18～31 與官方依據表；更新功能描述的過期現況（D-048 已有 503／529／overloaded 重試）；NFR-168-02 補預設模式的嘗試次數上界。OQ-1～OQ-9 未變更。
- 2026-12-22 依 `handoff/SA-168-official-defaults-sa.md` 修訂（SA-168）：A 節預設值改採官方值（FR-168-04～07、09、11）；NFR-168-02、NFR-168-03、AC-168-04、07、08、10、14 同步；FR-168-25 寫入 `agent()` 裁決；新增 C 節 FR-168-26～28、AC-168-32～41（不屬 D-106）與官方依據表；裁決紀錄新增 2026-12-22 段，舊裁決標示取代關係。FR-168-16～24、AC-168-01、AC-168-18～31 未變更。
- 2026-12-22 依 `handoff/D-110-api-retry-event-sa.md` 修訂（D-110）：新增 FR-168-29、AC-168-42～48（`system/api_retry`）；FR-168-14、AC-168-15 改為指向 FR-168-29；C 節加任務對應表；OQ-3 前置範圍擴大為整個 SA-168；裁決紀錄新增第 5～8 點；同步 REQ-012。FR-168-16～24、AC-168-01、AC-168-18～31 未變更。
- 2026-12-22 依 `handoff/D-111-tool-progress-sa.md` 修訂（D-111）：「相關但不在本 REQ 範圍」的 subagent 重試進度改指 REQ-012 FR-012-11。FR 與 AC 未變更。

> 2026-12-31（sa）：AC-168-22 原文「都只送出 1 個請求」與 FR-168-27、28 衝突（回歸彙整 R-ma-2），已改寫。
