**Task ID:** D-199
**來源：** 推進器（pr_pump.py scan）：分支 `D-199-swe-20262434` 的 PR #825 與 main 衝突（head 1627e59407dc1b459fcc58af616ee9904c89acbb），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-199-swe-20262434 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-199-swe-20262434 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-199-swe-20262434 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-199` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷


## 重驗：PR #825 review agent FAIL（head 7d11ba3aed266211d81373999de0467ec0c4caf0）
**來源：** 任務分支 `D-199-swe-20262434` 的 PR #825 review agent FAIL（head 7d11ba3aed266211d81373999de0467ec0c4caf0），PR https://github.com/wusung/oh-my-moda/pull/825
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-199｜實作缺陷｜回合中送達的長貼上在對話區印出全文。重現:固定底部區、工具執行中貼上 10 行並按 Enter；工具批次結束後，對話區印出 10 行原文，而不是 `[Pasted text #N +M lines]`。原因:`crates/oh-my-moda-cli/src/input_queue.rs:175` 取 `i.text`（貼上全文），`input_queue.rs:232` 直接交給 `echo_queued`。回合結束送出的既有路徑（`crates/oh-my-moda-cli/src/interactive/queued.rs:40-45`）先經 `fold` 折疊成佔位符再印。違反 REQ-201 FR-201-04「畫面上該提交顯示佔位符」。修正方向:送給模型維持全文，印到對話區改用折疊後文字，並補長貼上的回合中送達測試。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-199` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

**暫停：** 使用者 2026-12-26 指示由 chat 在原 worktree 直接修，推出新 head 後移除本行；不要派 swe。
