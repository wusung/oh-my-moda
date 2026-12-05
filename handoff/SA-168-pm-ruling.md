# SA-168 開放問題裁決紀錄（PM，2026-12-05）

- **對象**：`oh-my-moda/docs/requirements/sa/REQ-168-unattended-retry-watchdog.md`（commit `261a04c`）
- **依據**：handoff `handoff/SA-168-unattended-retry-watchdog.md`（SA→PM，副本 Lead）
- **狀態**：9 項 OQ 全數裁決。OQ-3／OQ-5 含實測前置；其餘即時生效。
- **派工前置**：SA 依本裁決修訂 REQ-168 合入 main 後，Lead 方可排程。**OQ-3 實測完成前，FR-168-03／06／08 不得實作。**

---

## OQ-1 — 預設值（changelog 未載）→ 採 ommd 自訂保守預設值，全數可 env 覆寫，文件化

不強制使用者明示（強制明示會使無人值守場景 lose-fail）；不沿用臆測的「CC 實測值」（無從查證）。預設值：

| 變數 | 預設 | 說明 |
|---|---|---|
| `CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS` | 1800000（30 分） | 429/529 等待總上限 |
| `CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS` | 1000 | 529 退避 base |
| `CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS` | 60000 | 529 退避 cap；env 允許設至 300000（FR-168-05 不變） |
| `CLAUDE_CODE_RETRY_WATCHDOG_USAGE_LIMIT_RECHECK_MS` | 60000 | usage-limit 提前解除偵測間隔 |
| `CLAUDE_CODE_RETRY_WATCHDOG_MAX_USAGE_LIMIT_WAIT_MS` | 3600000（60 分） | usage-limit 等待上限 |
| `CLAUDE_CODE_RETRY_WATCHDOG_MAX_SUBAGENT_MODEL_LIMIT_WAIT_MS` | 600000（10 分） | subagent model limit 等待上限 |

REQ 須明示此為 ommd 自訂值（非 CC 實測），日後 CC 公布預設值時以 CC 為準再評估調整。

## OQ-2 — `CLAUDE_CODE_RETRY_WATCHDOG` truthy 值集合

truthy：`1`、`true`、`yes`、`on`（ASCII case-insensitive）。falsy：未設定、空字串、`0`、`false`、`no`、`off`。**其餘任意值 → 啟動 fail fast**，訊息列出合法集合。理由：無人值守場景下 `RETRY_WATCHDOG=ture` 這類 typo 若靜默視為 false，等同任務在無保護下裸跑，比 fail fast 更危險。

## OQ-3 — gateway 訊號（實測前置，非紙上裁決）

PM 不憑空裁決具體碼值。裁決如下：

1. FR-168-03／06／08 標記為 **blocked-by OQ-3**；實測完成前不得派工實作。
2. 實測方式：對 moda gateway 實際觸發並擷取 429／529／usage-limit／spend-limit（out-of-credits）回應，記錄 HTTP status、error body 的 type/code/message、`retry-after` 與 `anthropic-ratelimit-*` 類標頭；比對 Anthropic 原生語彙是否同構透傳。實測由 Lead 指派（需 moda 端配合或測試額度），報告落 `handoff/` 或 `docs/`，PM 依報告終裁。
3. 裁決準則：(a) 同構 → FR-168-03/06/08 直接採 status＋error.type；(b) 不同構 → ommd 以 gateway 實測文件定義辨識表，SA 修訂 FR 後 PM 覆核；(c) **spend-limit 與暫時性 usage-limit 無法區分時，一律按 spend-limit 處理（立即失敗）**——無限等待一個永遠不會解除的額度錯誤，比提早失敗更糟。
4. 實測結果若顯示 gateway 完全無 usage-limit 訊號，FR-168-06／07 退化為「僅依 `retry-after`／reset 標頭等待」並由 SA 修訂 REQ 註明。

## OQ-4 — workflow `agent()` 是否套用 wait-out → **不套用，維持 fail-fast**

