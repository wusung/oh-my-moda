**Task ID:** 由推進器 prompt 指定（「請執行 本檔，Task ID: <ID>（qa 已實測…，等 PM 判定）」）
**From:** coordinator（流程，依 AGENTS.md §4.2 C）
**To:** pm
**Assignee:** pm（wD:pW）
**Background:** 使用者 2026-12-06：「調整為 qa 做執行驗收測試。pm 做判定」。CMMI RD SP3.5「確認需求」：部署後由 qa 依 REQ 驗收條件實測並寫驗收檔（`ACCEPT-procedure-qa.md`），**PM 不重測，只判定**：對照 REQ 與 qa 的證據決定接受或退回，標 Done／Redo。
**Scope:** 只判定 prompt 指定的那一個 Task ID；不實測、不改程式碼、不改 qa 的實測內容。
**Acceptance Criteria:**
1. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md` 末尾有「## PM 判定」一節，最後一行是 `ACCEPTANCE PASS` 或 `ACCEPTANCE FAIL`，並 commit 到 main。
2. backlog 該列狀態：PASS → `Done`；FAIL → `Redo`。
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`
**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`（qa 的實測），記下 REQ 路徑與每條的實測結果。
2. Read 該 REQ 的驗收條件，逐條核對 qa 的表：
   - 條件有沒有漏測、有沒有被改寫得比原文寬鬆；
   - 證據是不是真實輸出，能不能支持 ✅；
   - ⏭ 與「原始碼證據」是否可以接受。
3. 判定：
   - **PASS**：每條都有可信的 ✅，或 ⏭ 有合理理由且不影響需求本意。
   - **FAIL**：任一條 ❌，或關鍵條件沒有實測證據。
   - **證據不足、無法判定**：不寫判定行；Bash `herdr agent prompt wD:pT "驗收 <ID> 證據不足：<缺哪幾條>，請 lead 安排 qa 補測"`，貼回傳 JSON，結束本輪。
4. Read 驗收檔最後 3 行，用 Edit 在檔尾加上（old_string 從 Read 輸出逐字複製）：
   ```
   ## PM 判定（<日期時間>）
   <一句理由；FAIL 時列出不符合的條件編號>
   ACCEPTANCE PASS
   ```
   FAIL 時最後一行寫 `ACCEPTANCE FAIL`。
5. Read backlog 該列 → Edit 狀態欄：PASS 改 `Done`，FAIL 改 `Redo`，並在 Notes 加「驗收 FAIL：條件 #n，見 docs/acceptance/<ID>.md」。
6. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "Accept <ID>: PASS|FAIL（PM 判定）" -- oh-my-moda/docs/acceptance/<ID>.md oh-my-moda/docs/requirements/backlog.md`，貼 `git log -1 --stat` 真實輸出（AGENTS.md §4.1 B.7）。
7. Bash：`herdr agent prompt wD:pT "驗收 <ID>：ACCEPTANCE PASS|FAIL（qa 實測、PM 判定），見 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md"`，貼回傳 JSON。FAIL 時 lead 需重新派工。
**Notes:** 不要載入任何 skill；不 prompt 自己；所有指令用 Bash tool 實際執行。本檔是常設程序，不需回覆 Received；每次只處理 prompt 指定的 Task ID。舊流程由 PM 自己實測、已經有 `ACCEPTANCE PASS|FAIL` 的驗收檔維持原樣。
