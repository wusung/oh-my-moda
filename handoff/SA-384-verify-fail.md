**Task ID:** SA-384
**來源：** 推進器（pr_pump.py scan）：分支 `SA-384-swe-20262788` 的 PR #1158 與 main 衝突（head c1225c403d51dc367ce26ba3c7f1247411a60cd3），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20262788 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20262788 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20262788 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-384` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1225 CI FAIL（run 53192739122）（head dd449b053894cb8909dc1612a4df1c4486faf8d0）
**來源：** 任務分支 `SA-384-swe-20263024` 的 PR #1225 CI FAIL（run 53192739122）（head dd449b053894cb8909dc1612a4df1c4486faf8d0），PR https://github.com/wusung/oh-my-moda/pull/1225
**失敗項目**：CI FAIL（run 53192739122）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53192739122 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-384` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1225 CI FAIL（run 53199574910）（head 7b79719b74538961c20fe9e3009471c0d55f3ae5）
**來源：** 任務分支 `SA-384-swe-20263024` 的 PR #1225 CI FAIL（run 53199574910）（head 7b79719b74538961c20fe9e3009471c0d55f3ae5），PR https://github.com/wusung/oh-my-moda/pull/1225
**失敗項目**：CI FAIL（run 53199574910）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 9 d263_plugin_placeholders::validate::both_manifests_are_checked_in_a_directory,d263_plugin_placeholders::validate::correct_manifest_passes_without_warnings,d263_plugin_placeholders::validate::manifest_from_plugin_init_passes,d263_plugin_placeholders::validate::unknown_field_only_fails_wi

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-384` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1225 CI FAIL（run 53206201016）（head d186e458d017cba77f488137e7702c018aa3ac40）
**來源：** 任務分支 `SA-384-swe-20263024` 的 PR #1225 CI FAIL（run 53206201016）（head d186e458d017cba77f488137e7702c018aa3ac40），PR https://github.com/wusung/oh-my-moda/pull/1225
**失敗項目**：CI FAIL（run 53206201016）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 3 d276_plugin_archive::failed_install_command_is_listed_on_stderr,sa134_plugin_install_git::https_and_ssh_install_with_json,sa384_plugin_mcp_policy::installed_plugins_are_announced_once_before_their_servers_start run=53206201016 base=53096499553

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-384` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1225 與 main 衝突（head cdfd8d9d78fbbf9302da608f6f4127a8c5decfb0）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-384-swe-20263024` 的 PR #1225 與 main 衝突（head cdfd8d9d78fbbf9302da608f6f4127a8c5decfb0），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-384-swe-20263024 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-384` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1225 CI FAIL（run 53278857484）（head ec811c1988d16061c9a71646981fe6d91825bded）
**來源：** 任務分支 `SA-384-swe-20263024` 的 PR #1225 CI FAIL（run 53278857484）（head ec811c1988d16061c9a71646981fe6d91825bded），PR https://github.com/wusung/oh-my-moda/pull/1225
**失敗項目**：CI FAIL（run 53278857484）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53278857484 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-384` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
