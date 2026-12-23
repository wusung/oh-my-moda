**Task ID:** PR-749-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #749（`pr/review-prio-lead-list`，https://github.com/wusung/oh-my-moda/pull/749）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-749-review.md 的 Reply 區。
2. 要修：在原分支 `pr/review-prio-lead-list` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 9a7b8e8109d311de4fa945b819c3b85c3e683898）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `9a7b8e8109d311de4fa945b819c3b85c3e683898`；handoff/PR-749-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-749-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-749-review.md）]
> **Head：** 9a7b8e8109d311de4fa945b819c3b85c3e683898
> **Review：** FAIL
> - .claude/skills/oh-my-moda-workflow/reference/automation.md｜實作缺陷｜流程改動未同步 reference：第 57 行（規則 10b-pr 的說明）仍寫「擋出版的先審、同級等最久者先審」與「正式插隊方式＝派工單照規則 3e 標出版阻斷」，沒有 lead 優先清單；本 PR 只改 lifecycle.md 與 scripts.md，合入後 automation.md 與 lifecycle.md、實際排序互相矛盾。補上「擋出版 → lead 優先清單 docs/coordination/review-priority.txt（依檔案順序）→ 一般」並修正插隊方式的敘述。
> - scripts/py/review_prio.py｜實作缺陷｜檔頭 docstring 保留「正式插隊方式＝派工單照規則 3e 的寫法標出版阻斷（…），不另設清單」，與緊接其後新增的「lead 優先清單」段落直接矛盾；改成擋出版用派工單標註、一般 PR 之間用 lead 清單。
> 
> 程式邏輯靜態核對未發現缺陷：排序鍵（級、清單位置、開始等的時間、編號）符合 commit 目的；清單不存在、讀不到、空白或全錯行時等同舊排序；擋出版的 PR 不受清單降級；10b-pr、review_next、review_queue 都經 review_prio.order；單一 review tab、head 核對與 600 秒節流未改動。未發現繞過防護、憑證或暫存檔。本次只讀，未執行測試。
> 
> 不影響判定、可一併修正：scripts.md 的 review_queue.py 列（`position` 說明）與 pr_pump.py 第 337～338 行註解仍是兩級排序；pr_pump.py 第 347 行 log 固定寫「等最久者先審」，依清單插隊時理由不正確，可改用 review_prio.reason。

## Reply
