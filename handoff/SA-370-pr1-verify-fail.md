**Task ID:** SA-370-pr1
**來源：** 任務分支 `SA-370-pr1-swe-20262788` 的 PR #1167 CI FAIL（run 53025292553）（head cb2c4d079eff962ad4fe668b90666ba8ae544b4c），PR https://github.com/wusung/oh-my-moda/pull/1167
**失敗項目**：CI FAIL（run 53025292553）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53025292553 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-370-pr1` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1167 與 main 衝突（head 0b64e42f7cc123f3168b6948ecefa760bec75513）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-370-pr1-swe-20262788` 的 PR #1167 與 main 衝突（head 0b64e42f7cc123f3168b6948ecefa760bec75513），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-370-pr1-swe-20262788 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-370-pr1-swe-20262788 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-370-pr1-swe-20262788 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-370-pr1` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1167 與 main 衝突（head 2cce1ae07d2d01d44cdb0218464d991a8d87b76c）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-370-pr1-swe-20262788` 的 PR #1167 與 main 衝突（head 2cce1ae07d2d01d44cdb0218464d991a8d87b76c），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-370-pr1-swe-20262788 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-370-pr1-swe-20262788 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-370-pr1-swe-20262788 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-370-pr1` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
