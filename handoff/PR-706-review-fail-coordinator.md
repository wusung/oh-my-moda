**Task ID:** PR-706-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #706（`pr/audit-empty-login`，https://github.com/wusung/oh-my-moda/pull/706）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-706-review.md 的 Reply 區。
2. 要修：在原分支 `pr/audit-empty-login` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head f4987f810cd4f2e89e54e817e807277a5d6205f7）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [review agent 判定（handoff/PR-706-review.md）]
> **Head：** f4987f810cd4f2e89e54e817e807277a5d6205f7
> **Review：** FAIL
> - scripts/py/work_audit.py｜實作缺陷｜帳號查不到時改設 `f.prs=None`，但 `audit_merges` 的 PR 紀錄分支條件是 `L.BODY_MARK in read(path) and f.prs is not None`（main 版第 476 行，本 PR 未改），因此開著的 task PR 紀錄會略過該分支往下走。`.pump/hold-batch` 存在（線上現況：該檔存在）且分支在本機未合入、沒有較新的 verify-fail 時，落到第 504～507 行，直接判 ORPHAN「此合併單沒有 task PR：跑 migrate_merge_tickets.py」，pump 隨即推 coordinator。原本的誤報是 lead 項、超過 merge 門檻才推；改後是不等門檻的 ORPHAN，誤報沒有消除，只是換了文字，也不符合「本輪不稽核 PR」。修法：`f.prs is None` 且含 BODY_MARK 的紀錄本輪略過（或判 QUEUED 註明 gh 資料不可用），不得進入 hold／platform 分支。
> - scripts/tests/test_work_audit.py｜實作缺陷｜`test_empty_login_skips_pr_audit` 沒有建立 `.pump/hold-batch`，且只斷言不含「沒有 OPEN PR」，所以測不到上述誤報。修法：加 hold-batch 存在的情境，斷言 report、pump、jsonl 都不把 SA-9 判為 ORPHAN／STALE，輸出也不含 migrate_merge_tickets.py。
> 
> 摘要：以靜態閱讀判定，未執行測試（本 tab 只讀）。不寫入、不採用空帳號快取的部分正確，reference/scripts.md 已同步；未見無關改動、繞過防護或憑證外洩。`f.prs is None` 落入 hold 分支的路徑在 main 已存在（gh pr list 失敗且無快取時），本 PR 讓帳號查不到的情況也走進去，請一併修正。

## Reply

**Received（coordinator 2026-12-23 23:50:44）：** 要修：含 BODY_MARK 且 f.prs is None 的紀錄本輪略過、不進 hold／platform 分支；補 hold-batch 存在情境的測試。交背景修正後重推。

**Done（coordinator 2026-12-23 23:59:30）：** 已重推，新 head e63e4e692，POLICY auto，交 review 重審（先合入 origin/main，無衝突）。
- work_audit.py：audit_merges 在 task PR 紀錄分支前，含 BODY_MARK 且 `f.prs is None` 的紀錄判 QUEUED（負責「task PR（gh 資料不可用）」、備註「沒有 gh PR 資料：本輪不稽核此 task PR 紀錄」）後跳過，不進 hold-batch／platform 分支；涵蓋帳號查不到與 main 既有的 gh pr list 失敗且無快取兩種情況。檔頭判定說明與 reference/scripts.md 同步。
- 測試：新增 Merge.test_no_pr_data_record_skips_hold_branch（`.pump/hold-batch` 存在、分支未合入、無 verify-fail；兩種情況 × report／pump／jsonl）：SA-9 不判 ORPHAN／STALE、輸出不含 migrate_merge_tickets.py 與「沒有 OPEN PR」、report 判 QUEUED、不寫快取；舊程式 6 個子測試全 FAIL。test_work_audit* 65 項 OK、bash_lint OK、module_lint OK、doc-refs E2E PASS 334。
