**Task ID:** SA-396
**來源：** 任務分支 `SA-396-swe-20262792` 的 PR #1144 CI FAIL（run 53014510477）（head f1a6e86458b0d508386fb4131912bbadd59ac1c7），PR https://github.com/wusung/oh-my-moda/pull/1144
**失敗項目**：CI FAIL（run 53014510477）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 2 d236_live_position::tools_prompts_queue_and_drafts_keep_the_position,sa210_fixed_bar::long_input_grows_upwards run=53014510477 base=53005154603

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-396` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

**暫停：** 兩項失敗是本 PR 依 FR-335-03 把 `Ctrl+U` 改為只刪畫面列造成的測試前置問題，產品行為正確。已由 `d502a63c6` 修正並審過，放行腳本跑完會更新 PR，不需另開修正 swe（lead，2027-01-01）。

## 重驗：PR #1144 與 main 衝突（head eca0b4486dc2d964d9dac7af5a51bb16714d6772）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-396-swe-20262792` 的 PR #1144 與 main 衝突（head eca0b4486dc2d964d9dac7af5a51bb16714d6772），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-396-swe-20262792 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-396-swe-20262792 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-396-swe-20262792 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-396` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
