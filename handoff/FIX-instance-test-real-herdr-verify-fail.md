**Task ID:** FIX-instance-test-real-herdr
**來源：** 任務分支 `FIX-instance-test-real-herdr-swe-20261790` 的 PR #367 CI FAIL（run 50433236959）（head 7ffde8a44f059b2b5289c01c62001c144cb8492c），PR https://github.com/wusung/oh-my-moda/pull/367
**失敗項目**：CI FAIL（run 50433236959）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 ommd::commands::autocompact::tests::set_percent_writes_settings run=50433236959 base=50414178961

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open FIX-instance-test-real-herdr` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #367 review agent FAIL（head 7ffde8a44f059b2b5289c01c62001c144cb8492c）
**來源：** 任務分支 `FIX-instance-test-real-herdr-swe-20261790` 的 PR #367 review agent FAIL（head 7ffde8a44f059b2b5289c01c62001c144cb8492c），PR https://github.com/wusung/oh-my-moda/pull/367
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> FIX-instance-test-real-herdr-swe-20261790｜實作缺陷｜`herdr_cmd()` 在 `OMMD_HERDR_CMD` 未設定或為空時，進入 `_ => herdr_cmd()` 無限遞迴、無終止條件；實際執行環境若未設定該變數（生產路徑與預設行為）會 stack overflow／panic，所有 instance 指令皆會崩潰。回退應為 `Command::new("herdr")`，須先修正後重推再審。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open FIX-instance-test-real-herdr` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #367 與 main 衝突（head 9f0e365a38e594d39049486b696b8b4aefbbbe95）
**來源：** 推進器（pr_pump.py scan）：分支 `FIX-instance-test-real-herdr-swe-20261790` 的 PR #367 與 main 衝突（head 9f0e365a38e594d39049486b696b8b4aefbbbe95），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/FIX-instance-test-real-herdr-swe-20261790 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/FIX-instance-test-real-herdr-swe-20261790 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/FIX-instance-test-real-herdr-swe-20261790 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open FIX-instance-test-real-herdr` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
