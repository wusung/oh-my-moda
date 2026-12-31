**Task ID:** SA-366
**來源：** 推進器（pr_pump.py scan）：分支 `SA-366-swe-20262757` 的 PR #1087 與 main 衝突（head 4ff149399cd4f3bbadf146ee3a9e5065b881ce14），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262757 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262757 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262757 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-366` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1097 CI FAIL（run 52952467999）（head bc373ee530d48deb97e10a1667ec93bc0937e6ff）
**來源：** 任務分支 `SA-366-swe-20262771` 的 PR #1097 CI FAIL（run 52952467999）（head bc373ee530d48deb97e10a1667ec93bc0937e6ff），PR https://github.com/wusung/oh-my-moda/pull/1097
**失敗項目**：CI FAIL（run 52952467999）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 ommd::commands::auth::chatgpt::tests::labels_fall_back_to_the_subject_and_drop_control_codes run=52952467999 base=52936080510

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-366` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
