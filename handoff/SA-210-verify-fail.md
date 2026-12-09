**失敗項目**：分支不存在

**真實輸出**：
找不到分支 SA-21

**建議修正點**：請確認分支是否正確創建，或者任務是否已經被處理。

**分類：** 實作缺陷

## 重驗：PR #30 與 main 衝突（head 5e2eacf65606809ca739e3d6cd204be4e918d278）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-210-swe-1167` 的 PR #30 與 main 衝突（head 5e2eacf65606809ca739e3d6cd204be4e918d278），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167 merge main`（不要 rebase／force），解衝突（codemod 改檔），`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167/oh-my-moda && cargo check --workspace`，`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #30 review agent FAIL（head 5e2eacf65606809ca739e3d6cd204be4e918d278）
**來源：** 任務分支 `SA-210-swe-1167` 的 PR #30 review agent FAIL（head 5e2eacf65606809ca739e3d6cd204be4e918d278），PR https://github.com/wusung/oh-my-moda/pull/30
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-210｜實作缺陷｜修改 prompt 函式，使其忽略 session name，導致既有測試失敗（cargo test）

**建議修正點**：在原分支修正、cargo check、commit，再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
