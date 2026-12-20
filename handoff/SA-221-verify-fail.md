**Task ID:** SA-221
**來源：** 任務分支 `SA-221-swe-20261352` 的 PR #141 review agent FAIL（head 099887f0d4575510bc47ca91b44c1329483526bf），PR https://github.com/wusung/oh-my-moda/pull/141
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-221｜實作缺陷｜`auth status` 未登入時回報 `method:"api-key"`，與 `loggedIn:false`、`source:"none"` 矛盾，違反 REQ-221 FR-221-06 規定的 `method` 值域（`api-key|oauth|device|none`，未登入應為 `"none"`）:`auth/credential.rs` `AuthSource::method()` 的 `None` 分支預設回傳 `ApiKey`，`auth/status.rs` 直接輸出。
> SA-221｜實作缺陷｜`auth login` TTY 模式未給 `--provider` 時不列出可選 provider、`moda` 排第一，直接靜默預設 `moda`，違反 REQ-221 FR-221-02。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-221` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #141 與 main 衝突（head feab7cf5639d01f1405c5031fd4e922b43b1a851）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-221-swe-20261352` 的 PR #141 與 main 衝突（head feab7cf5639d01f1405c5031fd4e922b43b1a851），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-221` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #141 與 main 衝突（head 366d2a89633d0b59e80ec6b93046d1e840041053）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-221-swe-20261352` 的 PR #141 與 main 衝突（head 366d2a89633d0b59e80ec6b93046d1e840041053），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261352 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-221` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #141 review agent FAIL（head e0144f41036a45b4ccd0775e92877f5a73dc66bf）
**來源：** 任務分支 `SA-221-swe-20261352` 的 PR #141 review agent FAIL（head e0144f41036a45b4ccd0775e92877f5a73dc66bf），PR https://github.com/wusung/oh-my-moda/pull/141
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-221｜實作缺陷｜commands/auth 端的 AuthCommands 型別不統一:crates/oh-my-moda-cli/src/commands/auth/args.rs 既 `use crate::commands::auth::AuthCommands` 再自行定義 `pub(crate) enum AuthCommands`（同名異型），`Commands::Auth` 綁的是 args.rs 端的型別；而 crates/oh-my-moda-cli/src/commands/auth/mod.rs 另定義 `AuthCommands` 並以 `pub(crate) async fn run(cmd: AuthCommands)` 接收，app.rs 把 args.rs 端的值傳入 `commands::auth::run(auth_cmd)`，型別不相容，無法通過 `cargo check` 編譯。與 PR 聲稱的本機驗收（cargo check --workspace --tests 通過）及 FR-221-02 命令入口需求矛盾，須統一為同一 AuthC

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-221` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #462 與 main 衝突（head db3283953f48c19b17c16b09c7ded3747361c8cf）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-221-swe-20261920` 的 PR #462 與 main 衝突（head db3283953f48c19b17c16b09c7ded3747361c8cf），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-221` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #462 與 main 衝突（head 856a1d0080070be6e500042eae254e801ba8eeee）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-221-swe-20261920` 的 PR #462 與 main 衝突（head 856a1d0080070be6e500042eae254e801ba8eeee），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-221` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #462 與 main 衝突（head 3e9fd3eb936f88da0dbd7e982c78b2b35d5a9697）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-221-swe-20261920` 的 PR #462 與 main 衝突（head 3e9fd3eb936f88da0dbd7e982c78b2b35d5a9697），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-221` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #462 與 main 衝突（head 34472352b674e994e59fe3df69bdf7a7cd3ed522）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-221-swe-20261920` 的 PR #462 與 main 衝突（head 34472352b674e994e59fe3df69bdf7a7cd3ed522），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-221` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #462 與 main 衝突（head 689ba812e8a207e2990dd22b395fbb6040387a86）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-221-swe-20261920` 的 PR #462 與 main 衝突（head 689ba812e8a207e2990dd22b395fbb6040387a86），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-221-swe-20261920 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-221` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
