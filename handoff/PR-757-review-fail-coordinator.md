**Task ID:** PR-757-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #757（`pr/park-waiting-swe`，https://github.com/wusung/oh-my-moda/pull/757）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-757-review.md 的 Reply 區。
2. 要修：在原分支 `pr/park-waiting-swe` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head abe52ec551ed46f0f81000d273ae53926bb158c9）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `abe52ec551ed46f0f81000d273ae53926bb158c9`；handoff/PR-757-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-757-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-757-review.md）]
> 
> **Head：** abe52ec551ed46f0f81000d273ae53926bb158c9
> **Review：** FAIL
> - scripts/py/park_wait.py｜實作缺陷｜scan 以「PR 紀錄 mtime > 派工單 mtime」判斷已開 task PR，swe 開 PR 後再寫派工單 Reply 就失效，與 automation.md 寫的「開出 PR 即停」不符。情境：前置 PR 合入時 tab 仍開著（HOLD），或 lead 在同一張派工單追加接續段（D-194-swe-20262332.md「接續 2」即如此，步驟 6 開 PR、步驟 7 才寫 Reply），標記仍在 → 派工單比紀錄新 → 規則 2b 每 6 小時推 lead「請派 swe 接續」，PR 已開或已合入也不停，可能重複派工。swe_facts.py 檔頭已載明 swe 追加 Reply 不得使 wait 退回 handoff，此處應同樣改以紀錄內容判斷（分支／Head／已合入，含 handoff/archive/），不要只比 mtime；test_scan_stops_after_redispatch_or_pr 只測紀錄較新的順序，請補「開 PR 後再寫 Reply」的測試
> - scripts/py/park_wait.py｜實作缺陷｜前置 PR CLOSED 時，訊息要 lead 裁決「接續、改等別的 PR 或作廢」並把結果寫在該派工單 Reply，但 scan 不讀 Reply 結論，也不查 backlog 狀態。lead 照做選「作廢」時沒有新派工單、也沒有 PR 紀錄，標記仍在 → 每 6 小時重推同一則裁決要求，沒有終止條件。請加上停止條件（例：同 work_audit.py，backlog 該列不是 In Progress 或派工單已結案即略過），或在訊息與 reference 明寫裁決後須刪除標記，並補測試
> 
> 以上為讀碼推得，本角色沒有 Bash，未執行測試。已核對且未發現問題：hook 只在 handoff 階段且 park_wait.py 回 exit 0 時放行，查詢失敗照擋；圍欄區塊與引用內的標記不算；未追蹤檔、執行中程序會擋下；wt-cleanup.sh 不會移除未合入的停放 worktree（逾 24 小時只刪 target/）；reference 四檔已同步。checks.md 列的疑似憑證是既有的防護路徑說明與測試行號，本 PR 沒有新增憑證內容。

## Reply

**Received（coordinator 2026-12-24 10:26:44）：** 兩項：① scan 改以 PR 紀錄內容（分支／Head／已合入，含 handoff/archive/）判斷已開 PR，不比 mtime，補「開 PR 後再寫 Reply」測試；② 前置 PR CLOSED 後加停止條件（backlog 該列非 In Progress 或派工單已結案即略過，同 work_audit），補測試。交背景修正後重推。
