**Task ID:** D-272
**來源：** 任務分支 `D-272-swe-20262664` 的 PR #1016 CI FAIL（run 52626360546）（head 5f99808b9d556defb4d796501563514786c2f536），PR https://github.com/wusung/oh-my-moda/pull/1016
**失敗項目**：CI FAIL（run 52626360546）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 sa347_compact_interactive::compact_then_next_request_has_summary_reloads_instructions_and_screen_hides_summary run=52626360546 base=52612478985

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-272` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決（取代上方「建議修正點」與「分類」）

失敗的測試與本任務無關，是不穩定的測試：`sa347_compact_interactive::compact_then_next_request_…`（本任務只改 macOS 唯讀命令清單）。**不要改程式、不要改測試、不要自己跑 `task_pr.py`。**

只做一件事：用 Bash 工具、`run_in_background=true` 執行一次 `bash /tmp/lead-272/run3.sh`。它會把 main 併入原分支、確認本任務的改動不變、在 GitHub 跑相關測試，通過後自動更新 PR 讓 CI 重跑。lead 已核准這個流程。

等背景工作結束再讀輸出。最後一行是 `D-272-R3 DONE` 才算完成；出現 `STOP`、`BAD` 或 `HAS FAILURES` 時，把完整輸出貼在本單並通知 lead，不要自行修正。
