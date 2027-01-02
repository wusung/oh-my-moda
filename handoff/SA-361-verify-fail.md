**Task ID:** SA-361
**來源：** 任務分支 `SA-361-swe-20262985` 的 PR #1216 merge-guard FAIL（head 9d9599378162735b5c83dfc1e22a0abc81be8506），PR https://github.com/wusung/oh-my-moda/pull/1216
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/SA-361-lead.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-361` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1216 CI FAIL（run 53149437567）（head 09cffb88df46aae125a004b87b7f0b179dd497b0）
**來源：** 任務分支 `SA-361-swe-20262985` 的 PR #1216 CI FAIL（run 53149437567）（head 09cffb88df46aae125a004b87b7f0b179dd497b0），PR https://github.com/wusung/oh-my-moda/pull/1216
**失敗項目**：CI FAIL（run 53149437567）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53149437567 build cargo test 失敗但 log 沒有失敗測試或中止目標（測試編譯失敗？）

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-361` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1216 CI FAIL（run 53157636326）（head 8353cd199eadf0f3b95e3d11c2322b5402d371ed）
**來源：** 任務分支 `SA-361-swe-20262985` 的 PR #1216 CI FAIL（run 53157636326）（head 8353cd199eadf0f3b95e3d11c2322b5402d371ed），PR https://github.com/wusung/oh-my-moda/pull/1216
**失敗項目**：CI FAIL（run 53157636326）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d280_command_guard::no_direct_command_new_outside_exceptions run=53157636326 base=53096499553

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-361` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1216 CI FAIL（run 53164877264）（head 0534559073f2256c9a6200444e75072922526ab6）
**來源：** 任務分支 `SA-361-swe-20262985` 的 PR #1216 CI FAIL（run 53164877264）（head 0534559073f2256c9a6200444e75072922526ab6），PR https://github.com/wusung/oh-my-moda/pull/1216
**失敗項目**：CI FAIL（run 53164877264）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53164877264 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-361` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
