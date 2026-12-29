**Task ID:** SA-030
**來源：** 任務分支 `SA-030-swe-20262644` 的 PR #998 CI FAIL（run 52582928335）（head 2f68240c833ed6760dbda8fc8f508edf3c13bfee），PR https://github.com/wusung/oh-my-moda/pull/998
**失敗項目**：CI FAIL（run 52582928335）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d198_queue_edges::shrinking_below_the_threshold_keeps_everything run=52582928335 base=52538213710

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-030` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
