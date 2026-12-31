**Task ID:** D-358
**來源：** 推進器（pr_pump.py scan）：分支 `D-358-swe-20262788` 的 PR #1159 與 main 衝突（head 3b2c044a30041d29861559fee08b139cfaa56fd5），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-358-swe-20262788 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-358-swe-20262788 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-358-swe-20262788 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-358` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

### Lead（2027-01-01）：不是產品缺陷，不另開 swe

CI 只有 `lint` 失敗，原因是 main 上的 `docs/architecture/SANDBOX-RENAME/proto/socket.sh` 缺少 shebang，已由 `bda7c91b1` 修正。原 swe 併入 main 後重推即可。

**暫停：** 等重推後的 CI 結果。
