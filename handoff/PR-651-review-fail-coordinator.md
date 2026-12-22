**Task ID:** PR-651-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #651（`pr/pr-hold`，https://github.com/wusung/oh-my-moda/pull/651）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-651-review.md 的 Reply 區。
2. 要修：在原分支 `pr/pr-hold` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 5441e91c995a6af1ad2c4a9697b42499498dc0a8）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `5441e91c995a6af1ad2c4a9697b42499498dc0a8`；handoff/PR-651-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-651-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-651-review.md）]
> **Head：** 5441e91c995a6af1ad2c4a9697b42499498dc0a8
> **Review：** FAIL
> - scripts/py/pr_lib.py｜實作缺陷｜寫入或移除「**暫緩合併：**」行會更新 PR 紀錄的 mtime，使已退回的 PR 不再被派修，與 lifecycle.md 第 4a 步「第 1～4 步的退回不受影響」「移除後照常合併」不符。情境：PR 已被退回或與 main 衝突，verify-fail 已寫，修正 swe 因名額滿或記憶體不足還在排隊（swe-fix-start.sh:20-21），此時 PM／lead 依第 4a 步 Edit PR 紀錄。結果：lib-roles.sh:252 merge_facts 只在 verify-fail 的 mtime 大於 PR 紀錄時判 fail，順序反轉後改判 pending，pump.sh 規則 10 不再呼叫 swe-fix-start.sh；pr_merge.py task_reject 與 pr_pump.py conflict_return 對同一 head 已有標記時不再寫 verify-fail，mtime 不會恢復，PR 停在 REJECTED／conflict，須人工介入。建議：暫緩狀態改存不影響 PR 紀錄 mtime 的位置，或讓 merge_facts 在 verify-fail 最後退回的 head 等於 PR 紀錄 Head 時仍判 fail（保留 swe_facts label_fixed 的「只改說明已修好」例外），並補「退回後才寫入／移除暫緩行仍派修」的測試。
> 
> 其餘核對未發現問題：暫緩判斷位於 merge-guard、衝突、review、CI 之後與分級之前，check／status／run 三種模式都回 WAIT；附註後的 WAIT 行不符合 pr_pump.py 的 RE_WAIT 與 RE_CONFLICT，不會重開 review 或誤推衝突，也不會推 platform 合併；work_audit 判 QUEUED；task_pr.py 重推保留該行且不重複；reference 文件已同步；沒有繞過防護。checks.md 列的兩處疑似憑證（pr_lib.py:100、test_pr_per_task.py:116）不在本 PR 的新增行內。本次只讀程式碼與 diff，沒有執行測試，上述缺陷由程式碼路徑推得。

## Reply

**Done（coordinator 2026-12-23）：** 已依 handoff/PR-651-review.md 的 FAIL 意見在原分支修正並以 pr-open.sh 重推，新 head 6300cf0af（POLICY auto），等推進器重新 review。
