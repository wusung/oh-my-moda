**Task ID:** D-199
**來源：** 推進器（pr_pump.py scan）：分支 `D-199-swe-20262434` 的 PR #825 與 main 衝突（head 1627e59407dc1b459fcc58af616ee9904c89acbb），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-199-swe-20262434 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-199-swe-20262434 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-199-swe-20262434 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-199` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

**暫停：** 使用者 2026-12-26 指示由 chat 在原 worktree 直接修，推出新 head 後移除本行；不要派 swe。
