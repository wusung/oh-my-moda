**Task ID:** CC-ALLTOOLS
**來源：** 任務分支 `CC-ALLTOOLS-swe-20261300` 的 PR #105 merge-guard FAIL（head 62b9806e8944edfbc640c8eeccd405f6f58d225c），PR https://github.com/wusung/oh-my-moda/pull/105
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open CC-ALLTOOLS` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
