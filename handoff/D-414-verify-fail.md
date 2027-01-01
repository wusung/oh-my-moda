**Task ID:** D-414
**來源：** 推進器（pr_pump.py scan）：分支 `D-414-swe-20262788` 的 PR #1191 與 main 衝突（head 560690df10f494809c6380f2690cab4df7ed6043），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-414` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1191 CI FAIL（run 53057586502）（head 36bf97910d535238ea4f23dab2c194a8df811474）
**來源：** 任務分支 `D-414-swe-20262788` 的 PR #1191 CI FAIL（run 53057586502）（head 36bf97910d535238ea4f23dab2c194a8df811474），PR https://github.com/wusung/oh-my-moda/pull/1191
**失敗項目**：CI FAIL（run 53057586502）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 2 d177_hook_layers::invalid_managed_switch_stops_startup,sa395_remote_tools::denied_calls_are_blocked_without_asking run=53057586502 base=53032618945

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-414` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1191 merge-guard FAIL（head dcc00ca06099996b7de474139170a91ab92adecb）
**來源：** 任務分支 `D-414-swe-20262788` 的 PR #1191 merge-guard FAIL（head dcc00ca06099996b7de474139170a91ab92adecb），PR https://github.com/wusung/oh-my-moda/pull/1191
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/D-414-merge-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-414` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1191 merge-guard FAIL（head 885ed42b6163aef7a3fc1a01dfd0982c35906515）
**來源：** 任務分支 `D-414-swe-20262788` 的 PR #1191 merge-guard FAIL（head 885ed42b6163aef7a3fc1a01dfd0982c35906515），PR https://github.com/wusung/oh-my-moda/pull/1191
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/D-414-merge-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-414` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1191 與 main 衝突（head e7c06ac672c3dbff60c0be00418f54d18898acda）
**來源：** 推進器（pr_pump.py scan）：分支 `D-414-swe-20262788` 的 PR #1191 與 main 衝突（head e7c06ac672c3dbff60c0be00418f54d18898acda），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-414-swe-20262788 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-414` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1191 merge-guard FAIL（head 03f20b8a016db9c5d9df78e342a8b3c66bb687d0）
**來源：** 任務分支 `D-414-swe-20262788` 的 PR #1191 merge-guard FAIL（head 03f20b8a016db9c5d9df78e342a8b3c66bb687d0），PR https://github.com/wusung/oh-my-moda/pull/1191
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/D-414-merge-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-414` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1191 merge-guard FAIL（head 28051cba4b301442c02bfc18ae15f019be5e50ed）
**來源：** 任務分支 `D-414-swe-20262788` 的 PR #1191 merge-guard FAIL（head 28051cba4b301442c02bfc18ae15f019be5e50ed），PR https://github.com/wusung/oh-my-moda/pull/1191
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/D-414-merge-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-414` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1191 CI FAIL（run 53122763082）（head 2377dcc6301180a19ef16a1627b06471e7e073b5）
**來源：** 任務分支 `D-414-swe-20262788` 的 PR #1191 CI FAIL（run 53122763082）（head 2377dcc6301180a19ef16a1627b06471e7e073b5），PR https://github.com/wusung/oh-my-moda/pull/1191
**失敗項目**：CI FAIL（run 53122763082）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 2 d179_broken_settings_mcp::ac14_project_flag_and_plugin_servers,sa384_plugin_mcp_policy::restricted_modes_do_not_start_plugin_servers run=53122763082 base=53096499553

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-414` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
