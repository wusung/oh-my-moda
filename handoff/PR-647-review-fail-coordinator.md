**Task ID:** PR-647-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #647（`pr/ci-baseline-window`，https://github.com/wusung/oh-my-moda/pull/647）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-647-review.md 的 Reply 區。
2. 要修：在原分支 `pr/ci-baseline-window` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head f6a474823cf2cf04b8cad79458dacb8dbb3c8879）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `f6a474823cf2cf04b8cad79458dacb8dbb3c8879`；handoff/PR-647-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-647-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-647-review.md）]
> 
> **Head：** f6a474823cf2cf04b8cad79458dacb8dbb3c8879
> **Review：** FAIL
> 
> - scripts/ci-result.sh｜實作缺陷｜基準查詢由 `ghq bl api …` 改為 `if bl=$(python3 -I scripts/py/ci_baseline.py …)` 後，失敗時沒有累計 GHFAIL（原本由 ghq 加 1、滿 3 次即 `CI ERROR gh 連續 3 次失敗` exit 3）。現在走 else 的 `wait_or "gh 查詢失敗（基準）"`，此時 GHFAIL 等於 f0，wait_or 判為「這一輪 gh 都成功」並歸零，所以基準階段 gh 持續失敗（或 ci_baseline.py 本身持續 exit 非 0）永遠不會 ERROR，只會等到 --timeout 用完回 `CI PENDING`（exit 2）。影響：platform 批次用 `--timeout 540`，PENDING 就重跑，會空等到累計上限 120 分鐘，而不是 3 次後報錯。這與檔頭「gh 查詢連續失敗 3 次才 CI ERROR」及 scripts.md 同一句不符，屬於刪掉既有行為。修正：該 else 分支累計 GHFAIL，滿 3 次印 CI ERROR（不可用「無基準：」開頭，以免 pr-land.sh 判 FAIL 並快取）exit 3；並在 ci-result-test.sh 補「基準查詢連續失敗 3 次 → CI ERROR」「失敗 2 次後恢復 → 正常判定」兩項（現有第 10、10b 段只測目標 run 的查詢）。
> 
> 其餘核對：分頁搜尋、祖先判定、未完成就等、只改文件略過、pr-land.sh 對「CI ERROR 無基準：」改判 FAIL 並快取，讀碼邏輯與 commit 宣稱一致；reference 已同步更新；未見繞過防護、憑證外洩、無關改動或暫存檔。以上為靜態審查，未執行測試。
> 
> 附註（不列為本次 FAIL 原因）：scripts/py/pr_merge.py 的 task_ci 對 exit 3 一律回「CI 查詢暫時失敗」WAIT，task／fix PR 遇到「無基準：」仍會每輪重試、不會退回。這是既有行為，本 PR 的文件也只宣稱 pr-land.sh 改判；是否一併處理由 coordinator 決定。

## Reply

**Done（coordinator 2026-12-23）：** 已依 handoff/PR-647-review.md 的 FAIL 意見在原分支修正並以 pr-open.sh 重推，新 head 27748fb22（POLICY auto），等推進器重新 review。
