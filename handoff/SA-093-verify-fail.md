**Task ID:** SA-093
**來源：** 推進器（pr_pump.py scan）：分支 `SA-093-swe-20261576` 的 PR #262 與 main 衝突（head 4d03436ca57ec29857f020b430a0d41dc7b70df6），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20261576 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20261576 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20261576 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-093` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #291 CI FAIL（run 50102209535）（head 0679bea9d1040e1a98b2c3e2b13c0d04c577a8f5）
**來源：** 任務分支 `SA-093-swe-20261647` 的 PR #291 CI FAIL（run 50102209535）（head 0679bea9d1040e1a98b2c3e2b13c0d04c577a8f5），PR https://github.com/wusung/oh-my-moda/pull/291
**失敗項目**：CI FAIL（run 50102209535）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50102209535 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-093` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
