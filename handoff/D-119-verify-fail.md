**Task ID:** D-119
**來源：** 任務分支 `D-119-swe-20262578` 的 PR #956 CI FAIL（run 52430110175）（head 2cb66f83b9253601b5fbdc8ad86127cb655714f9），PR https://github.com/wusung/oh-my-moda/pull/956
**失敗項目**：CI FAIL（run 52430110175）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 2 d044_project_rules::custom_settings_does_not_leak_auto_mode_rules_untrusted,d044_project_rules::user_settings_does_not_leak_auto_mode_rules_untrusted run=52430110175 base=52412022030

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-119` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
