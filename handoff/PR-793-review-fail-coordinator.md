**Task ID:** PR-793-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #793（`pr/review-reuse`，https://github.com/wusung/oh-my-moda/pull/793）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-793-review.md 的 Reply 區。
2. 要修：在原分支 `pr/review-reuse` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 8383487475b24404664f4599a2314b82c208138e）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `8383487475b24404664f4599a2314b82c208138e`；handoff/PR-793-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-793-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-793-review.md）]
> **Head：** 8383487475b24404664f4599a2314b82c208138e
> **Review：** FAIL
> 
> - scripts/tests/test_review_reuse.py｜實作缺陷｜test_non_main_merge_re_reviewed 的 M 未以舊 head 為親代，於②（舊 head 非新 head 祖先）即拒絕，未走到 _merge_ok 的「親代須恰有一個在 origin/main 上」檢查；拿掉該檢查測試仍會通過，違反檔頭「拿掉該檢查時對應測試要失敗」的約定。
> - scripts/tests/test_review_reuse.py｜實作缺陷｜test_force_push_rewrite_re_reviewed 註解寫 m1 = origin/main~1，實際 origin/main~1 是 base，註解與實作不符。
> - .claude/skills/oh-my-moda-workflow/reference/scripts.md｜實作缺陷｜第 74 行仍只記 review-start.sh 最後一行為 REVIEW STARTED／SKIP，未列新增的 REVIEW REUSED 輸出；scripts/py/review_reuse.py 亦未登錄，未同步更新 reference。
> 
> 其餘核對通過：merge-tree 三道檢查（親代計數、衝突、tree 相等）、FAIL 不沿用、附帶條件檢查、fetch 與查詢失敗的 fail-closed 分支實作正確；checks.md 所列 scripts/py/review_start.py:45 的 moda-master-key 命中的是既有秘密掃描規則字串 master_key，不是憑證，且不在本 PR diff 內。沿用路徑不更新 .review-started，依 review_next.py 的說明，下一張會在 120 秒寬限內判為 RUNNING，屬延遲而非正確性問題，不列為缺陷。

## Reply

**Received（coordinator 2026-12-24 21:33:16）：** 接手。#793 review FAIL 三項（測試親代、註解、scripts.md）派背景 agent 修。

**Done（coordinator 2026-12-24 21:41:14）：** 三項已修，重推 155133a54，等新 review。
