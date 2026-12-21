**Task ID:** D-081
**來源：** 推進器（pr_pump.py scan）：分支 `D-081-swe-20262100` 的 PR #552 與 main 衝突（head 01ba8900bd3c8834698eaca103cbdf14364f2679），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262100 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262100 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-081-swe-20262100 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-081` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #552 CI FAIL（run 50731995702）（head fc634406f0225b72d530723f1ae39e9b39613e42）
**來源：** 任務分支 `D-081-swe-20262100` 的 PR #552 CI FAIL（run 50731995702）（head fc634406f0225b72d530723f1ae39e9b39613e42），PR https://github.com/wusung/oh-my-moda/pull/552
**失敗項目**：CI FAIL（run 50731995702）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50731995702 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-081` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #578 CI FAIL（run 50803107289）（head aa1b6454d2b3d981d5f9850d8f56ffb62ebb29e6）
**來源：** 任務分支 `D-081-swe-20262145` 的 PR #578 CI FAIL（run 50803107289）（head aa1b6454d2b3d981d5f9850d8f56ffb62ebb29e6），PR https://github.com/wusung/oh-my-moda/pull/578
**失敗項目**：CI FAIL（run 50803107289）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50803107289 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-081` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #578 review agent FAIL（head ae175ccfda55ac649e9e4f185af8e6767c1ae4b3）
**來源：** 任務分支 `D-081-swe-20262145` 的 PR #578 review agent FAIL（head ae175ccfda55ac649e9e4f185af8e6767c1ae4b3），PR https://github.com/wusung/oh-my-moda/pull/578
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-081｜需求待釐清｜statusLine context_window_size 仍維持固定 128000（ASSUMED_CONTEXT_WINDOW，statusline.rs:62 未動），未達 AC「context_window_size 依模型實際上限而非固定 128000」；codebase 雖有 model_limits 資料來源，但為非同步網路抓取，未接入 snapshot_payload 的同步路徑，需 lead/PM 釐清是否納入本任務或另排 follow-up。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-081` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清
