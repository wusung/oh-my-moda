**Task ID:** SA-206-swe-ommd-task-mismatch-defect
**來源：** 任務分支 `SA-206-swe-ommd-task-mismatch-defect-swe-20261277` 的 PR #91 merge-guard FAIL（head fe7a9c8eb3796c32fd1f37f0fa46b573cb947b3e），PR https://github.com/wusung/oh-my-moda/pull/91
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 fe7a9c8 scripts/swe-ommd-start.sh:40 tool printf 'session=%s\ncwd=%s\nperm=%s\nbin=%s\ntask=%s\n' "$SID" "$cwd" "$PERM" "$

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-206-swe-ommd-task-mismatch-defect` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #100 merge-guard FAIL（head ff4b7d5cc660783e81da197d4e39b84f97ec3e08）
**來源：** 任務分支 `SA-206-swe-ommd-task-mismatch-defect-swe-20261291` 的 PR #100 merge-guard FAIL（head ff4b7d5cc660783e81da197d4e39b84f97ec3e08），PR https://github.com/wusung/oh-my-moda/pull/100
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-206-swe-ommd-task-mismatch-defect` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
