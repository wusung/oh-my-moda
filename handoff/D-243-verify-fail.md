**Task ID:** D-243
**來源：** 推進器（pr_pump.py scan）：分支 `D-243-swe-20262387` 的 PR #784 與 main 衝突（head 5589371d88a19aaaacf70dc2feb9766e6400c0ac），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-243-swe-20262387 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-243-swe-20262387 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-243-swe-20262387 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-243` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #789 merge-guard FAIL（head d570131d0b37e1c7468de443a87cf683d556b4f0）
**來源：** 任務分支 `D-243-swe-20262387` 的 PR #789 merge-guard FAIL（head d570131d0b37e1c7468de443a87cf683d556b4f0），PR https://github.com/wusung/oh-my-moda/pull/789
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/PR-778-review-fail-coordinator.md handoff/PR-778-review.md handoff/PR-782-done-platform.md handoff/PR-784-review.md handoff/REGRESS-37f7cf48f-triage.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-243` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

**暫停：** 已結案，不再派工。D-243 由 PR #784（09a3cc0c0）合入 main；#789 為空的重複 PR，2026-12-26 已關閉。

**Done（chat 2026-12-26）：** 無剩餘工作。
