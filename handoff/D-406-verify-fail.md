**Task ID:** D-406
**來源：** 推進器（pr_pump.py scan）：分支 `D-406-swe-20262775` 的 PR #1163 與 main 衝突（head 450ceb6cb54c75d52a6fdc89afefc2bb7632842c），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-406-swe-20262775 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-406-swe-20262775 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-406-swe-20262775 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-406` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1163 merge-guard FAIL（head c8d5bee2b142cd26e244b60dd6ae5455577df9cc）
**來源：** 任務分支 `D-406-swe-20262775` 的 PR #1163 merge-guard FAIL（head c8d5bee2b142cd26e244b60dd6ae5455577df9cc），PR https://github.com/wusung/oh-my-moda/pull/1163
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/CALLSITES-inflight-lead.md handoff/D-120-batches-lead.md handoff/D-151-recheck-qa.md handoff/D-152-recheck-qa.md handoff/D-155-recheck-qa.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-406` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1163 與 main 衝突（head 2ba1d60a6a5485a5d177b3c1faa9f37b28451101）
**來源：** 推進器（pr_pump.py scan）：分支 `D-406-swe-20262775` 的 PR #1163 與 main 衝突（head 2ba1d60a6a5485a5d177b3c1faa9f37b28451101），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-406-swe-20262775 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-406-swe-20262775 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-406-swe-20262775 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-406` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1163 merge-guard FAIL（head 6d31c06b4cbd402abe9c071839a205008305e27c）
**來源：** 任務分支 `D-406-swe-20262775` 的 PR #1163 merge-guard FAIL（head 6d31c06b4cbd402abe9c071839a205008305e27c），PR https://github.com/wusung/oh-my-moda/pull/1163
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/PR-1140-review.md handoff/PR-1147-review.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-406` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1163 merge-guard FAIL（head 38b8441fddb4a5f999c468d8135e55a3464c8b67）
**來源：** 任務分支 `D-406-swe-20262775` 的 PR #1163 merge-guard FAIL（head 38b8441fddb4a5f999c468d8135e55a3464c8b67），PR https://github.com/wusung/oh-my-moda/pull/1163
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/D-441-lead.md handoff/PR-1180-review.md handoff/PR-1194-review.md handoff/PR-1195-review.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-406` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1163 與 main 衝突（head a01c1fa9a4473ccc3a2520d20a27e44c06194575）
**來源：** 推進器（pr_pump.py scan）：分支 `D-406-swe-20262775` 的 PR #1163 與 main 衝突（head a01c1fa9a4473ccc3a2520d20a27e44c06194575），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-406-swe-20262775 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-406-swe-20262775 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-406-swe-20262775 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-406` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
