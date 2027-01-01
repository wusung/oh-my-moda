**Task ID:** D-392
**來源：** 任務分支 `D-392-swe-20262830` 的 PR #1198 CI FAIL（run 53063841260）（head 18c69439b11ba280a2ac1c50721bb41d8984472a），PR https://github.com/wusung/oh-my-moda/pull/1198
**失敗項目**：CI FAIL（run 53063841260）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 sa321_symlink_rules::c5_search_results_skip_links_to_denied_files run=53063841260 base=53032618945

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-392` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
