**Task ID:** D-133
**來源：** 任務分支 `D-133-swe-20262603` 的 PR #970 CI FAIL（run 52477977679）（head 3d5a8b23210b216f6ff315a98d6d2d6b26b7c10a），PR https://github.com/wusung/oh-my-moda/pull/970
**失敗項目**：CI FAIL（run 52477977679）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 9 d044_project_rules::custom_settings_rules_reach_classifier_untrusted,d044_project_rules::project_settings_does_not_leak_auto_mode_rules_trusted,d044_project_rules::project_settings_does_not_leak_auto_mode_rules_untrusted,d044_project_rules::user_settings_rules_reach_classifier_untrusted

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-133` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