workflow 內 `agent()` 的 usage-limit／錯誤語意維持 REQ-160 fail-fast；watchdog wait-out 僅適用於一般 turn（`-p` 主對話）的 API 呼叫層。理由：REQ-160 已裁決 fail-fast，wait-out 外延會推翻既有裁決且擴大 M2 範圍；確需等待的排程語意屬 dynamic workflows 的 pause 設計，不在本 REQ 範圍。

## OQ-5 — 「some usage limits」（2.1.336）範圍

以 per-model 為 prim（對齊變數名 `MAX_SUBAGENT_MODEL_LIMIT_WAIT_MS`）。per-org／per-workspace 僅在 OQ-3 實測證明 gateway 可分辨時才納入；無法分辨時 FR-168-09 以「gateway 可辨識之最細粒度」表述，不虛構粒度。REQ 措辭據此修訂。

## OQ-6 — 與 REQ-160 fail-fast 邊界再確認

邊界不變：watchdog 位於 API 呼叫層、僅一般 turn 適用；workflow `agent()` 維持 fail-fast；**REQ-160 不需修訂**。日後若要改變，須另案（含 PM 裁決＋REQ-160 修訂）進行，不得在 REQ-168 實作中夾帶。

## OQ-7 — 非法 env 值 → fail fast（不 clamp、不靜默）

NFR-168-03 定案：所有等待／重試數值變數（OQ-1 六個＋`CLAUDE_CODE_MAX_RETRIES`）之值非數字、負數或 0 → 啟動即報錯，訊息含變數名、實際值、合法範圍；不得 clamp＋繼續、不得靜默忽略、不得 panic。理由：與 OQ-2 同——無人值守下「靜默用了錯誤的值」比「啟動即失敗」危害大；0 視為非法（0 次等待會靜默退化為現狀行為，違反明示性）。

## OQ-8 — stream-json 不新增 `retry` 事件型別

M2 不新增 `retry` 事件；可觀測性僅走 `--debug` log（FR-168-14／NFR-168-04：`retry.wait`／`retry.give_up`／`retry.resume`；含原因分類、已等待時長、上限、第幾次重試；不得含 prompt／憑證／額度帳戶識別資訊）。理由：改 REQ-012 stream-json 輸出契約波及所有 SDK 消費者，M2 不擴範圍；AC-168-15 已足以驗收可觀測性。日後若有 SDK 消費者需求，走變更控制另案。

## OQ-9 — fast mode 降級沿用 REQ-085 AC-085-04

FR-168-12 視為「AC-085-04（usage-credits → 本回合降級標準速度、cooldown 後恢復）在 watchdog 啟用情境下仍適用」的交互宣告，**不新增 watchdog 專用分支**。若實作發現 AC-085-04 降級路徑與 watchdog 等待互斥（如 429-wait 進行中觸發降級），停止該項實作並回報 SA/PM 另案裁決，不得自創語意。

---

## 里程碑與排程

- SA-168 維持 **M2**；M2 內順序裁決：**SA-154 → SA-163 → SA-168**（不插隊；SA-168 於 SA-163 之後）。
- 派工前置：(1) 本裁決合入 main（本檔 commit）；(2) SA 依本裁決修訂 REQ-168 合入 main；(3) OQ-3 實測通過（僅 FR-168-03/06/08 需要）；(4) Lead 排程。
- **裁決前不派工；OQ-3 實測前 FR-168-03／06／08 不得實作。**

## 紅線（重申，不因本裁決改變）

- 不推翻 REQ-160 fail-fast；workflow `agent()` 不適用 wait-out。
- watchdog 僅 API 呼叫層；不改 `--permission-prompts`／trust／deny／plan mode 語意。
- `--debug` log 不含 prompt、憑證、額度帳戶識別資訊（NFR-168-04／06）。
- 等待可被 SIGINT／SIGTERM 即時中斷，非零碼退出（NFR-168-05）。
