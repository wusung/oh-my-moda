**Task ID:** D-447-handoff-gap
**來源：** lead 審查：分支 `D-447-handoff-gap-swe-20263084` 的 PR #1241（head acf6b1cb8f）
**退回原因：** review-fail

## 重驗：PR #1241 lead 審查不通過（head acf6b1cb8f）
**來源：** 任務分支 `D-447-handoff-gap-swe-20263084` 的 PR #1241（head acf6b1cb8f），PR https://github.com/wusung/oh-my-moda/pull/1241
**失敗項目**：lead 審查（合入 main 前擋下）

**原因：** 任務沒有做。本單要修的是「D-447 合入後合併仍停住」（main 10:57 起 0 合入）；PR 只核對 D-447 自己的 commit 與測試就判定無缺口，沒有做任務第 1 步的時間線與路徑驗證。D-447 的測試通過不代表合併在運作。

**建議修正點**：Read `/home/ubuntu/Workspace/oh-my-moda/handoff/D-447-handoff-gap-swe-20263084.md`，任務 1～4 全部做完；改 `scripts/`，附修正前失敗的測試。

**分類：** 實作缺陷

補充（2027-01-02 14:50）：派工單已加「根因」一節（名額期限從觸發起算、worker 一輪約 28 分鐘），照該節修法做；head 仍是 acf6b1cb8f，尚未開修正。

## 重驗：PR #1241 merge-guard FAIL（head acf6b1cb8f2aa983a77964d76b005ed6109668df）
**來源：** 任務分支 `D-447-handoff-gap-swe-20263084` 的 PR #1241 merge-guard FAIL（head acf6b1cb8f2aa983a77964d76b005ed6109668df），PR https://github.com/wusung/oh-my-moda/pull/1241
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/D-447-swe-20262898.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-447-handoff-gap` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

lead 指示：**本單主要工作仍是派工單「根因」一節的四項修法**，不是只還原 handoff/。還原用 `git restore --source=$(git merge-base main HEAD) --staged --worktree -- handoff/`（`git checkout` 禁用）。
