**Task ID:** SA-127
**來源：** 任務分支 `SA-127-swe-20262773` 的 PR #1095 CI FAIL（run 52948639482）（head 9c1d263acd8bb2197f4d6d05d863c2b1d2829e29），PR https://github.com/wusung/oh-my-moda/pull/1095
**失敗項目**：CI FAIL（run 52948639482）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 oh_my_moda_config::settings::hook_on_failure::tests::malformed_hooks_section_is_left_to_the_parser run=52948639482 base=52945311910

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-127` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
