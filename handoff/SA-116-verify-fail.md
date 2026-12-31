**Task ID:** SA-116
**來源：** 任務分支 `SA-116-swe-20262778` 的 PR #1100 CI FAIL（run 52958203185）（head 1b2b4f07a43d2b4b18e93b2ced266e302aa1f98d），PR https://github.com/wusung/oh-my-moda/pull/1100
**失敗項目**：CI FAIL（run 52958203185）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 ommd::interactive::status_view::tests::render_strips_terminal_control_chars run=52958203185 base=52945311910

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-116` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
