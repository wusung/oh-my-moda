**Task ID:** D-396
**來源：** 任務分支 `D-396-swe-20263069` 的 PR #1235 CI FAIL（run 53244714777）（head b182efbfd53767e85129c7445609aa87fe25309c），PR https://github.com/wusung/oh-my-moda/pull/1235
**失敗項目**：CI FAIL（run 53244714777）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 5 d131_plugin_skill_command::directory_name_and_reload_still_work,ommd::session_plugins::tests::already_loaded_skill_wins_over_registry,ommd::session_plugins::tests::enabled_plugin_is_loaded_and_disabled_is_not,ommd::session_plugins::tests::missing_dir_and_missing_path_only_warn,sa348_loa

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-396` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1235 CI FAIL（run 53254295997）（head 8fd71032d2a27dd13c82172eaef26cba2af5d220）
**來源：** 任務分支 `D-396-swe-20263069` 的 PR #1235 CI FAIL（run 53254295997）（head 8fd71032d2a27dd13c82172eaef26cba2af5d220），PR https://github.com/wusung/oh-my-moda/pull/1235
**失敗項目**：CI FAIL（run 53254295997）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 sa376_mtls::endpoint_refuses_without_a_client_certificate run=53254295997 base=53188913091
> 此 head 的 CI 失敗先前與其他分支共同失敗（main 壞了）；main 已修好，但 PR 的 CI 是在壞掉的 main 上跑的：請在分支 git merge origin/main（不 rebase）後重推（pr/*：pr-open.sh；task／fix：task_pr.py open）觸發新 CI，再看是否仍失敗。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-396` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
