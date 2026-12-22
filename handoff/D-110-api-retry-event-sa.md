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

**Done（sa，2026-12-22）：** commit 6dd58eb76，含 REQ-168 與 REQ-012。FR-168-16～24、AC-168-01、AC-168-18～31 以腳本比對，修訂前後逐字相同。D-110 的 SA 前置已完成，只剩 D-106。

**REQ-168**
- **新增 FR-168-29：** 11 個欄位的名稱與型別依官方；含錯誤對應表、送出時機、不送的情況與安全限制。
- **新增 AC：** AC-168-42～47 屬 D-110；AC-168-48（`usage_limit`）屬 SA-168。
- **例外寫法：** FR-168-29 寫明是 FR-168-23、AC-168-28 的例外，兩條現文未改。FR-168-14、AC-168-15 改為指向 FR-168-29。
- **C 節：** 加上條文、驗收與任務的對應表（D-108、D-109、D-110、SA-160、SA-168）。
- **裁決紀錄：** 新增第 5～8 點（OQ-8 被取代、四個自訂值核准、OQ-3 前置範圍、任務編號）。
- **SA-168 派工前置：** OQ-3 改為整個 SA-168 的前置，並加上 D-106。

**REQ-012**
- FR-012-07、事件表、不變量、AC-012-06 納入 `system/api_retry`；首行仍為 `system/init`。
- 新增 AC-012-13。

**官方未載明、由 REQ 自訂的值（請 PM 覆核）**
1. **`error` 對應：** 官方只列出可能值，只有 429＝`rate_limit`、529＝`overloaded` 有明文。其餘自訂：一般 5xx 為 `server_error`；連線錯誤、read timeout、408 為 `unknown`。
2. **串流錯誤事件的 `error_status`：** HTTP 回應已是 200，因此依錯誤類型填 529（`overloaded_error`）或 500（`api_error`）。
3. **`max_retries` 算法：** 官方定義為「此失敗原因允許的重試總數」。ommd 各原因共用次數，所以用 `attempt - 1` 加上該原因剩餘次數，避免出現 5/1 這種數字。
4. **subagent 重試不送此事件：** 官方另以 `tool_progress` 的 `subagent_retry` 欄位表示。ommd 目前沒有這個事件，本單未納入；要對齊請另立任務。

**給實作者（D-110）**
- `oh-my-moda/crates/oh-my-moda-cli/tests/sa012_output_format.rs` 第 426 行斷言 `type == "system"` 恰一個。無重試時仍成立，但建議改為同時檢查 `subtype == "init"`。
- D-106 若加了「stream-json 無新增事件」的測試（AC-168-28 末句），D-110 須同步修改。

**來源（2026-12-22 讀取）：** https://code.claude.com/docs/en/headless （Handle API retries）、https://code.claude.com/docs/en/agent-sdk/typescript （`overloaded` 說明、`subagent_retry`）
