**Task ID:** D-087
**來源：** 推進器（pr_pump.py scan）：分支 `D-087-swe-20262739` 的 PR #1068 與 main 衝突（head bc950a6b2f555235e4e8bc905248e5df1fc3fa4b），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-087-swe-20262739 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-087-swe-20262739 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-087-swe-20262739 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-087` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

**暫停：** lead 已備好修正檔，由 swe-20262737 執行 /tmp/lead-087b/run.sh 重推 PR #1068，不要另開 swe。
