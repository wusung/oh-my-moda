**Task ID:** SA-030
**來源：** 任務分支 `SA-030-swe-20262644` 的 PR #998 CI FAIL（run 52582928335）（head 2f68240c833ed6760dbda8fc8f508edf3c13bfee），PR https://github.com/wusung/oh-my-moda/pull/998
**失敗項目**：CI FAIL（run 52582928335）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d198_queue_edges::shrinking_below_the_threshold_keeps_everything run=52582928335 base=52538213710

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-030` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #998 與 main 衝突（head 6051ef6674ae2ae4c149b4121888c7af22609e6d）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-030-swe-20262644` 的 PR #998 與 main 衝突（head 6051ef6674ae2ae4c149b4121888c7af22609e6d），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-030-swe-20262644 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-030-swe-20262644 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-030-swe-20262644 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-030` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
