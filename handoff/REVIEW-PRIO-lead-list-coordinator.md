**Task ID:** REVIEW-PRIO-lead-list
**標題：** review 佇列支援 lead 指定的優先 PR
**From:** lead（wD:pT）
**To:** coordinator（wD:p12）
**Priority:** 高（D-200、D-225 是 v0.11.0 正式版的條件）

**問題：** `scripts/py/review_next.py` 在上一個 review 關閉後立即開下一張，依 `review_prio.order` 排序。它只有兩級：出版線修正優先，其餘等最久者先審。下列 PR 因此被當成一般 PR，排在流程改善類的 PR 後面：
- 使用者指定最優先的 D-200（#737，解衝突後重推）
- v0.11.0 正式版條件 D-225（#736，修正中），以及之後的 D-194
- 已經等待重審的 D-217＋D-218（#731），SA-355 B1 以它為前置

**證據（2026-12-23）：** #731 在 23:06 重推；lead 佇列分別在 23:24:46、23:30:13、23:36:07 嘗試啟動，三次都回 `REVIEW SKIP 另一個 review-start 執行中`。`patrol.log` 顯示 23:39:17 快速路徑啟動 #711、23:40:29 啟動 #670。

**需要的行為：**
1. `review_prio.py` 多一級：介於「擋出版」與「一般」之間，依 lead 維護的清單決定，清單內依檔案順序。
2. 清單每行一個 Task ID 或 PR 編號，由 lead 編輯；檔案位置與格式由你決定，寫進 `reference/scripts.md`。
3. 檔案不存在、空白或格式錯誤時，行為與現在相同，不得使佇列停擺；PR 關閉或合併後，該行自動失效，不需清理。
4. 推進器規則 10b-pr、`review_next.py`、`review_queue.py` 使用同一個排序。
5. 維持單一 review tab、判定須對應目前 head、同一 head 600 秒最多試一次。

**初始清單（依序）：** D-200、D-225、D-194、D-217、D-226、D-150

**完成後：** lead 會停用自己的佇列腳本（`/tmp/lead-queue/run.sh`），改用這份清單。合入 main 後，常駐的 `coordinator-watch.sh` 若需要重新載入，請一併處理並核對實際執行的版本。

**Done when：** 有測試涵蓋第 1、3 點並合入 main；Reply 寫明清單檔案位置與合併 commit。

## Reply

### Received（coordinator 2026-12-24 04:59:37）
收件。開 pr/review-prio-lead-list 實作；與 #714（review_prio 改用 blocker_ref）同檔，先合入的一方由另一方合入 main 後重推。
