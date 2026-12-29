**Task ID:** D-325
**來源：** 任務分支 `D-325-swe-20262667` 的 PR #1017 CI FAIL（run 52626746597）（head 60b464441a21c5751f7d4700613aa98cf1568236），PR https://github.com/wusung/oh-my-moda/pull/1017
**失敗項目**：CI FAIL（run 52626746597）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 sa359_mcp_health::stderr_terminal_control_sequences_are_stripped_from_health_output run=52626746597 base=52612478985

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-325` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決（取代上方「建議修正點」與「分類」）

失敗的測試與本任務無關，是不穩定的測試：`sa359_mcp_health::stderr_terminal_control_sequences_…`（本任務只改輸入列與視窗大小調整）。**不要改程式、不要改測試、不要自己跑 `task_pr.py`。**

只做一件事：用 Bash 工具、`run_in_background=true` 執行一次 `bash /tmp/lead-325/run3.sh`。它會把 main 併入原分支、確認本任務的改動不變、在 GitHub 跑相關測試，通過後自動更新 PR 讓 CI 重跑。lead 已核准這個流程。

等背景工作結束再讀輸出。最後一行是 `D-325-R3 DONE` 才算完成；出現 `STOP`、`BAD` 或 `HAS FAILURES` 時，把完整輸出貼在本單並通知 lead，不要自行修正。
