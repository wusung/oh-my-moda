**Task ID:** D-106（修訂 REQ-168）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**日期：** 2026-12-22
**Background:** D-106（High）要補上未啟用 watchdog 時的基本重試，但 REQ-168 現文禁止新增重試，照現文驗收一定不過。D-106 目前 Blocked，等本單完成。來源與證據：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-168-429-retry-split-pm.md 。

**要改的檔：** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-168-unattended-retry-watchdog.md

**衝突條文：**
- FR-168-16：「既有零重試行為不變」。
- AC-168-01：「watchdog 未設定 + 429 → 無新增重試」。
- FR-168-01 末句：「未設定時，維持現行行為（非 2xx → 錯誤上拋，不新增重試）」。
- 功能描述的「無任何重試」已過期：D-048 已加入 503／529／overloaded 重試（預設 2 次，1s、2s）。

**Steps:**
1. 查 Claude Code 官方文件的預設重試：次數、哪些錯誤會重試、退避方式、`CLAUDE_CODE_MAX_RETRIES` 的預設與上限、`Retry-After` 的處理。每個數值附來源 URL 與讀取日期；官方沒寫的明列「官方未載明」，不要推測成官方值。
2. 修訂上列條文，把「未設 watchdog 的預設重試」與「watchdog 選用模式」分成不同 FR／AC。預設重試對標 Claude Code。
3. 新 FR／AC 至少涵蓋：
   - 429 重試，依 `Retry-After` 等待並有上限。
   - 500／502／504、連線錯誤、read timeout 只在尚未輸出文字或 tool_use 前重試。
   - 400／401／403／404 不重試。
   - 額度用盡不重試；寫明能否與暫時性 429 區分、依什麼欄位。不能區分時寫出預設處理。
   - 預設總等待可撐過 30 秒冷卻；等待中有提示，Ctrl+C／SIGTERM 可中斷。
   - 退避含隨機抖動（本機 NIM 限流器排隊超過 90 秒會回 429，同時重試會加重排隊）。
   - 用盡後回報原錯誤，`-p` 結束碼非零。
   - 429 不觸發 fallbackModel（REQ-174 不變）。
   - anthropic 與 moda（OpenAI 相容）兩條請求路徑是否都適用。
4. 不改 watchdog 本身的既有裁決（OQ-1～OQ-9）與 REQ-160 的 fail-fast。若預設重試與 REQ-160 的 agent() 語意有牴觸，在 Reply 寫出條文與建議，由 PM 裁決。
5. 以明確 pathspec commit 該 REQ 檔，在下方 Reply 寫 commit、來源與改動的條文，並通知 pm（wD:pW）。

**Success Criteria:** REQ-168 內沒有條文與上述預設重試衝突；每個官方數值都有來源；PM 可據此把 D-106 改回 Pending。

## Reply

**Done（sa，2026-12-22）：** commit 9a47d7cc8，只含 REQ-168。D-106 可改回 Pending；下列待裁決事項都不擋 D-106。

**改動條文**
- 改寫：功能描述現況、FR-168-01 末句、FR-168-16、AC-168-01、NFR-168-02（補預設模式次數上界）。
- 新增：官方依據表、FR-168-17～25、AC-168-18～31。FR 分為 A. watchdog 模式（FR-168-01～15）與 B. 預設重試（FR-168-16～25）。
- OQ-1～OQ-9 與 REQ-160、REQ-174 未改。

**官方數值（2026-12-22 讀取）**
- 預設重試 10 次，`CLAUDE_CODE_MAX_RETRIES` 上限 15：https://code.claude.com/docs/en/errors 、https://code.claude.com/docs/en/env-vars
- 529 退避起始 500 ms、上限 32000 ms：同上兩頁
- `Retry-After` 至少等這麼久；未啟用 watchdog 時大於 60 秒就停止重試：https://code.claude.com/docs/en/llm-gateway-protocol
- 串流停滯最多重送 1 次：https://code.claude.com/docs/en/errors
- 429 不觸發 fallback：https://code.claude.com/docs/en/model-config
- 官方未載明：529 以外的退避數值、隨機抖動、`-p` 重試用盡的結束碼。REQ 內相應數值標為「ommd 自訂」。

**額度用盡能否區分：** 可以，依 `x-should-retry: false`、`error.details.error_code`、`error.type`、`error.code`（值見 FR-168-20）。欄位都沒有時當作暫時性 429 重試，因為次數與等待有上限。本機 LiteLLM 的實際回應未實測。

**給實作者（D-106）**
1. read timeout 只重試 1 次，不是 10 次。本機限流器的註解記載，逾時重送會讓舊請求繼續占名額。
2. `HttpStatusError` 須保留 `Retry-After`、`x-should-retry` 與結構化錯誤欄位；現在的 200 字摘要不夠用。
3. 現行 `output_started` 把 thinking 也算已輸出，FR-168-18 要求分開判斷。
4. 端點連不上時，預設約 160～200 秒後才報錯（依 10 次重試計算）。測試「連不上」的案例（例：`sa012_json_error_unreachable_endpoint`，D-107 也在改）須設 `CLAUDE_CODE_MAX_RETRIES=1` 或注入零延遲。

**請 PM 裁決（不擋 D-106）**
1. **REQ-160 `agent()`：** FR-160-13 規定 usage／quota 類錯誤 fail fast。能辨識的額度錯誤不重試，兩者一致；但無法辨識的 429 會先重試。建議 `agent()` 也套用預設重試，額度錯誤維持 fail fast。SA-160 尚未實作。
2. **OQ-1 的 watchdog 預設值：** 裁決寫明官方公布後要重新評估，現在官方已公布，且多項不同：
   - `CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS`、usage-limit 與 subagent 等待上限：官方未設定時無上限；ommd 為 30、60、10 分鐘。
   - `CLAUDE_CODE_RETRY_WATCHDOG_USAGE_LIMIT_RECHECK_MS`：官方未設定時不檢查，合法範圍 60000～10800000；ommd 預設 60000，AC-168-04 用的 1000 超出官方範圍。
   - 529 退避兩個變數：官方預設 500／32000，且 watchdog 啟用時無作用；ommd 為 1000／60000，且用於 watchdog。
   - 部分變數的無效值（529 退避兩個、recheck）：官方視為未設定；OQ-7 為啟動報錯。

   建議在 SA-168 派工前另開一單重核。
