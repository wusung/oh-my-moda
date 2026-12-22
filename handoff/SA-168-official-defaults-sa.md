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
