**Task ID:** D-111
**來源：** 任務分支 `D-111-swe-20262544` 的 PR #920 CI FAIL（run 52226671014）（head a9aede71dd050ff9410e16b412ad001d8c577687），PR https://github.com/wusung/oh-my-moda/pull/920
**失敗項目**：CI FAIL（run 52226671014）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 52226671014 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-111` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #920 merge-guard FAIL（head a3ae56a7f255ea588cec265ba0e0f7d0e33efb77）
**來源：** 任務分支 `D-111-swe-20262544` 的 PR #920 merge-guard FAIL（head a3ae56a7f255ea588cec265ba0e0f7d0e33efb77），PR https://github.com/wusung/oh-my-moda/pull/920
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/D-111-swe-20262544.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-111` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #934 CI FAIL（run 52315748308）（head df4480820a9ad4b4db634cb8c91082e1f5b496c1）
**來源：** 任務分支 `D-111-swe-20262555` 的 PR #934 CI FAIL（run 52315748308）（head df4480820a9ad4b4db634cb8c91082e1f5b496c1），PR https://github.com/wusung/oh-my-moda/pull/934
**失敗項目**：CI FAIL（run 52315748308）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 52315748308 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-111` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #934 與 main 衝突（head f4c2da0c94730df2a956a80cac3b49e98f5e8300）
**來源：** 推進器（pr_pump.py scan）：分支 `D-111-swe-20262555` 的 PR #934 與 main 衝突（head f4c2da0c94730df2a956a80cac3b49e98f5e8300），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-20262555 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-20262555 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-20262555 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-111` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
