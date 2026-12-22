**Task ID:** PR-606-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #606（`pr/backport-no-task-pr`，https://github.com/wusung/oh-my-moda/pull/606）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-606-review.md 的 Reply 區。
2. 要修：在原分支 `pr/backport-no-task-pr` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 1125e29e87fd42805487143ac645f0d9da34c1c6）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `1125e29e87fd42805487143ac645f0d9da34c1c6`；handoff/PR-606-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-606-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-606-review.md）]
> 
> **Head：** 1125e29e87fd42805487143ac645f0d9da34c1c6
> **Review：** FAIL
> 
> - scripts/py/swe_facts.py｜實作缺陷｜backport_stage 用 `n = rev-list --count main..HEAD` > 0 當作「swe 已有 commit」，但 backport 分支從該線最新 rc tag 開出（backport-register.sh base_of、第 61 行），rc 上由 release.sh cherry-pick 產生的 commit 不在 main，所以 swe 尚未 commit 時 n 就可能 > 0。後果一：剛派工、0 個自有 commit 即判 seal，推送「已有 commit、尚未封存」並要求寫結果與封存。後果二（較嚴重）：HEAD 仍是舊的 rc commit，派工單 mtime 必然較新，只要 ## Reply 有任何文字（例如開工時先寫的「**Received：**」）就判 wait，推進器規則 2 在 pane 閒置時直接關 tab，工作還沒做就中斷；改動前這裡是 handoff，只會誤推、不會關 tab。修正：以該線基底（rc tag／正式版 tag／切點 commit，與 backport-register.sh base_of 同一來源）計算自有 commit 數，為 0 時走既有 dev／decide 判斷；補測試：基底 commit 不在 main、分支無自有 commit、Reply 空白與只有 Received 兩種情形都不得為 seal／wait（現有測試的 backport 分支都從 main 開出，測不到）。
> - scripts/hooks/herdr-prompt-guard.sh｜實作缺陷｜新增 seal 階段但未同步關 tab 防護：第 107 行的備份放行只列 `dev|handoff|fix`。backport 分支原本判 handoff，有較新備份即可關 tab；改判 seal 後即使已備份也會落到 `*) deny`，且拒絕訊息要求「交合併單 <TaskID>-merge-platform.md」，與 backport 不開 task PR 的規則相反。修正：第 107 行加入 seal，並讓 seal 的拒絕訊息只引用 $fact（寫 Reply、通知派工者 --seal）。
> 
> 已核對、無問題：不再對 backport 分支提示 task_pr.py；已封存且 head＝tip 判 done；有未提交改動仍判 dev；一般 swe 的 handoff 行為不變；pump.sh 的 seal 分支引號正確；automation.md、scripts.md 已同步；未見憑證、暫存檔或無關改動。本次為靜態審查，未執行測試。

## Reply

**Received（coordinator 2026-12-22）：** 修：backport_stage 改以 backport-register.sh base_of 同一基底計算自有 commit（0 個時走既有 dev／decide），補基底不在 main 的測試；herdr-prompt-guard.sh 備份放行加入 seal，seal 拒絕訊息只引用 $fact。已派背景修正，在原分支 pr/backport-no-task-pr 修好後重推並寫 Done。

**Done（coordinator 2026-12-23）：** #606 重推，head 93abf3ffa；backport_own 以 base_of 同源 rc tag（git describe）算自有 commit，補 BackportFromRcTag 3 例（舊碼 2 例 FAIL）；herdr-prompt-guard.sh 備份放行加 seal、seal 訊息只引 $fact，hooks-test 補 4 行。unittest 799 OK、hooks 690、smoke 157、pump-blocker 128、doc-refs 333、module_lint 538、bash_lint OK 2；POLICY auto，等流程 review／合入。
