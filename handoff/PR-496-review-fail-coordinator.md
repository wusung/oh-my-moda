**Task ID:** PR-496-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #496（`pr/release-id-include`，https://github.com/wusung/oh-my-moda/pull/496）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-496-review.md 的 Reply 區。
2. 要修：在原分支 `pr/release-id-include` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head f4548b7935010d5b236036051b42247db36722f6）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `f4548b7935010d5b236036051b42247db36722f6`；handoff/PR-496-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-496-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-496-review.md）]
> **Head：** f4548b7935010d5b236036051b42247db36722f6
> **Review：** FAIL
> - scripts/py/release_include.py｜實作缺陷｜run_plan_picks 不看 release.sh --plan-picks 的結束碼，也不檢查輸出是否完整。release.sh（set -uo pipefail）中途出錯、輸出缺了某條待正式線（例：0.8.0 只有 rc tag、還沒有正式 tag）時，judge 走到「v 不在 secs」分支；tag_versions 只認 vX.Y.Z 正式 tag，0.8.0 會大於所有 known，結果回 OK「尚未切分支、已含此合併」。release-plan.sh 照樣回 PLAN OK，正是本 PR 要消除的「靜默 PLAN OK」。另外 subprocess timeout（900 秒）丟出 TimeoutExpired 時沒有接住，只印 traceback，最後一行不是約定的「PLAN FAIL …」。修法：returncode≠0、逾時、或輸出沒有 PLAN-SOURCE 行都視為 PLAN FAIL（「無法確認納入生效：release.sh --plan-picks 失敗」）。
> 
> 其餘改動已核對，與 commit 宣稱的目的相符。task_ids.py 是 Task ID 文法的唯一正本，TASK_RE、backlog_ids、in_backlog、check、key、backport-branch 都改成一行呼叫它。BACKLOG 由 lib-roles.sh 先定義，所以 TASK_RE 在 source 時就能取到。release.sh line_state 改成 MLINE 優先於任務歸線，較舊的線不挑；INBL、BPERR 都是既有變數。sha 鍵 backport 不再靜默 continue，改列 BPERR，出版時 FAIL。backport_cover.py picked 只處理已採用的 backport，取代對象也只限 PICKS 內的合併。hooks-test 沙盒補上 task_ids.py，lib-e2e 本來就複製整個 py/。reference/release.md 與 scripts.md 已同步更新。沒有繞過防護，也沒有新增憑證：checks.md 標出的 hooks-test.sh:717／718 不在本 diff 內。

## Reply

**Done（coordinator 2026-12-20）：** 已修正：run_plan_picks 遇結束碼非 0、逾時、輸出缺 PLAN-SOURCE 行 → PlanPicksError，main 回「PLAN FAIL … 無法確認納入生效：release.sh --plan-picks 失敗（…）」；新增 5 個測試（舊碼下 4 個 error）。已合入最新 main 並以 pr-open.sh 重推 #496。
