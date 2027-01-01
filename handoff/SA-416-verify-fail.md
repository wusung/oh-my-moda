**Task ID:** SA-416
**來源：** 推進器（pr_pump.py scan）：分支 `SA-416-swe-20262775` 的 PR #1209 與 main 衝突（head 91a636b3fb794f5aa7405b9ad058495197504b24），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-416-swe-20262775 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-416-swe-20262775 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-416-swe-20262775 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-416` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1209 merge-guard FAIL（head 1c8991123ff8f2a7d55cfa11eaa765ab8c0682e6）
**來源：** 任務分支 `SA-416-swe-20262775` 的 PR #1209 merge-guard FAIL（head 1c8991123ff8f2a7d55cfa11eaa765ab8c0682e6），PR https://github.com/wusung/oh-my-moda/pull/1209
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/SA-416-swe-20262775.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-416` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1209 merge-guard FAIL（head 01c8ca811c79e861a3512a87fa62872183dbbd5c）
**來源：** 任務分支 `SA-416-swe-20262775` 的 PR #1209 merge-guard FAIL（head 01c8ca811c79e861a3512a87fa62872183dbbd5c），PR https://github.com/wusung/oh-my-moda/pull/1209
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/SA-416-swe-20262775.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-416` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1209 與 main 衝突（head cbc4c18e71a157eedeebb8172c2d1384d3bd843d）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-416-swe-20262775` 的 PR #1209 與 main 衝突（head cbc4c18e71a157eedeebb8172c2d1384d3bd843d），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-416-swe-20262775 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-416-swe-20262775 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-416-swe-20262775 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-416` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
