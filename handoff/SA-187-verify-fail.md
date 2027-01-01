**Task ID:** SA-187
**來源：** 推進器（pr_pump.py scan）：分支 `SA-187-swe-20262780` 的 PR #1106 與 main 衝突（head f193b418d27b1747db7df5cf03a64848235c3446），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-187-swe-20262780 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-187-swe-20262780 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-187-swe-20262780 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-187` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

**暫停：** 2026-12-31 lead：與 main 的衝突已解（cc17f7d53），由 lead 的放行腳本測試後重推，不需另開修正 swe。

### Lead（2027-01-01）：不是產品缺陷，不另開 swe

CI 只有 `lint` 失敗，原因是 main 上的 `docs/architecture/SANDBOX-RENAME/proto/socket.sh` 缺少 shebang，已由 `bda7c91b1` 修正。原 swe 併入 main 後重推即可。

**暫停：** 等重推後的 CI 結果。
