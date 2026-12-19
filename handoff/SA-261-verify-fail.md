**Task ID:** SA-261
**來源：** 推進器（pr_pump.py scan）：分支 `SA-261-swe-20261906` 的 PR #446 與 main 衝突（head 843f5add0030f7bf958590f6612ffed397a39c77），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-261-swe-20261906 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-261-swe-20261906 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-261-swe-20261906 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-261` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
