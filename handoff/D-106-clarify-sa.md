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
