**Task ID:** SA-205
**來源：** 推進器（pr_pump.py scan）：分支 `SA-205-swe-20261224` 的 PR #36 與 main 衝突（head fa52e3e8368950df511ccfe7ce24b2529e568073），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-20261224 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-20261224 merge main`（不要 rebase／force），解衝突（codemod 改檔；不在本機編譯（cargo 閘門擋 build／check／test，一律由 GitHub Actions 判定）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-20261224 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-205` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
