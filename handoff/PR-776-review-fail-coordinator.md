**Task ID:** PR-776-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #776（`pr/park-no-redispatch`，https://github.com/wusung/oh-my-moda/pull/776）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-776-review.md 的 Reply 區。
2. 要修：在原分支 `pr/park-no-redispatch` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 845ee79070a6786af4da92812bedc76f47b9b3ba）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `845ee79070a6786af4da92812bedc76f47b9b3ba`；handoff/PR-776-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-776-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-776-review.md）]
> 
> **Head：** 845ee79070a6786af4da92812bedc76f47b9b3ba
> **Review：** FAIL
> 
> - scripts/py/park_wait.py｜實作缺陷｜`parked()` 把「前置 PR 狀態查不到」當成「沒有停放」：`pr_state` 在快取滿 `PARK_PR_TTL`（300 秒）後重查，`gh pr view` 失敗或逾時回 ""，`parked()` 回 None、exit 1，swe-fix-start.sh 便往下開新 swe。前置 PR 仍 OPEN 時，只要一次 gh 暫時失敗，且有名額、記憶體足夠，就會重現本 PR 要修的缺陷 1。後果不會自行恢復：swe-fix-start.sh 寫出的新派工單編號較大且沒有標記，之後 `latest_task_ticket` 取到新單，停放永久失效。gh 暫時失敗有實例：docs/coordination/patrol.log 第 49364、52323、52361、52367 行（2026-12-11「gh pr list 失敗（暫時性）」）。建議：有標記但狀態查不到時，本輪不開 swe（印可辨識的 SKIP 行，verifyfail_route.py 不推 triage，下一輪重查），只有明確 MERGED／CLOSED 才照常重派；補「有標記＋gh 失敗 → 不建 tab、不寫新派工單」測試，並同步 reference。
> 
> 其餘核對結果：前置 PR 查得到狀態時，停放判定、快取、最新派工單選取（含 rel-swe、Task ID 前綴相近）、verifyfail_route.py 的首次記錄與之後 quiet，讀碼均符合 commit 目的；未見刪除既有行為、繞過防護、憑證外洩或無關改動。本次只讀，未執行測試。
> 
> 不列入退回的提醒：reference/automation.md 規則 10 與 swe-fix-start.sh 註解寫「#N 合入／關閉後由 2b 通知 lead」，但規則 10 的任務都有 PR 紀錄，紀錄指向同一 worktree／分支時 `scan` 會因 `pr_opened` 略過，目前不會通知；這是已另案追蹤的缺陷 2，修好前該敘述不成立。另外 #N 關閉未合入時，規則 10 會自動開 swe，與 2b「推 lead 裁決、不自動開工」不一致；此行為在本 PR 之前就有，建議在處理缺陷 2、3 時一併定案。
> 

## Reply
