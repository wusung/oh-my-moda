**Task ID:** D-241
**來源：** 任務分支 `D-241-swe-20262784` 的 PR #1104 CI FAIL（run 52968524904）（head 8d31d90652da0a469c6bac055b1091e6c5850e89），PR https://github.com/wusung/oh-my-moda/pull/1104
**失敗項目**：CI FAIL（run 52968524904）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 oh_my_moda_agent::cli_session_store::tests::load_existing_marks_used run=52968524904 base=52945311910

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-241` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
