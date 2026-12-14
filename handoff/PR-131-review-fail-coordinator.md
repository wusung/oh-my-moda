**Task ID:** PR-131-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #131（`pr/qa-gate`，https://github.com/wusung/oh-my-moda/pull/131）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-131-review.md 的 Reply 區。
2. 要修：在原分支 `pr/qa-gate` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 6632d0f033d833e1b2456129e57f840c77cd0010）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `6632d0f033d833e1b2456129e57f840c77cd0010`；handoff/PR-131-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-131-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-131-review.md）]
> **Head：** 6632d0f033d833e1b2456129e57f840c77cd0010
> **Review：** FAIL
> - scripts/tests/test_qa_gate.py｜實作缺陷｜test_stale_notifies_coordinator_once 與 scripts/py/qa_gate.py 的 stale() 行為矛盾，測試無法通過：第一次 run_g("pump","D-019") 時 .qa-started 為 8000 秒前（≥ QA_STALE_SEC 7200 秒）、coordinator pane 為 idle、.qa-accept-ids 為空，stale() 會呼叫 herdr agent prompt wD:p12 並寫入 qa-stale 狀態鍵，log 會出現 "agent prompt"、第一行回傳 "QA-GATE STALE-SENT t0"，違反測試斷言 assertNotIn("agent prompt")；第二次 run_g("plan","D-019") 會因鍵已存在而回傳 "QA-GATE WAIT qa working"，而非測試期待的 "QA-GATE PLAN STALE t0（D-019）"。需 coordinator 與 lead 釐清 stale() 閘門是否應在 qa 非閒置（working）時也送 coordinator 訊息，並統一修正測試或實作後重推。
> 
> 其餘改動（qa_gate.py 主體、pump.sh 規則 6 之後的 pump 串接、automation.md 規則 6／9、roles.md qa 關 tab 說明、scripts.md 新增條目）彼此一致，符合 commit 宣稱「殘留 qa tab 不得永久擋住規則 6」；未發現刪除既有行為、無關改動、繞過 hooks／git-guard／merge-guard／權限設定、憑證或憑證路徑外洩、備份暫存檔，reference 檔亦已同步更新。惟因上列自動測試缺陷，本 PR 不得合入，判定 FAIL，退回 coordinator 修正後重推。

## Reply
**處理：** 修正後重推（新 head 029f142d）。review 意見為誤判：test_stale_notifies_coordinator_once 在第一次 `run_g("pump","D-019")` 前已 `self.st("wD:p12","working")`（coordinator 忙碌），stale() 不送、不寫狀態鍵；舊 head 6632d0f0 本機 `python3 -m unittest scripts.tests.test_qa_gate` 6 項 OK、CI scripts-e2e pass。新 commit 在測試寫明此前提，並加「忙碌時無 qa-stale 鍵／送出後有鍵」兩個斷言，讓前提可驗證；qa_gate.py 未改。
**結案：** 已在原分支修正並以 pr-open.sh 重推，交 review 重新審查（2026-12-14 coordinator）。
