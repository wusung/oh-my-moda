**Task ID:** D-020
**來源：** 推進器（pr_pump.py scan）：分支 `D-020-swe-20261387` 的 PR #156 與 main 衝突（head 94bd91f1cb5894459c66fa998b1422bc7b971531），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261387 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261387 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261387 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-020` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #156 CI FAIL（run 49444079734）（head 18d43fe9654fbcc7b3b2679ef7b5e9ebe164df46）
**來源：** 任務分支 `D-020-swe-20261387` 的 PR #156 CI FAIL（run 49444079734）（head 18d43fe9654fbcc7b3b2679ef7b5e9ebe164df46），PR https://github.com/wusung/oh-my-moda/pull/156
**失敗項目**：CI FAIL（run 49444079734）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 49444079734 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-020` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #195 merge-guard FAIL（head 744b3be8315251aa409002da9ffdc15ef6ed26a3）
**來源：** 任務分支 `D-020-swe-20261453` 的 PR #195 merge-guard FAIL（head 744b3be8315251aa409002da9ffdc15ef6ed26a3），PR https://github.com/wusung/oh-my-moda/pull/195
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-020` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
