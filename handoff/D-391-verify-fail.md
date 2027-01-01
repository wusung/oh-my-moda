**Task ID:** D-391
**來源：** 任務分支 `D-391-swe-20262825` 的 PR #1196 CI FAIL（run 53058197254）（head 865b20b761d656720ffdaa245dc9845c45590f8f），PR https://github.com/wusung/oh-my-moda/pull/1196
**失敗項目**：CI FAIL（run 53058197254）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d225_bash_shell::ac13_the_description_names_bash_and_never_changes run=53058197254 base=53032618945

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-391` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
