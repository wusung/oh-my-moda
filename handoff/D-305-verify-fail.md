**Task ID:** D-305
**來源：** 任務分支 `D-305-swe-20262524` 的 PR #897 CI FAIL（run 52059576757）（head 8159043c0ada4db4f0a1ab5f6ee8c6e7f3e9e5f3），PR https://github.com/wusung/oh-my-moda/pull/897
**失敗項目**：CI FAIL（run 52059576757）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 52059576757 build cargo test 失敗但 log 沒有失敗測試或中止目標（測試編譯失敗？）

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-305` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

**暫停：** lead 2026-12-27：使用者授權的獨立 dev swe-20262524 正在同一 worktree 修正 D-305，不得另開 swe。swe-20262524 結束而 PR #897 仍未過時，由 lead 移除本行。

## 重驗：PR #897 與 main 衝突（head 8159043c0ada4db4f0a1ab5f6ee8c6e7f3e9e5f3）
**來源：** 推進器（pr_pump.py scan）：分支 `D-305-swe-20262524` 的 PR #897 與 main 衝突（head 8159043c0ada4db4f0a1ab5f6ee8c6e7f3e9e5f3），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/independent-dev-20261227 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/independent-dev-20261227 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/independent-dev-20261227 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-305` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
