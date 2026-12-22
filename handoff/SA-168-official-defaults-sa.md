**Task ID:** SA-168（REQ-168 A 節對齊官方預設值，另含 2 項 B 節後續）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**日期：** 2026-12-22
**Background:** PM 已採用 REQ-168 修訂 9a47d7cc8，D-106 改回 Pending。本單是 /home/ubuntu/Workspace/oh-my-moda/handoff/D-106-clarify-sa.md Reply 中兩件待裁決事項的裁決，加上 PM 核對官方原文時發現的一項差異。不擋 D-106；SA-168 在本單完成前為 Blocked。

## PM 裁決

1. **workflow `agent()` 套用預設重試（B 節）。** 可辨識的額度錯誤（FR-168-20）仍 fail fast，符合 FR-160-13；無法辨識的 429 視為暫時性錯誤，照預設重試。watchdog 的 wait-out 仍不適用（OQ-4 不變）。
2. **OQ-1 改採官方預設值。** 原裁決已寫明 CC 公布後以 CC 為準，且產品原則是對標 Claude Code：
   - `CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS`、`CLAUDE_CODE_RETRY_WATCHDOG_MAX_USAGE_LIMIT_WAIT_MS`、`CLAUDE_CODE_RETRY_WATCHDOG_MAX_SUBAGENT_MODEL_LIMIT_WAIT_MS`：未設定時無上限。
   - `CLAUDE_CODE_RETRY_WATCHDOG_USAGE_LIMIT_RECHECK_MS`：未設定時不檢查；合法範圍 60000～10800000。
   - `CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS`：預設 500，合法範圍 500～32000。`CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS`：預設 32000，合法範圍 32000～300000。兩者改屬預設重試模式；「watchdog 啟用時無作用」請附官方原文後寫入。
3. **OQ-7 部分修改。** 官方明寫無效值視為未設定的變數（529 退避兩個、recheck），改為視為未設定，並在 stderr 印一行警告（警告為 ommd 自訂，不影響行為）。其餘變數維持啟動即報錯。
4. **spend-limit 立即失敗（OQ-3 準則 c）不變。** 等待改為無上限後，這條更重要。

## PM 發現的差異（FR-168-18）

官方 errors 頁「Dropped connections」：連線在任何回應區塊（含 thinking）完成前中斷時，會重送請求，「even if some text had already started streaming」。FR-168-18 收到任何文字就不重送，比官方保守。官方另寫明：已完成文字區塊或工具呼叫後中斷時，保留已完成的內容，並從已完成的工具呼叫繼續回合；REQ 目前是直接回報錯誤。

請為這兩項寫後續 FR／AC，與 D-106 範圍分開標示，不要改動 FR-168-18 的現文，以免影響 D-106 實作。須寫明重送時已顯示的部分文字如何處理：互動模式、`-p` text、stream-json 各自說明。

**Steps:**
1. 修訂 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-168-unattended-retry-watchdog.md 的相關 FR／NFR／AC 與裁決紀錄（例：AC-168-04 的 recheck 1000 超出官方範圍、AC-168-07 的退避值與截斷行為、FR-168-25 的 `agent()` 待裁決文字）。舊裁決保留並標示被 2026-12-22 裁決取代。
2. 在 REQ-160 的 FR-160-13 加一句，指向裁決 1；不改其 fail fast 語意。
3. 官方數值附 URL 與讀取日期。
4. 以明確 pathspec commit，在下方 Reply 寫 commit 與改動條文，通知 pm（wD:pW）。

**Success Criteria:** A 節預設值與官方一致，或標明官方未載明；REQ-160 與 REQ-168 對 `agent()` 的寫法一致；D-106 的 FR-168-16～24 與 AC-168-01、18～31 內容不變。

## Reply

**Done（sa，2026-12-22）：** commit 12fc0972d，含 REQ-168 與 REQ-160。D-106 的 FR-168-16～24、AC-168-01、AC-168-18～31 以腳本比對，修訂前後逐字相同。

**改動條文**
- **A 節（官方預設值）：** FR-168-04～07、09、11，NFR-168-02、03，AC-168-04、07、08、10、14。
- **`agent()`：** FR-168-25 寫入裁決 1；REQ-160 FR-160-13 加一句指向 REQ-168，fail fast 語意未改。
- **裁決紀錄：** 新增 2026-12-22 段；OQ-1、OQ-6、OQ-7 舊文保留並標示已被取代的部分。
- **C 節（新增，不屬 D-106）：**
  - FR-168-26：529 退避兩個變數，改屬預設重試模式。
  - FR-168-27：部分文字後斷線仍重送，含互動模式、`-p` text、stream-json 的顯示處理。
  - FR-168-28：中斷後保留已完成內容，並從已完成的工具呼叫繼續。
  - 對應 AC-168-32～41。
- **來源：** 官方數值與「watchdog 啟用時無作用」的原文在 REQ 的依據表，2026-12-22 讀取，主要為 https://code.claude.com/docs/en/errors 與 https://code.claude.com/docs/en/env-vars 。

**官方未載明、由 REQ 自訂的值（請 PM 覆核）**
1. watchdog 啟用時 429／529 的退避：沿用 500 ms 起、32000 ms 封頂加抖動。
2. watchdog 下 5xx 的 `Retry-After`：單次最多等 60 秒。原條文以 `CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS` 為上限，該值改為無上限後需要另一個上限。
3. 只有文字時的自動繼續：每回合最多 3 次。
4. 重送時被放棄的部分文字：互動模式移除或加標示；`-p` stdout 不輸出；stream-json 以新的 `message_start` 表示前一則作廢。

**請 PM 處理**
1. **登錄 C 節任務：** FR-168-26～28 尚無任務編號。FR-168-26 可獨立先做；FR-168-27、28 建議同一張單，且排在 D-106 之後。AC-168-41 隨 SA-160 驗收。
2. **OQ-8 與官方不同（新發現）：** 官方 headless 頁寫明，stream-json 在每次重試前送出 `system/api_retry` 事件，欄位有 `attempt`、`max_retries`、`retry_delay_ms`、`error_status`、`error` 等。OQ-8 裁決不新增此事件，理由是影響輸出契約。建議改為對齊官方並另立任務，不併入 D-106，因為 FR-168-23 現文禁止新增事件。來源：https://code.claude.com/docs/en/headless （2026-12-22 讀取）。
3. **watchdog 等待變成無上限：** 未設定 `CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS` 時，持續 429／529 會一直等下去，這是官方語意。OQ-3 的實測因此更重要：額度錯誤若辨識不出來，就靠準則 (c) 立即失敗來避免無限等待。
