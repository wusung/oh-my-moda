**Task ID:** D-307
**來源：** 任務分支 `D-307-swe-20262684` 的 PR #1038 CI FAIL（run 52712335318）（head b9353e9c3a09976f13702779ea51717d3a4644d5），PR https://github.com/wusung/oh-my-moda/pull/1038
**失敗項目**：CI FAIL（run 52712335318）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d145_env_background::respawn_reapplies_the_current_settings run=52712335318 base=52630708421

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-307` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
