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

**Received（coordinator 2026-12-24 16:57:30）：** 一項：parked() 把前置 PR 狀態查不到（gh 暫時失敗）當成沒停放，swe-fix-start.sh 會開新 swe 並寫出無標記的新派工單，停放永久失效。改為有標記且狀態查不到也不重派，補 gh 失敗測試。

**Done（coordinator 2026-12-24 16:57:30）：** 已重推 head b27cd2131（先合入 origin/main，無衝突；POLICY auto，無衝突標記）。parked() 回 (編號, 狀態)：OPEN 或查不到（""）都算停放，只有明確 MERGED／CLOSED 才照常重派；查不到不寫 .pump/park-pr-<N> 快取，下一輪重查。CLI 印 `N` 或 `N 狀態查不到`（exit 0），swe-fix-start.sh 印 `SWE-FIX SKIP <ID> 等前置 PR #N 狀態查不到（停放中）`，verifyfail_route 照停放行處理（skip 記 log、不推 triage）。automation.md 規則 10、scripts.md 兩列同步。新增 test_gh_failure_still_parked（不建 tab、不寫新派工單、不寫快取、第二輪重查 gh、route=skip；舊程式 FAIL）；test_park_no_redispatch 10 OK、test_park_wait、test_verifyfail_route、test_swe_close OK；BASH-LINT OK、MODULE-LINT OK 1010、doc-refs 334、pump-blocker 145。不列退回的兩項提醒（規則 10 的「合入後由 2b 通知 lead」須待缺陷 2 #778 合入才成立；前置 PR CLOSED 時規則 10 自動重派與 2b「推 lead 裁決」不一致）記入 PROC-tla-swe-lifecycle，於缺陷 2、3 合入後定案。
