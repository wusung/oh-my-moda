**Task ID:** PR-664-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #664（`pr/prep-branch-guard`，https://github.com/wusung/oh-my-moda/pull/664）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-664-review.md 的 Reply 區。
2. 要修：在原分支 `pr/prep-branch-guard` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 335a7d8a8b95b4d1726957eb95800c9d9d1d9b36）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `335a7d8a8b95b4d1726957eb95800c9d9d1d9b36`；handoff/PR-664-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-664-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-664-review.md）]
> 
> **Head：** 335a7d8a8b95b4d1726957eb95800c9d9d1d9b36
> **Review：** FAIL
> - scripts/hooks/herdr-prompt-guard.sh｜實作缺陷｜新增 swe_facts 階段 `prep`，但關 tab 的 hook 沒有同步。(1) 第 107 行的備份放行只列 `dev|handoff|fix|seal`：同一個 `prep/*` 分支改前判 dev／handoff，半成品備份到 handoff/backup/<TaskID>/ 後可關 tab；改後判 prep，有新備份也不放行，既有行為退步。(2) `prep` 落到第 112 行 `*)`，一律拒絕 `herdr tab close`，訊息要求「交合併單或已合入 main」，但本 PR 的 task_pr.py 已拒絕 `prep/*`，此條件在該分支上無法達成。(3) pump.sh 的 `prep) ;;` 不關 tab、不推送、不上報；swe_facts.py 只要 worktree 還在 `prep/*` 就回 prep，派工單 Reply 寫完也不會轉成 wait／done。結果：rel-swe 做完準備分支後，除非改派新單或移除 worktree，tab 會一直佔用名額（REL_CAP=2），且沒有人收到通知。修正：hook 比照 seal 把 prep 納入備份放行並給專用訊息，另提供完工出口（例：無未提交改動且派工單 ## Reply 在最後一個 commit 之後寫過 → 可關 tab），補 hook 測試並同步 reference。
> 
> 摘要：以讀碼審查，未執行測試。commit 宣稱的主要目的大致達成：task_pr.py 拒絕 `prep/*`，也拒絕 main..HEAD 含出版線 commit 的 task 分支，fix 分支不受影響；推進器不再催 `prep/*` 開 task PR；cargo-gate 在共用 target 換 worktree 時只提醒、不擋。這三項都有對應測試，automation.md、roles.md、scripts.md 已同步。
> 
> 觀察（不列為退回原因）：task_pr.py 的 release_line_commits 在 `git rev-list --stdin` 失敗或逾時時當成空集合，檢查會靜默放行；for-each-ref 與另一個 rev-list 也沒有檢查結束碼。建議修正時一併改為失敗即 Fail。
> 
> 自動檢查的 openai-key 命中（scripts/tests/test_pr_per_task.py:116）是分支名 `SA-206-swe-ommd-task-mismatch-…` 內的 `sk-` 字樣，屬誤報，且該行不在本次 diff。

## Reply

**Received（coordinator 2026-12-24 00:39:17）：** 要修：herdr-prompt-guard.sh 比照 seal 把 prep 納入備份放行並給專用訊息；提供 prep 完工出口（無未提交改動且派工單 Reply 晚於最後 commit → 可關 tab，swe_facts／pump 同步不佔名額）；release_line_commits 等 git 呼叫失敗即 Fail；補 hook 測試、同步 reference。交背景修正後重推。
