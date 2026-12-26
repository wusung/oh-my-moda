**Task ID:** SA-082
**來源：** 推進器（pr_pump.py scan）：分支 `SA-082-swe-20261491` 的 PR #210 與 main 衝突（head a36f8b48515f63ad7649f6761093909e98d09af4），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-082-swe-20261491 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-082-swe-20261491 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-082-swe-20261491 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-082` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #224 CI FAIL（run 49812940522）（head f386871dd9bc25f159851679a043d1e11dfa8e32）
**來源：** 任務分支 `SA-082-swe-20261519` 的 PR #224 CI FAIL（run 49812940522）（head f386871dd9bc25f159851679a043d1e11dfa8e32），PR https://github.com/wusung/oh-my-moda/pull/224
**失敗項目**：CI FAIL（run 49812940522）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 49812940522 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-082` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #234 merge-guard FAIL（head 0c9c194ed593eaaee8554c59f78e3cd10aaa0893）
**來源：** 任務分支 `SA-082-swe-20261539` 的 PR #234 merge-guard FAIL（head 0c9c194ed593eaaee8554c59f78e3cd10aaa0893），PR https://github.com/wusung/oh-my-moda/pull/234
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-082` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #336 merge-guard FAIL（head b3633faeb55653ab3078926cc4c67066a8651243）
**來源：** 任務分支 `SA-082-swe-20261737` 的 PR #336 merge-guard FAIL（head b3633faeb55653ab3078926cc4c67066a8651243），PR https://github.com/wusung/oh-my-moda/pull/336
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-082` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #799 CI FAIL（run 51609632001）（head 27e327617304cc5208ff100a06b3c094e6e05e64）
**來源：** 任務分支 `SA-082-swe-20262401` 的 PR #799 CI FAIL（run 51609632001）（head 27e327617304cc5208ff100a06b3c094e6e05e64），PR https://github.com/wusung/oh-my-moda/pull/799
**失敗項目**：CI FAIL（run 51609632001）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 51609632001 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-082` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
