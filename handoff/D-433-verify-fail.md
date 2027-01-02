**Task ID:** D-433
**來源：** 推進器（pr_pump.py scan）：分支 `D-433-swe-20262792` 的 PR #1190 與 main 衝突（head edd623e42d81140776ade62abf1516feec7b53e1），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-433` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1190 merge-guard FAIL（head e7b661cc6035b59da5f90e94f59246461941405d）
**來源：** 任務分支 `D-433-swe-20262792` 的 PR #1190 merge-guard FAIL（head e7b661cc6035b59da5f90e94f59246461941405d），PR https://github.com/wusung/oh-my-moda/pull/1190
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/D-350-merge-platform.md handoff/D-353-merge-platform.md handoff/D-391-merge-platform.md handoff/D-400-verify-fail.md handoff/D-407-merge-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-433` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1190 merge-guard FAIL（head 594dee1756a73ca7ec15e08faecb16ceae3bb124）
**來源：** 任務分支 `D-433-swe-20262792` 的 PR #1190 merge-guard FAIL（head 594dee1756a73ca7ec15e08faecb16ceae3bb124），PR https://github.com/wusung/oh-my-moda/pull/1190
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/D-120-round-limit-lead.md handoff/D-120-verify-fail.md handoff/D-353-merge-platform.md handoff/D-393-merge-platform.md handoff/D-433-merge-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-433` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1190 與 main 衝突（head b85cc143cbcb63048b74246b42c87e7f32d01dfc）
**來源：** 推進器（pr_pump.py scan）：分支 `D-433-swe-20262792` 的 PR #1190 與 main 衝突（head b85cc143cbcb63048b74246b42c87e7f32d01dfc），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-433` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1190 與 main 衝突（head 77d70274436468cf9f152dfe243d8a3140409016）
**來源：** 推進器（pr_pump.py scan）：分支 `D-433-swe-20262792` 的 PR #1190 與 main 衝突（head 77d70274436468cf9f152dfe243d8a3140409016），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-433` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1190 merge-guard FAIL（head 6391c6c649687c4a88e45dd74370728a8f797e22）
**來源：** 任務分支 `D-433-swe-20262792` 的 PR #1190 merge-guard FAIL（head 6391c6c649687c4a88e45dd74370728a8f797e22），PR https://github.com/wusung/oh-my-moda/pull/1190
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/D-383-merge-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-433` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1190 與 main 衝突（head e63acae7af0b428421cb7f10953b22139b691cc6）
**來源：** 推進器（pr_pump.py scan）：分支 `D-433-swe-20262792` 的 PR #1190 與 main 衝突（head e63acae7af0b428421cb7f10953b22139b691cc6），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-433-swe-20262792 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-433` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1190 CI FAIL（run 53204882647）（head 7aa05f02843b70d5b1ecfa4865276acd8851194d）
**來源：** 任務分支 `D-433-swe-20262792` 的 PR #1190 CI FAIL（run 53204882647）（head 7aa05f02843b70d5b1ecfa4865276acd8851194d），PR https://github.com/wusung/oh-my-moda/pull/1190
**失敗項目**：CI FAIL（run 53204882647）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53204882647 build cargo test 失敗但 log 沒有失敗測試或中止目標（測試編譯失敗？）

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-433` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1190 CI FAIL（run 53207700756）（head 023a37e53ddf84c7168ffb9f2ca151b2dde48e7a）
**來源：** 任務分支 `D-433-swe-20262792` 的 PR #1190 CI FAIL（run 53207700756）（head 023a37e53ddf84c7168ffb9f2ca151b2dde48e7a），PR https://github.com/wusung/oh-my-moda/pull/1190
**失敗項目**：CI FAIL（run 53207700756）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53207700756 build cargo test 失敗但 log 沒有失敗測試或中止目標（測試編譯失敗？）

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-433` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### Lead（2027-01-02）：head `2f3b8831ca` 的 merge-guard FAIL，只需清掉 handoff/ 差異

原因：分支把 `handoff/` 還原成比併入點更新的 main，`git diff main...HEAD` 因此多出 5 個 `handoff/` 檔。產品碼不要改。

1. `git merge main`。
2. `git diff --name-only $(git merge-base main HEAD) HEAD -- handoff/` 必須為空。不空時以 `git restore --source=$(git merge-base main HEAD) --staged --worktree -- handoff/` 還原後 commit；指令被 hook 擋下就停下回報。**不要**用「目前的 main」當還原來源。
3. `git diff --name-only main...HEAD` 只剩本任務的檔案，立即 `task_pr.py open D-433`。

## 重驗：PR #1190 merge-guard FAIL（head 2f3b8831caf6a784ff539da8b84bdf733eaaf897）
**來源：** 任務分支 `D-433-swe-20262792` 的 PR #1190 merge-guard FAIL（head 2f3b8831caf6a784ff539da8b84bdf733eaaf897），PR https://github.com/wusung/oh-my-moda/pull/1190
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/PR-1229-review.md handoff/SA-150-swe-20263041.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-433` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1190 CI FAIL（run 53228162607）（head afcfd8b7b0108e86918b77690e843fe90c553929）
**來源：** 任務分支 `D-433-swe-20262792` 的 PR #1190 CI FAIL（run 53228162607）（head afcfd8b7b0108e86918b77690e843fe90c553929），PR https://github.com/wusung/oh-my-moda/pull/1190
**失敗項目**：CI FAIL（run 53228162607）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53228162607 build cargo test 失敗但 log 沒有失敗測試或中止目標（測試編譯失敗？）

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-433` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1190 merge-guard FAIL（head 05384c837a74d753a828ac0ca818e529f58ad690）
**來源：** 任務分支 `D-433-swe-20262792` 的 PR #1190 merge-guard FAIL（head 05384c837a74d753a828ac0ca818e529f58ad690），PR https://github.com/wusung/oh-my-moda/pull/1190
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/D-433-merge-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-433` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
