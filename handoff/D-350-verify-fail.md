**Task ID:** D-350
**來源：** 推進器（pr_pump.py scan）：分支 `D-350-swe-20262788` 的 PR #1188 與 main 衝突（head 6903cc993ecd273b57c46f091dd8c9e4e4f179ee），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-350` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1188 與 main 衝突（head 527059894929cb8eb3a3075b4cb142dbe34e62ae）
**來源：** 推進器（pr_pump.py scan）：分支 `D-350-swe-20262788` 的 PR #1188 與 main 衝突（head 527059894929cb8eb3a3075b4cb142dbe34e62ae），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-350` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1188 與 main 衝突（head 0453fc36a5b1ea7df6e4244db2e5b640d0d7dade）
**來源：** 推進器（pr_pump.py scan）：分支 `D-350-swe-20262788` 的 PR #1188 與 main 衝突（head 0453fc36a5b1ea7df6e4244db2e5b640d0d7dade），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-350` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1188 與 main 衝突（head 3ad6eb63e0ce40eae4eb4137780e759280696c6a）
**來源：** 推進器（pr_pump.py scan）：分支 `D-350-swe-20262788` 的 PR #1188 與 main 衝突（head 3ad6eb63e0ce40eae4eb4137780e759280696c6a），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-350` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
