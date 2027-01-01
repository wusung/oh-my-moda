**Task ID:** SA-369-prA
**來源：** 任務分支 `SA-369-prA-swe-20262775` 的 PR #1143 CI FAIL（run 53014500862）（head 99a3148920ab01f3b276cf74d3342c87d0401efa），PR https://github.com/wusung/oh-my-moda/pull/1143
**失敗項目**：CI FAIL（run 53014500862）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53014500862 job=scripts-e2e

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-369-prA` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

**暫停：** 已由 swe-20262775 以 a08768bbe 修正，放行腳本 sa369a 正在更新 PR #1143；不需要另開修正 swe（lead 2027-01-01）。
