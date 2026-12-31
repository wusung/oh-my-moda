**Task ID:** SA-116
**來源：** 任務分支 `SA-116-swe-20262778` 的 PR #1100 CI FAIL（run 52958203185）（head 1b2b4f07a43d2b4b18e93b2ced266e302aa1f98d），PR https://github.com/wusung/oh-my-moda/pull/1100
**失敗項目**：CI FAIL（run 52958203185）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 ommd::interactive::status_view::tests::render_strips_terminal_control_chars run=52958203185 base=52945311910

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-116` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1108 review agent FAIL（head 6deb40e6013d20f2939c26f40312c4b855905d71）
**來源：** 任務分支 `SA-116-swe-20262790` 的 PR #1108 review agent FAIL（head 6deb40e6013d20f2939c26f40312c4b855905d71），PR https://github.com/wusung/oh-my-moda/pull/1108
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-116｜實作缺陷｜新的可保存會話以 `/goal <條件>` 作為第一個輸入，回合進行中輸入 `/status`，`Session ID` 顯示 `not saved`（閒置時顯示實際 UUID，違反 FR-097-01「不保存時為 not saved」）。原因:oh-my-moda/crates/oh-my-moda-cli/src/interactive/goal_loop.rs:82-83 的 `turn` 由 `SESSION` 取會話識別交給 `during_turn`，但 `SESSION` 啟動時為 `None`（goal_loop.rs:24），只在 `run_turn`（goal_loop.rs:70）與換會話（session_switch.rs:113）時寫入；`/goal` 走 goal_loop.rs:100-103 直接呼叫 `turn`。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-116` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
