**Task ID:** D-275
**暫停：** 修正已由 swe-20262788 完成（commit 2c28be5e2），放行腳本測試中；不需要再開 swe。
**來源：** 任務分支 `D-275-swe-20262719` 的 PR #1116 CI FAIL（run 52989337774）（head af9e22900cedfdf290c066ad80483c6b3330fa5c），PR https://github.com/wusung/oh-my-moda/pull/1116
**失敗項目**：CI FAIL（run 52989337774）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 2 d249_exit_worktree::l1_merged_commits_are_not_changes,d249_exit_worktree::l1_undetermined_counts_as_changes run=52989337774 base=52945311910

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-275` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
