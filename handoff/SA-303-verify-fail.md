**Task ID:** SA-303
**來源：** 推進器（pr_pump.py scan）：分支 `SA-303-swe-20261953` 的 PR #490 與 main 衝突（head 648e89f6984f07e0708a12834a4ecf3d4c8b7f76），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-303` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #490 與 main 衝突（head c391cb30d198acdfb6b37053da6412e18c431589）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-303-swe-20261953` 的 PR #490 與 main 衝突（head c391cb30d198acdfb6b37053da6412e18c431589），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-303` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #490 與 main 衝突（head ecca006d1fe999cebd71d722279593c5400a729f）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-303-swe-20261953` 的 PR #490 與 main 衝突（head ecca006d1fe999cebd71d722279593c5400a729f），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-303` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #490 與 main 衝突（head b942d3c5a11427e4a6836108ad615e8c9298556a）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-303-swe-20261953` 的 PR #490 與 main 衝突（head b942d3c5a11427e4a6836108ad615e8c9298556a），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-303` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #490 CI FAIL（run 50604721473）（head c1330abecdc58de0334ed25b13d0f1d057bc1527）
**來源：** 任務分支 `SA-303-swe-20261953` 的 PR #490 CI FAIL（run 50604721473）（head c1330abecdc58de0334ed25b13d0f1d057bc1527），PR https://github.com/wusung/oh-my-moda/pull/490
**失敗項目**：CI FAIL（run 50604721473）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50604721473 job=scripts-e2e

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-303` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #490 CI FAIL（run 50609654082）（head 7ed34c9480748fe94777906b1fcdeb770f50cc18）
**來源：** 任務分支 `SA-303-swe-20261953` 的 PR #490 CI FAIL（run 50609654082）（head 7ed34c9480748fe94777906b1fcdeb770f50cc18），PR https://github.com/wusung/oh-my-moda/pull/490
**失敗項目**：CI FAIL（run 50609654082）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50609654082 job=scripts-e2e
> 此 head 的 CI 失敗先前與main 027416557bdf 相同（main 壞了）；main 已修好，但 PR 的 CI 是在壞掉的 main 上跑的：請在分支 git merge origin/main（不 rebase）後重推（pr/*：pr-open.sh；task／fix：task_pr.py open）觸發新 CI，再看是否仍失敗。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-303` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
