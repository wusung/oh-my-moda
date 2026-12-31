**Task ID:** D-375
**來源：** 任務分支 `D-375-swe-20262792` 的 PR #1189 CI FAIL（run 53047619935）（head 235cd804df38783277df31109cc83fbccdac0849），PR https://github.com/wusung/oh-my-moda/pull/1189
**失敗項目**：CI FAIL（run 53047619935）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 4 d263_plugin_placeholders::update_version::failed_update_keeps_version_and_files,d276_plugin_archive::failures::unwritable_registry_rolls_back,ommd::commands::purge::claude_json::tests::failed_write_keeps_original,sa344_purge_entries::a_failed_write_keeps_the_file run=53047619935 base=53

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-375` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
