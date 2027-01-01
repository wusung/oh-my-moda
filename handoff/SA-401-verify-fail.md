**Task ID:** SA-401
**來源：** 任務分支 `SA-401-swe-20262909` 的 PR #1212 CI FAIL（run 53102243159）（head 66d1b17019edb5da7223a67cdee084d9e7bc715b），PR https://github.com/wusung/oh-my-moda/pull/1212
**失敗項目**：CI FAIL（run 53102243159）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53102243159 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-401` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
