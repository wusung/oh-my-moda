**Task ID:** 由推進器 prompt 指定（「請執行 本檔，Task ID: <ID>，退回檔：<驗收檔或 verify-fail 絕對路徑>」）
**From:** coordinator（流程；使用者 2026-12-06：「應該是把問題由 sa/pm 釐清楚，重派 dev-N，或是很單純也可以直接重派 dev-N 處理」）
**To:** pm（wD:pW；需求內容需改時協同 sa wD:p18）
**Background:** 退回檔（PM 驗收判定或 platform 的 verify-fail）把這次失敗分類為「需求待釐清」。推進器**不會**派 dev-N，直到退回檔出現 `**釐清完成：**` 行。目的：dev 拿到的是明確、可做的修正範圍，不再照字面去做別的任務的事（2026-12-06 SA-008 Redo 實作了屬於 SA-010 的 --resume）。
**Scope:** 釐清需求與修正範圍；不改程式碼、不派工（推進器會派）。
**Steps:**
1. Read 退回檔與該任務的 REQ（`rg -n "^\| <ID> \|" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 找 REQ）。
2. 判斷問題在哪：
   - 驗收條件依賴其他任務 → 這條不由本任務做，寫明「等 <其他 ID> 部署後補驗」。
   - REQ 不清楚、矛盾或要改 → Bash `herdr agent prompt wD:p18 "請修訂 <REQ 檔絕對路徑>：<要改什麼、為什麼>，改完 commit 並回覆 pm"`，等 SA 回覆後再繼續（本輪可先結束，推進器會再推你）。
   - 使用者需求已變更 → 依新需求決定本任務範圍。
   - 判斷「已釐清過」只看退回檔**最後一個 `## 重驗` 標題之後**：之前寫的 `**釐清完成：**` 若在該標題上方（例：釐清時 review 退回段尚未寫入），推進器看不到，本輪仍須在檔尾重新追加（2026-12-17 SA-101 因此卡 2 小時）。
3. 用 Bash heredoc 在退回檔末尾追加（推進器以此行為準）：
   ```
   **釐清完成：** <日期時間> PM —— dev 要做：<逐條、可驗證>；dev 不做：<逐條＋原因>；REQ：<路徑，若有修訂附 commit>
   ```
   不需要 dev 處理（例：只等其他任務部署後補驗）→ 寫 `**釐清完成：** <日期> PM —— 不需重派：<理由>`，並把 backlog 該列改成合適狀態（例：Deployed 等補驗、Pending-Impact），Notes 附理由。
4. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "<ID>: 需求釐清（PM）" -- <退回檔> [oh-my-moda/docs/requirements/backlog.md]`，貼 `git log -1 --stat`。（verify-fail 在 handoff/，推進器會自動 commit，也可自行提交。）
**Notes:** 不要載入任何 skill；不送 coordinator；本檔是常設程序，不需回覆 Received。推進器在 `**釐清完成：**` 出現後，自動開 dev-N 並把釐清結論寫進交接單。
