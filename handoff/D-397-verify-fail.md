**Task ID:** D-397
**來源：** 任務分支 `D-397-swe-20262906` 的 PR #1214 CI FAIL（run 53122236996）（head 3fefa62c15c08043215a647b1290886f6e49ce23），PR https://github.com/wusung/oh-my-moda/pull/1214
**失敗項目**：CI FAIL（run 53122236996）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53122236996 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-397` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1214 CI FAIL（run 53139849876）（head c596b9d76ad098f54c4b808d786fdc4ba0302def）
**來源：** 任務分支 `D-397-swe-20262906` 的 PR #1214 CI FAIL（run 53139849876）（head c596b9d76ad098f54c4b808d786fdc4ba0302def），PR https://github.com/wusung/oh-my-moda/pull/1214
**失敗項目**：CI FAIL（run 53139849876）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 2 d397_attach_mode::attach_record_overrides_cli_flag,d397_attach_mode::unrecognised_record_mode_is_not_adopted run=53139849876 base=53096499553

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-397` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1214 review agent FAIL（head d10a267d70fb430159f449005be80c1f163623e9）
**來源：** 任務分支 `D-397-swe-20262906` 的 PR #1214 review agent FAIL（head d10a267d70fb430159f449005be80c1f163623e9），PR https://github.com/wusung/oh-my-moda/pull/1214
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-397｜實作缺陷｜interactive_loop 啟動仍寫入偵錯暫存檔:oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs:60-63 建立 /tmp/d397_debug_interactive.log 並寫入 args.permission_mode，每次進入互動模式都會重現（輸入:任意互動模式啟動；結果:/tmp 產生 D-397 偵錯檔殘留），違反驗收條件「無 D397-DEBUG / debug_log 殘留」，亦與 PR 說明「interactive.rs:移除 D-397 除錯輸出」矛盾。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-397` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1214 CI FAIL（run 53167174907）（head d3ce59685010f43d092c9803bebf4f43a6c4d87b）
**來源：** 任務分支 `D-397-swe-20262906` 的 PR #1214 CI FAIL（run 53167174907）（head d3ce59685010f43d092c9803bebf4f43a6c4d87b），PR https://github.com/wusung/oh-my-moda/pull/1214
**失敗項目**：CI FAIL（run 53167174907）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 7 d181_terminal_text::background_log_is_filtered_only_on_a_terminal,d248_background_worktree::l4_attached_session_can_leave,d248_background_worktree::l4_commits_from_before_a_respawn_are_not_discarded,d248_background_worktree::l4_respawned_session_can_leave,d248_background_worktree::l4_re

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-397` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1214 與 main 衝突（head aea0ec1ff38df4aacd29710dae3c84bb77f6aff0）
**來源：** 推進器（pr_pump.py scan）：分支 `D-397-swe-20262906` 的 PR #1214 與 main 衝突（head aea0ec1ff38df4aacd29710dae3c84bb77f6aff0），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-397-swe-20262906 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-397-swe-20262906 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-397-swe-20262906 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-397` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
