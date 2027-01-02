**Task ID:** D-358
**來源：** 推進器（pr_pump.py scan）：分支 `D-358-swe-20262788` 的 PR #1159 與 main 衝突（head 3b2c044a30041d29861559fee08b139cfaa56fd5），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-358-swe-20262788 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-358-swe-20262788 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-358-swe-20262788 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-358` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

### Lead（2027-01-01）：不是產品缺陷，不另開 swe

CI 只有 `lint` 失敗，原因是 main 上的 `docs/architecture/SANDBOX-RENAME/proto/socket.sh` 缺少 shebang，已由 `bda7c91b1` 修正。原 swe 併入 main 後重推即可。

**暫停：** 等重推後的 CI 結果。

## 重驗：PR #1159 CI FAIL（run 53025837751）（head c2dfede333196c133d7066c086fb1f01bdd29725）
**來源：** 任務分支 `D-358-swe-20262788` 的 PR #1159 CI FAIL（run 53025837751）（head c2dfede333196c133d7066c086fb1f01bdd29725），PR https://github.com/wusung/oh-my-moda/pull/1159
**失敗項目**：CI FAIL（run 53025837751）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53025837751 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-358` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1159 與 main 衝突（head c2dfede333196c133d7066c086fb1f01bdd29725）
**來源：** 推進器（pr_pump.py scan）：分支 `D-358-swe-20262788` 的 PR #1159 與 main 衝突（head c2dfede333196c133d7066c086fb1f01bdd29725），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-358-swe-20262788 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-358-swe-20262788 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-358-swe-20262788 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-358` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1159 CI 無基準（head e5ed851e03d97cd91bfabbf0ff65497e8d653414）
**來源：** 任務分支 `D-358-swe-20262788` 的 PR #1159 CI 無基準（head e5ed851e03d97cd91bfabbf0ff65497e8d653414），PR https://github.com/wusung/oh-my-moda/pull/1159
**失敗項目**：CI 無基準（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI ERROR 無基準：main 往回 10 頁的 push run 中沒有 a9a5a5273e7d 祖先且有 build／test 結果的 run（merge-base 太舊，不是暫時性錯誤）：請在 PR 分支合入最新 main 後重推
> 分支太舊，合入最新 main 後以 task_pr.py 重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-358` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
