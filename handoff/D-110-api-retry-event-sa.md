**Task ID:** D-110（stream-json `system/api_retry` 事件）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**日期：** 2026-12-22
**Background:** PM 已採用 REQ-168 修訂 12fc0972d（來源單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-168-official-defaults-sa.md ）。本單處理該單 Reply 的 OQ-8 與自訂值覆核。D-106 不等本單。

## PM 裁決

1. **OQ-8 改為對齊官方：** stream-json 新增 `system/api_retry` 事件，任務為 D-110，不併入 D-106。原裁決的顧慮是影響輸出契約；此事件是純新增，且官方消費端已有這個格式。
2. **四個自訂值全部核准：**
   - watchdog 下 429／529 退避沿用 500 ms 起、32000 ms 封頂加抖動。
   - watchdog 下 5xx 的 `Retry-After` 單次最多等 60 秒。
   - 只有文字時自動繼續，每回合最多 3 次。
   - 重送時被放棄的部分文字，照 FR-168-27 的三種顯示方式處理。
3. **OQ-3 gateway 實測改為整個 SA-168 的前置**，不再只限 FR-168-03／06／08。等待變成無上限後，辨識不出額度錯誤就會一直等。
4. **任務編號：** FR-168-26 → D-108；FR-168-27、28 → D-109；`api_retry` 事件 → D-110。三者都排在 D-106 之後。

**Steps:**
1. 在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-168-unattended-retry-watchdog.md 的 C 節新增 FR-168-29 與對應 AC：
   - 依 https://code.claude.com/docs/en/headless 「Handle API retries」列出欄位與型別：`type`、`subtype`、`attempt`、`max_retries`、`retry_delay_ms`、`error_status`、`error`、`uuid`、`session_id`，以及選用的 `no_response`、`usage_limit`。
   - 寫明 ommd 各類錯誤對應的 `error` 值。連線錯誤與 read timeout 的 `error_status` 為 null。
   - 寫明 `no_response`、`usage_limit` 何時提供；`usage_limit` 只在 watchdog 模式，屬 SA-168。
   - 事件在每次重試等待前送出；只用於 stream-json，text 與 json 輸出不變；兩條請求路徑都適用。
   - 事件不得含 prompt、憑證或端點回應本文。
   - 寫成 FR-168-23、FR-168-14、AC-168-15、AC-168-28「不新增事件」的例外。FR-168-23 與 AC-168-28 現文不要改，D-106 正依此實作。
2. 同步 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-012-non-interactive.md 的事件序列（FR-012-07）與事件表；寫明首行仍為 `system/init`。
3. 更新 REQ-168 裁決紀錄（OQ-8 標示被取代、OQ-3 前置範圍、自訂值已核准）、派工前置與 C 節的任務編號。
4. 以明確 pathspec commit，在下方 Reply 寫 commit 與改動條文，通知 pm（wD:pW）。

**Success Criteria:** FR-168-29 欄位與官方一致；REQ-012 與 REQ-168 寫法一致；FR-168-16～24、AC-168-01、AC-168-18～31 逐字不變。

## Reply
