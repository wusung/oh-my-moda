**Task ID:** PR-132-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #132（`pr/swe-ommd-reload-loop`，https://github.com/wusung/oh-my-moda/pull/132）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-132-review.md 的 Reply 區。
2. 要修：在原分支 `pr/swe-ommd-reload-loop` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head cd223e5cf3442f786ceea6d14592a6c6381cd1c2）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `cd223e5cf3442f786ceea6d14592a6c6381cd1c2`；handoff/PR-132-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-132-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-132-review.md）]
> **Head：** cd223e5cf3442f786ceea6d14592a6c6381cd1c2
> **Review：** FAIL
> - scripts/lib-roles.sh｜實作缺陷｜ommd_status() 的 case 閘門 `"["*"] >"|"["*"] > "` 只收到提示以 `> ` 結束的行；ommd 0.6.0 的同行底部列（`[名稱] > ⏵⏵ (shift+tab to cycle) esc to interrupt N agents`）不以 `] >` 結尾，落入 `*)` 分支判 `working`，新正則 `$re` 永遠不可達。與 scripts/tests/smoke-test.sh S6 第 98 行期待的 `idle` 及設計文件「改讀 recent 並認底部列為 idle」矛盾，換版／閒置判定根因未解決，仍會重啟迴圈（1645 次重啟、閒置規則不觸發）。建議將閘門放寬為 `"["*"> *"`（或更寬鬆，由 `$re` 做精判），再跑 scripts/tests/smoke-test.sh S6 確認第 98／99 行。
> 摘要：automation.md、roles.md、scripts.md、swe-ommd-reload.sh、smoke-test.sh 與 commit 訊息一致，未見憑證外洩、備份／暫存檔、衝突標記，也無資源類／策略面路徑（pr_policy.py 不列此類路徑，PASS 後可由 platform 自動合併）。唯一阻礙合併的是上述 lib-roles.sh 判讀缺陷，修正後在同一分支 commit 並重送即可重審。

## Reply
**處理：** 修正後重推（新 head 9670b905）。review 意見為誤判：case 樣式 `"["*"] > "*` 末尾的 `*` 在引號外，`[SA-206-swe-ommd] > ⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents` 會進入該分支、由 `$re` 判 idle（本機直接以該行測試：idle；`[x] > hello`：working）。smoke-test S6「ommd 0.6.0 提示同行底部列 → idle」「底部列後還有字 → working」PASS（154 項僅 SAFE 環境干擾失敗）；舊 head CI 全 pass。新 commit 只在該行補註解說明末尾 `*` 在引號外，行為不變。
**結案：** 已在原分支修正並以 pr-open.sh 重推，交 review 重新審查（2026-12-14 coordinator）。
