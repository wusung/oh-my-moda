**Task ID:** D-090
**來源：** 任務分支 `D-090-swe-20262744` 的 PR #1070 CI FAIL（run 52900292982）（head 6d8a93b73a39cac9b8f208787debd77a25cdd2cf），PR https://github.com/wusung/oh-my-moda/pull/1070
**失敗項目**：CI FAIL（run 52900292982）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 2 d215_tool_style::results_sent_to_the_model_are_unchanged,sa346_updated_output::sa346_file_and_search_tools_use_the_new_values run=52900292982 base=52894995468

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-090` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
