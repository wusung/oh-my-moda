**Task ID:** PR-657-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #657（`pr/review-queue-throughput`，https://github.com/wusung/oh-my-moda/pull/657）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-657-review.md 的 Reply 區。
2. 要修：在原分支 `pr/review-queue-throughput` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 065d0276bd88353f2aef0d0168c64bff6920e8a5）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `065d0276bd88353f2aef0d0168c64bff6920e8a5`；handoff/PR-657-review.md，4 項意見）
> 
> 已交 coordinator（handoff/PR-657-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-657-review.md）]
> 
> **Head：** 065d0276bd88353f2aef0d0168c64bff6920e8a5
> **Review：** FAIL
> 
> - scripts/py/review_prio.py｜實作缺陷｜出版阻斷單的優先級會在 PR 進入審查佇列時失效。blocker_ids 排除 Reply 已有「**Done」的派工單，但現行派工單要求「先寫完 Reply 再開 PR」，swe 的 Done 代表已交 PR，不代表已合入。實例：handoff/D-084-swe-20262237.md 第 52 行已寫「**Done：** … PR #630」，第 70 行 lead 裁決仍在「等 PR #630 的 review 與 CI」。同樣寫法的擋出版單會被判為一般 PR，「Task ID 在出版阻斷單裡 → 先審」不成立；test_blocker_ticket_ids 也把這個錯誤行為固定為預期。建議：佇列中的 PR 仍 OPEN 時不以 swe 的 Done 排除，只排除作廢／取消等真正撤銷的單，並補「Done 且 PR 等審 → 優先」的測試。
> - scripts/py/review_next.py｜實作缺陷｜快速路徑會讓 review 判定單漏掉規則 11 的自動 commit。pr_lib.handoff_filter 只在 .review-started 仍是該 PR 與 head 時才保留 handoff/PR-<n>-review.md。原本 10c 關 tab 後，同一輪接著跑規則 11，下一張要到之後的輪次才開；現在關 tab 後立即開下一張，review_start.py 隨即覆寫開工紀錄，推進器跑到規則 11 時前一張已對不上，之後也不會再提交。佇列不為空時，判定紀錄會持續留在主 tree 未提交。建議：handoff_filter 另認已保存的 review-verdict-<n>-<head12>（單內 Head 與判定都相符），並補測試。
> - scripts/py/review_next.py｜實作缺陷｜start_next 背景啟動 review-start.sh 後立即放鎖，但 review_start.py 要先做完 ensure_commit（可能 git fetch）與 build 才寫 .review-started。這段期間若再有觸發事件，close_done 仍讀到舊 pane 已不存在而回 free，start_next 便對下一張 PR touch review-try 並再啟動一次；該次被 .review-start.lock 擋下（REVIEW SKIP），那張 PR 卻要等 600 秒才能再試。事件密集時會連續耗掉佇列前幾張的 review-try，擋出版的 PR 可能因此被一般 PR 超前，patrol.log 也會多出沒有真正開審的「等 review → review-start.sh」。建議：.review-start.lock 被持有，或剛啟動而開工紀錄尚未更新時回 RUNNING，並補連續兩次 run 的測試。
> - scripts/coordinator-watch.sh｜實作缺陷｜新增的 docs/coordination/pump-timing.log 沒有加進 .gitignore。該目錄的機器產生 log 都是逐檔列入（patrol.log、review-start.log、release.log 等），沒有 *.log 通則，也沒有符合此檔名的規則，所以合入後會成為主 tree 常駐的未追蹤檔；推進器停超過 30 分鐘後再跑時，規則 13 還會推 lead 處理。建議：.gitignore 加一行，或改放已忽略的 docs/coordination/.pump/。
> 
> 其餘核對：衝突退回單寫入前重查 head／mergeable、各規則耗時計算、單一 review tab、判定須對應目前 head、合併仍只經 pr-merge.sh，讀碼未見問題；reference 三檔已同步更新。checks.md 列出的疑似憑證（scripts/tests/test_pr_per_task.py:116）不在本 PR 的改動行內。本次只讀碼，未執行測試。

## Reply

**Received（coordinator 2026-12-23 09:45）：** 要修。四項（review_prio 不因 swe Done 排除出版阻斷單、handoff_filter 認已保存的 review-verdict、start_next 開工紀錄寫入前回 RUNNING、pump-timing.log 入 .gitignore）已派背景在 `pr/review-queue-throughput` 修正、合入最新 main 後以 pr-open.sh 重推；完成後寫 Done。

**Done（coordinator 2026-12-23 09:34）：四項已修，#657 重推 head e7e440ca0（POLICY auto），先合入最新 main（8098bd909，無衝突）。**
1. `review_prio.py`：改以 `VOID_RE`（Reply 有 `**作廢`／`**取消`／`**不需修`）排除，swe 的 Done 不再排除出版阻斷單；修正 `test_blocker_ticket_ids` 預期，新增 `test_done_blocker_pr_waiting_review_first`（D-084／#630 例）。
2. `pr_lib.py`：抽出 `ticket_head_verdict`；`handoff_filter` 在開工紀錄對不上時，單內 Head 與判定和已保存的 `review-verdict-<n>-<head12>` 相同仍保留，規則 11 不再漏提交；新增 `test_saved_verdict_kept_after_rec_overwritten`（四情境）。
3. `review_next.py`：新增 `starting()`、`START_GRACE=120`；`.review-start.lock` 被持有，或 `.pump/review-next.spawned` 未滿 120 秒且開工紀錄未更新 → 回 RUNNING；新增連續兩次 run 不耗下一張 review-try、鎖被持有回 RUNNING 兩項測試。
4. `.gitignore` 加 `docs/coordination/pump-timing.log`。
- reference（automation.md 規則 10b-pr／10c／11、lifecycle.md、scripts.md）同 commit 更新。測試：unittest 874 OK、pump-blocker 128、coordinator-watch 33、doc-refs 334、module_lint、bash_lint OK。合入後需重啟推進器。
