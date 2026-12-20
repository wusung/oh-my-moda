**Task ID:** D-060
**來源：** 推進器（pr_pump.py scan）：分支 `D-060-swe-20261951` 的 PR #487 與 main 衝突（head 61eb29946185f2a097f8a7183139bb3c9ffbe358），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20261951 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20261951 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20261951 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-060` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #514 與 main 衝突（head 764fa595e1436aa4cb56bc8d983981d8094b03c9）
**來源：** 推進器（pr_pump.py scan）：分支 `D-060-swe-20262003` 的 PR #514 與 main 衝突（head 764fa595e1436aa4cb56bc8d983981d8094b03c9），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262003 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262003 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262003 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-060` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #540 與 main 衝突（head 00f4fcdcabeb122dbe4b74b8ea3f94e22a1443e1）
**來源：** 推進器（pr_pump.py scan）：分支 `D-060-swe-20262062` 的 PR #540 與 main 衝突（head 00f4fcdcabeb122dbe4b74b8ea3f94e22a1443e1），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-060` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #540 與 main 衝突（head 62dbb2b786e942c93f899d1c427c097e0bb28404）
**來源：** 推進器（pr_pump.py scan）：分支 `D-060-swe-20262062` 的 PR #540 與 main 衝突（head 62dbb2b786e942c93f899d1c427c097e0bb28404），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262062 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262062 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262062 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-060` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
