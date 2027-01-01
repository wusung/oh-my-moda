**Task ID:** SA-187-seg2
**來源：** 任務分支 `SA-187-seg2-swe-20262775` 的 PR #1171 CI FAIL（run 53025681726）（head e077363c6a46917db7eaaa9a9a9193100ef11c2f），PR https://github.com/wusung/oh-my-moda/pull/1171
**失敗項目**：CI FAIL（run 53025681726）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53025681726 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-187-seg2` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1171 與 main 衝突（head 2b3aa5eb4ac897f6e3e7f5cf0887aaefee5cac4b）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-187-seg2-swe-20262775` 的 PR #1171 與 main 衝突（head 2b3aa5eb4ac897f6e3e7f5cf0887aaefee5cac4b），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-187-seg2-swe-20262775 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-187-seg2-swe-20262775 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-187-seg2-swe-20262775 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-187-seg2` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
