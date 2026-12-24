**Task ID:** PR-714-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #714（`pr/pump-3e-negated`，https://github.com/wusung/oh-my-moda/pull/714）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-714-review.md 的 Reply 區。
2. 要修：在原分支 `pr/pump-3e-negated` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 04a09ab9a0ce404e5c8c93feba8d34809856dcc4）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `04a09ab9a0ce404e5c8c93feba8d34809856dcc4`；handoff/PR-714-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-714-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-714-review.md）]
> 
> **Head：** 04a09ab9a0ce404e5c8c93feba8d34809856dcc4
> **Review：** FAIL
> - .claude/skills/oh-my-moda-workflow/reference/roles.md｜實作缺陷｜搶佔規則改了但規則正本沒有同步。lib-roles.sh 規則 3e 註解寫明正本是 roles.md lead 一節「出版阻斷單搶佔 swe 名額」（第 62 行），該節規定出版阻斷單「不得因名額已滿而等待」，且「不得搶佔」只列出版阻斷單與已交合併單的 swe。本 PR 新增第三種不搶佔對象（開放線正式版條件，swe_slots 第 7 欄 2）；名額全被這類任務佔滿時，blocker_idle_msg 會要 lead 等「名額一釋出立即派」，與正本直接衝突，而訊息本身又引用該節。backlog 目前已有多項任務標為 v0.11.0 正式版條件、功能 swe 上限為 2，這個情況容易發生。請在該節補上這個例外，並寫明名額全為正式版條件任務時如何處理（等待，或由 lead 裁決）。
> - scripts/py/review_prio.py｜實作缺陷｜第 25 行另有一份相同的 BLOCKER_REF_RE，docstring（第 12 行）註明「同 lib-roles.sh BLOCKER_REF_RE，規則 3e 的出版阻斷單辨識」。本 PR 刪除 lib-roles.sh 的該變數、改以 blocker_ref.py 為正本，但沒有改這份，註解因此指向不存在的變數，兩邊判定也不再一致：派給 swe 且寫「不擋出版」的單，規則 3e 不算出版阻斷，審查佇列（規則 10b-pr）仍算擋出版而讓它的 PR 插隊；automation.md 規則 10b-pr 所寫「規則 3e 的出版阻斷字樣」也不再成立。請改為 import blocker_ref 的 refs_blocker，並在 test_review_next.py 補否定寫法案例。
> 
> 其餘核對結果：否定片語先刪除再比對、肯定與否定並存仍命中、正式版條件的否定與已出版判定、preempt_pick 只選第 7 欄 0，邏輯與 commit 宣稱一致；automation.md 規則 3e 與 scripts.md 已同步。未發現繞過防護、憑證外洩、無關改動或備份檔。本審查只讀，沒有執行測試。

## 退回（head c4c4e90fd79d1d75072a5cb3298d364cf1a03230）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `04a09ab9a0ce404e5c8c93feba8d34809856dcc4`；handoff/PR-714-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-714-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `c4c4e90fd79d1d75072a5cb3298d364cf1a03230`；handoff/PR-714-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-714-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-714-review.md）]
> 
> **Head：** c4c4e90fd79d1d75072a5cb3298d364cf1a03230
> **Review：** FAIL
> - .claude/skills/oh-my-moda-workflow/reference/roles.md｜實作缺陷｜前次退回（head 04a09ab9a）的第 1 項未修：本 head 的 diff 沒有改這個檔，main 現況也沒有補。lib-roles.sh 規則 3e 註解寫明規則正本是 roles.md lead 一節「出版阻斷單搶佔 swe 名額」（第 62 行）；該節規定出版阻斷單「不得因名額已滿而等待」，「不得搶佔」只列出版阻斷單與已交合併單的 swe。本 PR 新增第三種不搶佔對象（開放線正式版條件，swe_slots 第 7 欄 2），名額全被這類任務佔滿時，blocker_idle_msg 要 lead 等「名額一釋出立即派」，與正本衝突。請在該節補上這個例外，並寫明名額全為正式版條件任務時如何處理（等待，或由 lead 裁決）。
> - scripts/py/review_prio.py｜實作缺陷｜前次退回的第 2 項未修：本 head 的 diff 沒有改這個檔，main 現況第 25 行仍是舊字樣的複本，第 58 行直接用它比對。本 PR 刪除 lib-roles.sh 的 BLOCKER_REF_RE 後，第 12 行 docstring「同 lib-roles.sh BLOCKER_REF_RE」指向不存在的變數；派給 swe 且寫「不擋出版」的單，規則 3e 不算出版阻斷，審查佇列仍算擋出版而讓它的 PR 插隊，automation.md 規則 10b-pr 所寫「規則 3e 的出版阻斷字樣」也不再成立。請改為呼叫 blocker_ref.refs_blocker，並在 scripts/tests/test_review_next.py 補否定寫法案例。
> 
> 退回單 handoff/PR-714-review-fail-coordinator.md 的 Reply 仍是空白，沒有不修的理由；本 head 的 commit 清單只有前次已審的 04a09ab9a。其餘核對：否定片語先刪除再比對、肯定與否定並存仍命中、正式版條件的否定寫法與已出版判定、preempt_pick 只選第 7 欄 0，邏輯與 commit 宣稱一致；automation.md 規則 3e 與 scripts.md 已同步；未發現繞過防護、憑證外洩、無關改動或備份檔。本審查只讀，沒有執行測試。

## Reply

**Received（coordinator 2026-12-24 04:41:30）：** 週額度中斷後接續：最新一輪退回意見交背景修正（先合 main），重推後在此寫 Done。

### Done（coordinator 2026-12-24 05:33:07）
已修正並重推 PR #714，新 head ada6de9f8（已合入 main，POLICY auto，無衝突標記）。(1) roles.md lead 節「不得搶佔」加入開放線正式版條件任務（blocker_ref.py slot＝2）；名額全不可搶佔時等名額釋出後立即派，lead 可裁決搶佔並於 Reply 寫理由；lib-roles.sh blocker_idle_msg 提示與 automation.md 規則 3e 同步。(2) review_prio.py 刪除 BLOCKER_REF_RE 複本，改用 blocker_ref.refs_blocker()；新增 test_blocker_negated_wording（舊程式 FAIL，blocker_ids 多出 D-193、D-194、D-196）；automation.md 10b-pr、scripts.md 同步。另修 pump-blocker-test B3 上報項：檢查前 touch 重設建立時間，消除分鐘邊界偶發 FAIL（重複的 #748 已關閉）。測試：test_blocker* OK、test_review_next 15 OK、pump-blocker-test 140 PASS、bash_lint、module_lint、doc-refs 334 OK。

**Done（coordinator 2026-12-24 08:51:39）：** PR #714 已合入 main，退回意見已在重推的 head 修正；結案。
