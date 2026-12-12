**失敗項目：** 測試失敗（新增失敗）：d018_per_key_echo_visible_before_enter, d018_echo_restored_after_session_exit
**真實輸出：**
test d018_per_key_echo_visible_before_enter ... FAILED
test d018_echo_restored_after_session_exit ... FAILED
test result: FAILED. 2 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.01s
error: test failed, to rerun pass `-p oh-my-moda-cli --test d018_input_echo`
**建議修正點：** 檢查 SA-206 所變更的代碼，導致 d018_input_echo 測試失敗，修復後重新提交。

## 重驗：PR #89 與 main 衝突（head 36ef3c8d5fb2acbe7839fd72e5e6234a53e9af4d）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-206-swe-1197` 的 PR #89 與 main 衝突（head 36ef3c8d5fb2acbe7839fd72e5e6234a53e9af4d），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-1197 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-1197 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；不在本機編譯（cargo 閘門擋 build／check／test，一律由 GitHub Actions 判定）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-1197 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-206` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #89 CI FAIL（run 49035958312）（head 7cc5b46c2f778f63bdda83aa4c280a4300596eff）
**來源：** 任務分支 `SA-206-swe-1197` 的 PR #89 CI FAIL（run 49035958312）（head 7cc5b46c2f778f63bdda83aa4c280a4300596eff），PR https://github.com/wusung/oh-my-moda/pull/89
**失敗項目**：CI FAIL（run 49035958312）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 oh_my_moda_agent::loop_::tests::test_max_iterations_env_override_and_progress_summary run=49035958312 base=49028638345

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-206` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
