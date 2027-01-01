**Task ID:** SA-420
**來源：** 任務分支 `SA-420-swe-20263003` 的 PR #1229 CI FAIL（run 53202145171）（head 3d643c43441ee3fb3428d913c55fc40478616e7b），PR https://github.com/wusung/oh-my-moda/pull/1229
**失敗項目**：CI FAIL（run 53202145171）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53202145171 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-420` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
