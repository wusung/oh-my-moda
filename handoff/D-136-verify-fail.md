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

### lead 判定：PR #973 第五次 CI（run 52511306775，head `3ac92d8bc`，2026-12-29）

6450 項中只有 `d184_approval_prompt::ac14_subagent_shows_every_parameter` 失敗，與本單的程式無關，**不要改產品碼**。

- **原因：** 互動模式依規格（REQ-319 FR-319-18）在背景連 MCP，共用測試工具 `d184_support` 的 `turn()` 沒等伺服器連上就送出訊息，子代理因此偶爾沒有 MCP 工具。同一測試在 PR #975、#976、#977 的 CI 都通過。
- **修法：** `turn()` 送出訊息前，等伺服器收到 `tools/list`。使用它的測試都會載入這個伺服器。

接手者依序用 Bash 執行（lead 已寫好，語法與 module_lint 已在副本檢查，測試尚未執行）：

1. `cd /home/ubuntu/Workspace/oh-my-moda-wt/D-136-swe-20262613 && git merge --no-edit main && python3 -I /tmp/lead-136/fix_mcp_wait.py "$PWD"`，須印出 `D136-MCP-WAIT OK`。
2. `git add oh-my-moda/crates/oh-my-moda-cli/tests/it/d184_support/mod.rs && git commit -m 'D-136: 互動測試等 MCP 伺服器連上再送出訊息' && git status --short`，須是空的。
3. `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d184_`，須為 `QUICK PASS`，貼 run 編號與通過數。
4. `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-136`（沿用原說明），看到 `TASKPR OPEN` 就結束。

## 重驗：PR #973 CI FAIL（run 52511306775）（head 3ac92d8bc062645f731bb5c79e5ed89fad3f5a8f）
**來源：** 任務分支 `D-136-swe-20262613` 的 PR #973 CI FAIL（run 52511306775）（head 3ac92d8bc062645f731bb5c79e5ed89fad3f5a8f），PR https://github.com/wusung/oh-my-moda/pull/973
**失敗項目**：CI FAIL（run 52511306775）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d184_approval_prompt::ac14_subagent_shows_every_parameter run=52511306775 base=52510944921

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-136` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 補充：一併修 `d311_resume_id` 的不穩定測試（2026-12-29）

`d311_resume_id::resume_by_id_switches_session` 在 main 的 CI 失敗過一次（run 52514713227）。原因是測試本身：狀態列命令 `cat > status.json` 先清空再寫入，測試立即讀取，讀到空檔就得到 `Null`。修正與本 PR 的 MCP 等待同類，放在同一張 PR，另開一個 commit。

在前述「lead 判定」的步驟 2 之後、步驟 3 之前，用 Bash 執行（一行）：

```
cd /home/ubuntu/Workspace/oh-my-moda-wt/D-136-swe-20262613 && python3 -I /tmp/lead-136/fix_status_wait.py "$PWD" && git add oh-my-moda/crates/oh-my-moda-cli/tests/it/d124_support/mod.rs oh-my-moda/crates/oh-my-moda-cli/tests/it/d297_resume_name.rs oh-my-moda/crates/oh-my-moda-cli/tests/it/d311_resume_id.rs && git commit -m 'D-136: 會話切換測試等狀態列更新再檢查' && git status --short
```

須印出 `D136-STATUS OK 3`。步驟 3 除了 `d184_`，再各跑一次 `d311_`、`d297_`、`d124_`，貼 run 編號與通過數，全過後才做步驟 4。
