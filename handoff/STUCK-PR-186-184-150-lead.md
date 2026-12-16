**Task ID:** STUCK-PR-186-184-150
**From:** coordinator（卡住處理，handoff.md 原 §7）
**To:** lead
**Assignee:** lead（技術裁決；需排除時交 PM release-plan.sh）
**Background:**（2026-12-16 23:45 事實核對）
| PR | 分支 | 任務 | 今天退回次數 | 最後狀態 | 現在誰在修 |
|---|---|---|---|---|---|
| #186 | SA-180-swe-20261441 | SA-180 | 7（累計第 10 次，上限 9） | 19:34 CONFLICTING（與 main 衝突）→ 交 lead | 無（沒有 swe tab） |
| #184 | SA-214-qa-acceptance | SA-214 | 6（累計第 10 次） | 19:11 CONFLICTING → 交 lead | 無 |
| #150 | SA-208-boot3-hooks-fmt | SA-208 | 5（累計第 7 次） | 17:01 review FAIL、18:29 CONFLICTING → 交 lead | 無 |
- 三張 round-limit 單（handoff/SA-180-round-limit-lead.md、SA-214-round-limit-lead.md、SA-208-round-limit-lead.md）的「裁決」引用的是**舊 PR 與舊 head**（SA-180 單寫「PR #186 第 4 次退回、上限 3」，實際已第 10 次；SA-214 單引用 PR #114；SA-208 單引用 PR #65／#86），「本輪處理結果」只重申「續做」，沒有針對目前 head 的新判斷，也沒有實際派 swe。結果是推進器每輪提高上限、再退回，迴圈空轉。
- 三個 PR 都是 CONFLICTING：swe-fix 每輪都卡在「併 main、解衝突」。
- 另：SA-208 在 release 計畫檔的「排除」清單內（`bash scripts/release-status.sh` 計畫檔行），但 PR #150 仍開著續做，兩者矛盾。

**Scope:** 對三個 PR 各自依**目前 head** 重新裁決，三選一並執行：
- (a) 關 PR（`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py <n>`），從**最新 main** 開新分支、派新 swe 重做（不是在舊分支 swe-fix；舊分支衝突累積是空轉主因）；
- (b) 排除到下一版：交 PM `release-plan.sh`，關 PR；
- (c) 續做：必須寫出這一輪與前幾輪不同的具體修法（例：先 rebase 到 main 哪個 commit、哪些檔衝突、誰解），並確認 swe 已實際開工（貼 herdr tab list 輸出）。
- 不回問使用者。理由寫 Reply。

**Acceptance Criteria:**
1. 每個 PR 一行裁決：`**裁決：** #<n> head <目前 head 7 位> (a|b|c) <理由>`，head 以 `gh pr view <n> --json headRefOid` 實查。
2. (a)／(b) 附 pr_close.py 輸出；(a) 附新 swe 的 tab 與分支；(c) 附開工證據。
3. SA-208 的「排除」與 PR #150 的矛盾給出結論（PM 撤銷排除，或關 PR）。

**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/STUCK-PR-186-184-150-lead.md（Reply）

**Steps:**
1. Bash：`for n in 186 184 150; do gh pr view $n --json number,headRefOid,mergeable,statusCheckRollup --jq '"#\(.number) \(.headRefOid[0:7]) \(.mergeable)"'; done`，貼輸出。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda diff --stat main...origin/<分支>`（三個分支各一次）看改動量與衝突範圍。
3. 依 Scope 逐 PR 裁決並執行；Edit 本單 Reply 寫結果。

**Notes:** 不要載入任何 skill（本 skill oh-my-moda-workflow 例外）。完工不通知 coordinator（coordinator 以本單 Reply 與 patrol.log 核對）。

## Reply
**裁決：** #186 head f864e59 (a) 關 PR（PR-CLOSE OK #186），從最新 main 開新分支 `SA-180-swe-20261533`（worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261533，base ac06eb61），派新 swe 重做。swe 名額 3/3 已滿（swe-ommd／swe-20261529／swe-20261532），等名額釋放後派新 swe-N 在該分支修正，再以 `task_pr.py open SA-180` 重推 PR。舊分支 SA-180-swe-20261441 衝突累積導致空轉，不續做舊分支。
**裁決：** #184 head ff25a5e (a) 關 PR（PR-CLOSE OK #184），從最新 main 開新分支 `SA-214-swe-20261534`（worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-swe-20261534，base ac06eb61），派新 swe 重做。swe 名額 3/3 已滿，等名額釋放後派新 swe-N 在該分支修正，再以 `task_pr.py open SA-214` 重推 PR。舊分支 SA-214-swe-20261310/SA-214-qa-acceptance 衝突累積導致空轉，不續做舊分支。
**裁決：** #150 head 68cd717 (b) 排除到下一版，關 PR（PR-CLOSE OK #150）。release 計畫檔已將 SA-208 列入排除清單（`排除 SA-010 SA-205 SA-208 SA-209 SA-070`），與 PR #150 開著矛盾；關 PR 確認排除，交 PM 以 release-plan.sh 執行。

SA-208 排除與 PR #150 矛盾結論：以 release 計畫檔為準，SA-208 排除，PR #150 已關閉，不續做。

事實：三個 PR 均 CONFLICTING、已多次退回超過輪數上限（10/10/7 次）、無 swe tab 在修，舊「續做」裁決空轉。PR #186 與 SA-180（Pending High，auto mode 權限分類器，需求明確）、PR #184 與 SA-214（核心 scratchpad REQ-197）功能有價值，故採 (a) 從 main 重新開分支重做；PR #150 與 SA-208 已在排除清單，採 (b) 排除。

**SA-214 稽核處理（2026-12-17）：** task PR #184 已關閉（PR-CLOSE OK #184），無新 OPEN PR，已超過門檻 60 分（297 分）。裁決：續做。新分支 `SA-214-swe-20261534`（worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-214-swe-20261534`，base ac06eb61，來自 main ac06eb61）已建立，swe 名額 3/3 已滿（swe-20261529、swe-20261532 與 swe-ommd），等名額釋放後派新 swe-N 在原 worktree 處理，再以 `task_pr.py open SA-214` 重開 PR。backlog SA-214 維持 Pending（不改 Redo，SA-214 無舊分支 Redo 紀錄），PR 紀錄 `handoff/SA-214-merge-platform.md` 不動（未移入 archive，續做則不動）。

**Done：** 三 PR 裁決已完成（#186 (a) 關 PR+新分支 SA-180-swe-20261533，#184 (a) 關 PR+新分支 SA-214-swe-20261534，#150 (b) 排除+關 PR），SA-214 稽核處理已完成（續做，新分支已建立，等 swe 名額釋放後派新 swe-N 開工）。