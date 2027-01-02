**Task ID:** D-446
**來源：** 推進器（pr_pump.py scan）：分支 `D-446-swe-20262905` 的 PR #1210 與 main 衝突（head bcfb5f36cd2d49cd2f58bab1bca8423c7f93d55f），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-446-swe-20262905 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-446-swe-20262905 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-446-swe-20262905 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-446` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1210 與 main 衝突（head 4afe9fefd417d3b935d10bf856bce00f30ca6dff）
**來源：** 推進器（pr_pump.py scan）：分支 `D-446-swe-20262905` 的 PR #1210 與 main 衝突（head 4afe9fefd417d3b935d10bf856bce00f30ca6dff），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-446-swe-20262905 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-446-swe-20262905 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-446-swe-20262905 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-446` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
