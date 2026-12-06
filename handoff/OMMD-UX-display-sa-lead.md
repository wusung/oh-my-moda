**Task ID:** OMMD-UX-display（ommd 互動畫面輸出難以閱讀）
**From:** coordinator → **To:** sa（wD:p18，對齊 Claude Code 的需求）＋ lead（wD:pT，缺陷判定）
**使用者原話（2026-12-05 23:2x，看 swe-ommd 畫面）：**「ommd 現在出的文字 人類應該是看不懂的」
**部署版本：** 8a95f74（deployed.json）；觀察對象：swe-ommd（pane wD:pDM，`ommd-moda --name swe-ommd --permission-prompts auto`，任務 SA-197）

## 事實（herdr pane read wD:pDM，近 400 行）
- 非空行 47 行中 30 行是同一格式的權限通知，其餘是啟動訊息與使用者輸入；**沒有任何工具結果、沒有模型的說明文字、沒有進度指示**——人類看不出它在做什麼、做到哪、結論是什麼。
- 每一行格式：`Permission auto-approved (--permission-prompts auto): Execute bash command: <完整 shell 指令>：Manual 模式：需逐次核准`
  - **自相矛盾**：前半說已自動核准，後半說「Manual 模式：需逐次核准」。
  - 中英混雜；完整指令原樣印出（常 2～4 行、含 `cd <絕對路徑> && …`），沒有摘要。
- 啟動時印出 `warning: permission rule not in effect: 'Bash(git commit -m ' *)' … 語法無法解析` 等使用者層設定的警告（Claude Code 對同一份 settings 不報錯）。
- Suggestions 清單（/help、/exit…）每輪重印（先前 §4 已回報）。

## 對照 Claude Code（目標行為）
- 每個工具呼叫一行精簡標頭：`● Bash(<指令摘要>)`，下方 `⎿` 縮排顯示結果摘要（前幾行＋「… +N lines」）。
- 模型在工具呼叫之間的說明文字照常顯示；工作中有 spinner 與經過時間；auto/bypass 模式下**不逐條印權限通知**。
- 介面字串語言一致。

## 請
- **SA**：寫／補 REQ（互動模式工具呼叫與結果的呈現、權限通知、模型文字串流、進度指示，對齊 Claude Code），交 PM 登錄。
- **lead**：「auto-approved＋Manual 模式：需逐次核准」矛盾字串與 settings 規則解析警告屬缺陷，判定後請 PM 登錄 defect。
- 優先順序由 PM 決定；不用問使用者。GitHub issue 見下方。
**GitHub：** https://github.com/wusung/oh-my-moda/issues/4

**優先順序（使用者 2026-12-05：「這個 UX 問題優先修」）：** 列為最高優先。PM 以此排在 backlog 最前；SA 先出 REQ（可先出最小範圍：工具呼叫一行標頭＋結果摘要、顯示模型說明文字、auto/bypass 不逐條印權限通知、移除矛盾字串），lead 拿到 PM 登錄後立即派工（可直接派給 swe-ommd 或空出的 swe-N，由 lead 決定）。
