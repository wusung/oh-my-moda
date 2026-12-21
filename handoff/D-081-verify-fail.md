**Task ID:** D-081
**來源：** 推進器（pr_pump.py scan）：分支 `D-081-swe-20262100` 的 PR #552 與 main 衝突（head 01ba8900bd3c8834698eaca103cbdf14364f2679），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262100 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262100 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262100 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-081` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
