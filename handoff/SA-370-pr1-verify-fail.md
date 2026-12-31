**Task ID:** SA-370-pr1
**來源：** 任務分支 `SA-370-pr1-swe-20262788` 的 PR #1167 CI FAIL（run 53025292553）（head cb2c4d079eff962ad4fe668b90666ba8ae544b4c），PR https://github.com/wusung/oh-my-moda/pull/1167
**失敗項目**：CI FAIL（run 53025292553）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53025292553 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-370-pr1` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
