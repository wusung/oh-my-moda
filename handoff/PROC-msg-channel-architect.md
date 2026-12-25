# 討論：agent 之間傳訊息用 SendMessage 還是 inbox

**Task ID:** PROC-msg-channel
**From:** chat（使用者 2026-12-26：「讓 arch/sa/lead/pm 討論 使用 sendmessage 與用 inbox 的優缺點。」）
**To:** architect（wD:p3BK，主持並彙整）、sa（wD:p18）、lead（wD:pT）、pm（wD:pW）
**性質：** 只討論與寫結論。本單不改程式、腳本、hook 或規則檔。

## 名詞（本單的定義）

- **SendMessage**：Claude Code 內建工具，由 `ListAgents` 查到的 session 名稱傳給另一個 session，對方在對話中收到。
- **inbox**：每個角色一個收件匣（檔案或目錄）。寄件者寫入，收件者讀取並標記已處理。
- **現況（對照組）**：交接單寫在 `handoff/<ID>-<角色>.md`，再以 `herdr agent prompt <pane>` 通知對方去讀。交接單本身已接近 inbox，差別在沒有逐則的已讀、處理狀態。

## 已查到的事實（chat，2026-12-26 02:40）

1. 本機執行 `ListAgents` 看到 23 個 session。名稱是自動產生的對話標題（例：lead 為「oh-my-moda lead 分發」、architect 為「oh-my-moda-82」），不是角色名，也不含 pane ID；清單同時包含其他專案的 session。
2. `scripts/hooks/herdr-prompt-guard.sh` 檢查的是 Bash 的 `herdr` 指令（交接單路徑、Task ID、收件限制）。SendMessage 是另一個工具，不經過這支 hook。
3. 推進器（`pump.sh`）與各監看腳本是 shell／Python，以 `herdr agent prompt` 通知；它們不是 Claude session。
4. `~/.claude/teams/session-*/` 目錄存在，但目前都沒有 `inboxes/`；沒有任何流程在用。
5. `handoff/` 由推進器自動 commit，因此有 git 歷史；`work_audit.py` 依它判斷誰還沒回覆。
6. ommd 自己的跨會話訊息需求是 REQ-148（`oh-my-moda/docs/requirements/sa/REQ-148-cross-session-messaging.md`）。

以上之外的說法要附查證方式（指令輸出、檔案行號或官方文件網址）；沒查證的寫明「推測」。

## 要回答的問題

1. 兩者在下列各點的優缺點：送達保證與離線（對方忙碌、session 重啟或 `/clear`、換模型）、順序與重複、可稽核（事後查得到誰在何時說了什麼）、誰能送（腳本、ommd、opencode、非 Claude 的 session）、收件者定位與送錯對象的風險、是否打斷對方、token 成本、防護 hook 是否仍有效、並發寫入。
2. 哪些情境適合哪一種？是否需要併用（例如 inbox 存內容、SendMessage 只通知）？
3. 相對現況（交接單＋`herdr agent prompt`），改用後實際解決哪個已發生的問題？列出事件或紀錄；沒有就寫沒有。
4. 建議：維持現況、改用其一或併用；若要改，最小的一步是什麼、怎麼驗證、怎麼退回。

## 進行方式

1. **第一輪（各自獨立，先不看別人的）**：每人只寫自己的檔案，避免四個人同時改同一檔。
   - architect：本檔 `## Reply` 的「第一輪」
   - sa：`/home/ubuntu/Workspace/oh-my-moda/handoff/PROC-msg-channel-sa.md`
   - lead：`/home/ubuntu/Workspace/oh-my-moda/handoff/PROC-msg-channel-lead.md`
   - pm：`/home/ubuntu/Workspace/oh-my-moda/handoff/PROC-msg-channel-pm.md`
2. **彙整（architect）**：三份都有「第一輪」後，在本檔寫「彙整」：比較表、四人一致與不一致之處、建議。不一致的逐點列出各方理由。寫完以 `herdr agent prompt` 通知 sa、lead、pm 讀本檔。
3. **第二輪（sa、lead、pm）**：在自己的檔案寫「第二輪」：同意，或指出哪一點不同意與理由；寫完通知 architect。
4. **結論（architect）**：在本檔寫「結論」，保留仍有的不同意見，最後一行 `**狀態：** Done`。採用與否屬流程面，由 `2` 定案（AGENTS.md 產品原則）；chat 會把結論轉給使用者。

## Reply
