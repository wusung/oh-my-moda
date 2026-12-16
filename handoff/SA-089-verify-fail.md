**Task ID:** SA-089
**來源：** 推進器（pr_pump.py scan）：分支 `SA-089-swe-20261509` 的 PR #218 與 main 衝突（head 670c374cde38a62b7f5793224c4e90dc00bce289），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-089-swe-20261509 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-089-swe-20261509 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-089-swe-20261509 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-089` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #241 merge-guard FAIL（head 2eeb70e9fbb7ef9bf3e67cff75e0dc635e6b45d6）
**來源：** 任務分支 `SA-089-swe-20261547` 的 PR #241 merge-guard FAIL（head 2eeb70e9fbb7ef9bf3e67cff75e0dc635e6b45d6），PR https://github.com/wusung/oh-my-moda/pull/241
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-089` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
