**Task ID:** D-116
**來源：** 推進器（pr_pump.py scan）：分支 `D-116-swe-20262242` 的 PR #636 與 main 衝突（head 5c385806937c46c6b89d8ac91d916badf1209608），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-116-swe-20262242 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-116-swe-20262242 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-116-swe-20262242 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-116` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #636 CI FAIL（run 51152353942）（head 2b89c04ea3a6ba9243b72735ac633fbd1bda6b92）
**來源：** 任務分支 `D-116-swe-20262242` 的 PR #636 CI FAIL（run 51152353942）（head 2b89c04ea3a6ba9243b72735ac633fbd1bda6b92），PR https://github.com/wusung/oh-my-moda/pull/636
**失敗項目**：CI FAIL（run 51152353942）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 51152353942 build cargo test 失敗但 log 沒有失敗測試或中止目標（測試編譯失敗？）
> 此 head 的 CI 失敗先前與main a2a866d6257f 相同（main 壞了）；main 已修好，但 PR 的 CI 是在壞掉的 main 上跑的：請在分支 git merge origin/main（不 rebase）後重推（pr/*：pr-open.sh；task／fix：task_pr.py open）觸發新 CI，再看是否仍失敗。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-116` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #636 review agent FAIL（head 0a48b2da2e3b7f967261c3b91fb4966fffa72aab）
**來源：** 任務分支 `D-116-swe-20262242` 的 PR #636 review agent FAIL（head 0a48b2da2e3b7f967261c3b91fb4966fffa72aab），PR https://github.com/wusung/oh-my-moda/pull/636
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-116｜實作缺陷｜與現在的 main 合併後，本 PR 新增的測試 `product_list_matches_expected_keys` 必定失敗。D-113（PR #644）已合入 main，在 `SENSITIVE_ENV_VARS` 清單尾端加了 `crate::trust::TRUST_ENV`（`OMMD_TRUST_WORKSPACE`，main 的 `oh-my-moda-config/src/env.rs:109`）；本 PR head 沒有這一項，`cli/tests/d116_subprocess_env.rs` 的 `KEYS` 只列 9 個並要求與產品清單完全相等，合併後清單是 10 個。兩邊改在清單的不同位置，git 預期會自動合併而不報衝突；PR 既有的 CI 與本機測試結果早於 #644 合入，測不到。直接合入會讓 main 的測試變紅。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-116` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #636 與 main 衝突（head b26a2b0a43e56d1fe97a5ba204ee5aed44fc0ee4）
**來源：** 推進器（pr_pump.py scan）：分支 `D-116-swe-20262242` 的 PR #636 與 main 衝突（head b26a2b0a43e56d1fe97a5ba204ee5aed44fc0ee4），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-116-swe-20262242 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-116-swe-20262242 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-116-swe-20262242 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-116` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
