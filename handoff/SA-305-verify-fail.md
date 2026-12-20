**Task ID:** SA-305
**來源：** 推進器（pr_pump.py scan）：分支 `SA-305-swe-20261957` 的 PR #492 與 main 衝突（head 1a4496aa03af1d18dde96584ad8c3b5291ccf773），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-305` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #492 與 main 衝突（head 9ca05065bf731cdb138868bb032e767d831ae458）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-305-swe-20261957` 的 PR #492 與 main 衝突（head 9ca05065bf731cdb138868bb032e767d831ae458），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-305` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
