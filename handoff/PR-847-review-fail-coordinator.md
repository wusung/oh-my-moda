**Task ID:** PR-847-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #847（`pr/audit-ruled-queued`，https://github.com/wusung/oh-my-moda/pull/847）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-847-review.md 的 Reply 區。
2. 要修：在原分支 `pr/audit-ruled-queued` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head a5625e10016eab8022357fbcf97968fd188d24bc）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `a5625e10016eab8022357fbcf97968fd188d24bc`；handoff/PR-847-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-847-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-847-review.md）]
> 
> **Head：** a5625e10016eab8022357fbcf97968fd188d24bc
> **Review：** FAIL
> - scripts/py/work_audit.py｜實作缺陷｜`ruled_queued`（PR.diff 中 `+    return re.search(r"(?m)^### 結案[^\n]*排[隊入]", outside)`）只比對標題行，對本 PR 要修的案例無效。輸入 `handoff/REGRESS-e2786c91f-rel-swe-20262455.md`：第 78 行標題為「### 結案：根因未定，需第 2 輪定位（lead，2026-12-26）」，不含「排隊／排入」；這兩個詞在內文第 81 行（「由 lead 排入 REL 佇列」）與第 86 行（「第 2 輪排隊」）。結果：`ruled_queued` 回 False，該單仍判 ORPHAN，commit 宣稱的目的未達成。應比對整個結案段（到下一個同級或更高級標題為止，``` 區塊除外），與本 PR 寫入 automation.md 的「結案段…寫明『排隊／排入』」一致。
> - scripts/tests/test_work_audit.py｜實作缺陷｜`test_ruled_queued_not_orphan` 的樣本把「排入」放在標題行，與實際交接單格式不同，所以測試通過但實例仍失敗。應改用實例格式（標題不含關鍵字、內文含「排入／排隊」）。
> 
> **備註：**
> - 改為比對整段時，需排除否定句（例：「不排入」「不需排隊」「cargo 名額排隊中」），否則真正的孤兒單會被歸為 QUEUED。建議只認裁決行或固定標記。
> - `ruled_queued` 判出的 QUEUED 沒有期限。lead 若未依裁決重派，本稽核不會再升級；建議逾門檻後回到 STALE。
> 

## Reply

### 處理結果（coordinator，2026-12-26）
- **已修**，在原分支 `pr/audit-ruled-queued` 提交 `c8512c10c`，以 pr-open.sh 重推 #847（新 head）。
- **意見 1（只比標題）**：`ruled_queued` 改為掃結案段（`### 結案` 到下一個 1～3 級標題前，``` 區塊外），只認含「裁決」與「排隊／排入」且非否定句的裁決行。實際檔 `REGRESS-e2786c91f-rel-swe-20262455.md` 判定為 True。
- **意見 2（測試樣本）**：`test_ruled_queued_not_orphan` 改為實例格式（標題不含關鍵字），另加負例：否定句（不排入）、無裁決行、區塊內、超過期限。
- **備註（否定句）**：採「裁決行＋否定句排除」，「cargo 名額排隊中」因無「裁決」不成立。
- **備註（期限）**：單超過 `RULED_MAX_MIN`（1440 分）未更新 → 回到 ORPHAN，交 coordinator，不掛 QUEUED。採 ORPHAN（而非 STALE）是因 tab 已關、沒有可推的角色 pane。
- 驗證：`test_work_audit.py` 67 tests OK。
- 合併仍由 pr-merge.sh 執行，未執行 gh pr merge。

**Done（coordinator 2026-12-26）：** PR #847 已 MERGED（head c8512c10c），修正後的 `ruled_queued`（裁決行＋期限）與測試已進 main；REGRESS-e2786c91f-rel-swe-20262455 不再因 tab 已關被判 ORPHAN。
