**Task ID:** D-154
**來源：** 任務分支 `D-154-swe-20262760` 的 PR #1086 CI FAIL（run 52933413472）（head 05b8c2fd61dc604f7f239e838936d65d176df71e），PR https://github.com/wusung/oh-my-moda/pull/1086
**失敗項目**：CI FAIL（run 52933413472）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d179_broken_settings_mcp::ac12_ac17_all_modes_then_repaired run=52933413472 base=52905410354

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-154` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
