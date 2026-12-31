**Task ID:** D-366
**來源：** 任務分支 `D-366-swe-20262775` 的 PR #1127 CI FAIL（run 53002479453）（head 9b15c7147d018e6307b5565e80557c1b6976a553），PR https://github.com/wusung/oh-my-moda/pull/1127
**失敗項目**：CI FAIL（run 53002479453）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d263_plugin_placeholders::placeholders_run_before_anything_is_loaded run=53002479453 base=52991268052

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-366` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

**暫停：** lead 已直接交給原作者 swe-20262775 修正（只改測試），不另開 swe
