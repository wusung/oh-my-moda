**Task ID:** SA-138
**來源：** 任務分支 `SA-138-swe-20262788` 的 PR #1228 CI FAIL（run 53200702742）（head e932d93614acef93ba57a3a3400f3ae605b86366），PR https://github.com/wusung/oh-my-moda/pull/1228
**失敗項目**：CI FAIL（run 53200702742）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 2 d135_protected_paths::deeply_nested_scripts_do_not_overflow_the_stack,d201_hook_events::hooks_command_lists_supported_events run=53200702742 base=53188913091

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-138` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
