**Task ID:** SA-437
**來源：** 任務分支 `SA-437-swe-20262796` 的 PR #1218 CI FAIL（run 53156232955）（head 8fc1a8256100ee08eeb27ef77719492f929b08b4），PR https://github.com/wusung/oh-my-moda/pull/1218
**失敗項目**：CI FAIL（run 53156232955）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 35 d172_readonly_bash::ac_304_07_additional_directories,d172_readonly_bash::commands_that_write_or_leave_the_directory_are_refused,d172_readonly_bash::d270_a_directory_after_a_long_option_with_a_value,d172_readonly_bash::d271_grep_filters_with_an_unquoted_wildcard,d172_readonly_fuzz::ever

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-437` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1218 與 main 衝突（head 531eabfb9098b4475bdd78ed17590170f7902d1b）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-437-swe-20262796` 的 PR #1218 與 main 衝突（head 531eabfb9098b4475bdd78ed17590170f7902d1b），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-437-swe-20262796 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-437-swe-20262796 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-437-swe-20262796 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-437` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
