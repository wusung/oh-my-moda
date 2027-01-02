**Task ID:** SA-145
**來源：** 任務分支 `SA-145-swe-20262984` 的 PR #1215 CI FAIL（run 53141072952）（head ac89868d415479fd64169255421fc07bd4a0127f），PR https://github.com/wusung/oh-my-moda/pull/1215
**失敗項目**：CI FAIL（run 53141072952）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 sa348_validate_hooks::sa348_secret_is_never_printed run=53141072952 base=53096499553

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-145` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
