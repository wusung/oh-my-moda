**Task ID:** D-136
**來源：** 任務分支 `D-136-swe-20262613` 的 PR #973 CI FAIL（run 52493237762）（head c1865de5629169ff1bff6658179bab77d964c7af），PR https://github.com/wusung/oh-my-moda/pull/973
**失敗項目**：CI FAIL（run 52493237762）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d235_worktree_state::l5_deleted_worktree_returns_to_the_original_directory run=52493237762 base=52486119748

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-136` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #973 CI FAIL（run 52496703430）（head 6e69a89a2279ad8498015e1e33fbd854d342731d）
**來源：** 任務分支 `D-136-swe-20262613` 的 PR #973 CI FAIL（run 52496703430）（head 6e69a89a2279ad8498015e1e33fbd854d342731d），PR https://github.com/wusung/oh-my-moda/pull/973
**失敗項目**：CI FAIL（run 52496703430）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 req285_input_echo::req285_ac08_ctrl_c_twice_restores_echo_and_icanon run=52496703430 base=52486119748

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-136` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #973 CI FAIL（run 52502554274）（head a45e7709e06c34f3c2d8c1b90090ea6e9923053f）
**來源：** 任務分支 `D-136-swe-20262613` 的 PR #973 CI FAIL（run 52502554274）（head a45e7709e06c34f3c2d8c1b90090ea6e9923053f），PR https://github.com/wusung/oh-my-moda/pull/973
**失敗項目**：CI FAIL（run 52502554274）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d151_mcp_env_approval::ac299_13_stdio_server_shows_the_original_text run=52502554274 base=52486119748

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-136` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
