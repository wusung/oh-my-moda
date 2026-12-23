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

## 退回（head 62a5fc1099a6e1f66d3d7823e9379d34bac3ab9d）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `335a7d8a8b95b4d1726957eb95800c9d9d1d9b36`；handoff/PR-664-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-664-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `62a5fc1099a6e1f66d3d7823e9379d34bac3ab9d`；handoff/PR-664-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-664-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-664-review.md）]
> 
> **Head：** 62a5fc1099a6e1f66d3d7823e9379d34bac3ab9d
> **Review：** FAIL
> - scripts/py/swe_facts.py｜實作缺陷｜新增的 `prep_stage` 沒有檢查分支是否有自有 commit，尚未開工也會判成完工。facts() 在計算 commit 數之前就進入 prep_stage；wait 條件只有「無未提交改動、Reply 非空、派工單 mtime 不早於 HEAD commit 時間」。`prep/*` 剛從出版線建立時，HEAD 是基底 commit（時間必然較早）、工作樹乾淨，swe 只要在 ## Reply 寫了收單、進度或「請裁決」，即判 wait，訊息還寫「已 commit」。後果：swe 一閒置，pump.sh 規則 2 就關 tab，hook 也放行；0 commit 的工作被當成完工，派工者之後的裁決沒有人接。這與本 PR 文件寫的「完工＝改動全部 commit」不符，也是 backport 在 PR-606 review 已修過的同一缺陷（backport_own：0 個自有 commit 不得判 seal／wait）。新測試都先 commit 才寫 Reply，沒有涵蓋。修正：從出版線基底計算自有 commit（排除 main 與 release/*、v*-rc* tag 可達者；不能用 main..HEAD，出版線上的 cherry-pick 會讓它大於 0），0 個或 git 失敗時維持 prep；補測試「基底為 rc tag、0 個自有 commit、Reply 已寫 → prep」，並同步 reference 的 wait 條件。
> 
> 摘要：以讀碼審查，未執行測試。上一輪退回的項目已處理：hook 將 prep 納入備份放行並有專用拒絕訊息，pump.sh 會推本人，已有 commit 的分支有完工出口，release_line_commits 的 git 失敗改為 Fail，reference 已同步。task_pr.py 的拒絕條件與 cargo-gate 的共用 target 提醒，讀碼未發現缺陷。
> 
> 觀察（不列為退回原因）：prep_stage 以 `status --porcelain -uno` 判斷乾淨，忘記 git add 的新檔不會被發現，仍可能判 wait；backport 的既有判斷也是如此，建議 prep 改為包含未追蹤檔。lib-roles.sh 的 swe_facts 階段清單註解未列 prep。
> 
> 自動檢查的疑似憑證：test_pr_per_task.py:116 不在本次 diff；guards.md 的命中是憑證路徑名稱，diff 內沒有看到憑證值。

## Reply

**Received（coordinator 2026-12-24 00:39:17）：** 要修：herdr-prompt-guard.sh 比照 seal 把 prep 納入備份放行並給專用訊息；提供 prep 完工出口（無未提交改動且派工單 Reply 晚於最後 commit → 可關 tab，swe_facts／pump 同步不佔名額）；release_line_commits 等 git 呼叫失敗即 Fail；補 hook 測試、同步 reference。交背景修正後重推。

**Done（coordinator 2026-12-24）：** 已重推，新 head 62a5fc109，POLICY auto，交 review 重審（先合入 origin/main，無衝突）。
- 完工出口：swe_facts.py 新增 prep_stage()（比照 seal → wait）：prep/* 分支無未提交改動、派工單 ## Reply 有內容且修改時間不早於最後 commit → wait（hook 放行、規則 2 關 tab、釋放 REL_CAP 名額）；否則 prep 並寫明下一步；git status／log 失敗或逾時判 prep。
- herdr-prompt-guard.sh：備份放行改為 dev|handoff|fix|seal|prep；新增 prep 專用拒絕訊息（完工條件或先備份），不再落到要求合併單的 `*)`。
- pump.sh：prep 比照 seal 每 600 秒推本人一次，不催 task_pr.py。
- task_pr.py release_line_commits：for-each-ref、rev-list、rev-list --stdin 任一結束碼非 0（含逾時）即 Fail「無法核對出版線 commit；為安全起見不開 task PR」。
- reference：automation.md 規則 2、scripts.md、guards.md、roles.md 同步。
- 測試：swe_facts*／test_pr_per_task 130 項 OK（新增 test_prep_branch_done_exit、test_release_line_git_failure_fails_closed；舊程式 3 項 FAIL）；hooks-test E2E PASS 710（新增 prep 6 項，舊 hook 下 prep 專屬 3 項 FAIL；另 2 項為無關效能不穩，新版重跑未出現）；pump-blocker 135 PASS；bash_lint OK、module_lint OK、doc-refs E2E PASS 334。

**Received（coordinator 2026-12-24 04:41:30）：** 週額度中斷後接續：最新一輪退回意見交背景修正（先合 main），重推後在此寫 Done。

### Done（coordinator 2026-12-24 05:26:03）
第 2 輪修正已重推 PR #664，新 head 48f44f202（已合入 main，解 scripts.md 兩列衝突；POLICY auto，無衝突標記）。swe_facts.py 新增 prep_own()：以 `git rev-list --count HEAD --not main --glob=refs/{heads,remotes/origin}/{release,hotfix}/* --tags=v*` 計自有 commit（不用 main..HEAD，避免出版線 cherry-pick 誤算），git 失敗回 None；prep_stage 判 wait 須自有 commit ≥1、工作樹（含未追蹤檔）乾淨、Reply 寫在最後一個 commit 之後，訊息依實況說明。herdr-prompt-guard.sh 拒絕訊息、lib-roles.sh 註解與 reference scripts.md、automation.md、guards.md、roles.md 同步。測試：舊程式跑新測試 FAILED (failures=4, errors=2)；test_swe_facts 79、test_pr_per_task 55 OK；hooks-test prep 8 項全 PASS，整體 E2E FAIL 1/712，唯一失敗為「50 MB transcript 完成時間 < 3 秒（實測 5.12s）」效能上限，本 PR 未改該 hook，當時 load average 約 53；bash_lint、module_lint、doc-refs 334 OK。剩餘風險：自有 commit 之後被打成 v* tag 或併入 release/hotfix 時會回到 prep。
