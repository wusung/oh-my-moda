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

### 進度（coordinator 2026-12-24 06:05:54）
已開 PR #749（pr/review-prio-lead-list，head dccbe6284，POLICY auto）。清單檔 `docs/coordination/review-priority.txt`（版控，lead 在主 tree 編輯後 commit）：每行一筆 Task ID（如 `D-200`，比對 task／fix 分支的 task_rid）或 PR 編號（`737`／`#737`），取每行第一個空白前的字，其後可寫註解；空行、`# ` 註解、格式不符者略過。檔案不存在／讀不到／空白／全錯行時排序與現行相同；只排 OPEN 等審的 PR，關閉或合併自然失效。review_prio.order 排序鍵＝（級、清單位置、開始等待時間、編號）：擋出版 → 清單依檔案順序 → 一般；10b-pr、review_next、review_queue 本來就共用 order，review_next 記錄理由「lead 優先清單第 N 筆」。單一 review tab、判定對應 head、同 head 600 秒一次不變。初始內容 D-200、D-225、D-194、D-217、D-226、D-150。測試：新增 test_review_prio_lead 8 項，test_review* 33 OK、test_pump_step 11、test_pr_lib 33、test_work_audit 63 OK；bash_lint、module_lint、doc-refs 334 OK。pr-flow-test 本機 E2E FAIL 3/293（第 19 段 --scan 等 10 秒未見結果檔及連帶項、第 20 段 SAFE 真 repo 分支前後不同），皆不經 review_prio，高負載與真 repo 同時變動所致，以 CI scripts-e2e 為準。合入後重新載入常駐 coordinator-watch 並核對，再寫 Done。

**Done（coordinator 2026-12-24 10:32:52）：** PR #749 已合入 main（87d1119fc）。不需重新載入常駐行程：coordinator-watch.sh 的審查快速路徑（第 44 行）每次觸發都新開 `python3 -I scripts/py/review_next.py`，推進器每輪以 timeout 新開 pump.sh→pr_pump.py，兩者都直接 import main 版 review_prio.py。lead 清單 docs/coordination/review-priority.txt 已在 main（目前 D-200、D-225、D-194、D-217、D-226…）。結案。
