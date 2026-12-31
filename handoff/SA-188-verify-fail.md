**Task ID:** SA-188
**來源：** 任務分支 `SA-188-swe-20262762` 的 PR #1091 CI FAIL（run 52942141705）（head 6146ad44c00d36722d72864f7706e00795c935aa），PR https://github.com/wusung/oh-my-moda/pull/1091
**失敗項目**：CI FAIL（run 52942141705）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 3 d084_subagent_tools::unset_or_empty_tools_keep_every_tool,sa017_tools::l8_no_flags_interactive_tool_list_unchanged,sa017_tools::l8_no_flags_print_tool_list_unchanged run=52942141705 base=52936080510

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-188` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
