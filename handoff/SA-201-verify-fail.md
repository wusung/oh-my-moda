**Task ID:** SA-201
**來源：** 推進器（pr_pump.py scan）：分支 `SA-201-swe-20261286` 的 PR #97 與 main 衝突（head 1cda05065423eb3e3e79544f07362ff159a74861），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；不在本機編譯（cargo 閘門擋 build／check／test，一律由 GitHub Actions 判定）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-201` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
