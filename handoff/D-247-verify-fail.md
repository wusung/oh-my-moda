**Task ID:** D-247
**來源：** 任務分支 `D-247-swe-20262786` 的 PR #1107 CI FAIL（run 52977004970）（head b5b095028d1518e064c5a4d57639e47343438161），PR https://github.com/wusung/oh-my-moda/pull/1107
**失敗項目**：CI FAIL（run 52977004970）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 sa347_compact_interactive::compact_then_next_request_has_summary_reloads_instructions_and_screen_hides_summary run=52977004970 base=52945311910

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-247` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

**暫停：** 2026-12-31 lead：唯一失敗是不穩定測試 D-327，與本 PR 無關；已由 lead 腳本併入 main 重測並重推，不需另開修正 swe。
