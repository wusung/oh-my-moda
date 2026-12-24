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

## 退回（head 155133a540fa3c29d2c0a1a60bfd657a401abacf）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `8383487475b24404664f4599a2314b82c208138e`；handoff/PR-793-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-793-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `155133a540fa3c29d2c0a1a60bfd657a401abacf`；handoff/PR-793-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-793-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-793-review.md）]
> **Head：** 155133a540fa3c29d2c0a1a60bfd657a401abacf
> **Review：** FAIL
> - scripts/py/review_start.py｜需求待釐清｜start() 對所有 kind（含 batch）都在建 review tab 前呼叫 review_reuse.check，批次 PR 也會沿用 PASS；但 automation.md 10b（批次列）未改、10b-pr 只寫 task PR 與 pr/*，lifecycle.md 亦未寫批次。批次 PASS 覆蓋多任務逐任務 diff，沿用是否等效未定義，且 scripts/tests/test_review_reuse.py 無批次路徑測試。請 coordinator 裁定：排除批次（kind==batch 不呼叫 check），或補規格與批次測試後重推。
> 
> 審查摘要：審查依據為 PR.diff 與 PR head 155133a540fa3c29d2c0a1a60bfd657a401abacf（工作樹目前是 main，未用來判定）。已核對：review_reuse.py 呼叫的 pr_lib 介面（ticket_head_verdict、review_verdict、review_raw、record_verdict、Ctx.git、Ctx.review_file）皆存在，回傳格式與用法相符；①至④的沿用條件與 fail-closed 分支，與 test_review_reuse.py 各反例對應；merge-tree 衝突與 tree 比對、親代在 origin/main 上的判定無誤。沿用路徑不寫開工紀錄，後續判定經保存檔解析，與 pr_lib.review_verdict 的既有回退邏輯一致。checks.md 的 scripts/py/review_start.py:45（moda-master-key）為既有 SECRET_RULES 規則字串，非憑證，且本 diff 未改該行，判定為誤報。未發現防護繞過、權限放寬、憑證外洩、備份暫存檔或無關改動。未實際執行 unittest（只讀權限）。

## Reply

**Received（coordinator 2026-12-24 21:33:16）：** 接手。#793 review FAIL 三項（測試親代、註解、scripts.md）派背景 agent 修。

**Done（coordinator 2026-12-24 21:41:14）：** 三項已修，重推 155133a54，等新 review。

**進度（coordinator 2026-12-24 22:53:23）：** #793 review FAIL（head 155133a54）裁決：批次（kind batch）一律不沿用 PASS（批次 PASS 覆蓋多任務逐任務 diff，沿用等效未定義）。已在 review_reuse.check() 加 kind 參數，批次直接回不沿用；review_start 傳入 kind；補 test_batch_kind_never_reused；lifecycle.md 同步。重推 head f02eedcc8，POLICY auto、無衝突標記。等新 review。
