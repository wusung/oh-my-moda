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

## 重驗：PR #153 merge-guard FAIL（head 7f3918bcfe74a94770f4554271e369f66b5daf2a）
**來源：** 任務分支 `SA-206-swe-ommd-task-mismatch-defect-swe-20261386` 的 PR #153 merge-guard FAIL（head 7f3918bcfe74a94770f4554271e369f66b5daf2a），PR https://github.com/wusung/oh-my-moda/pull/153
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 7f3918b oh-my-moda/tests/acceptance/SA-206-swe-ommd-task-mismatch-defect.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-206-swe-ommd-task-mismatch-defect` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #153 merge-guard FAIL（head 050d4fcf27e9d5f66c6a2837799fb5e85078acee）
**來源：** 任務分支 `SA-206-swe-ommd-task-mismatch-defect-swe-20261386` 的 PR #153 merge-guard FAIL（head 050d4fcf27e9d5f66c6a2837799fb5e85078acee），PR https://github.com/wusung/oh-my-moda/pull/153
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 7f3918b oh-my-moda/tests/acceptance/SA-206-swe-ommd-task-mismatch-defect.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-206-swe-ommd-task-mismatch-defect` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #153 merge-guard FAIL（head b56e2d85ec7cd5b8b45f82e1c489c5fca0e70b29）
**來源：** 任務分支 `SA-206-swe-ommd-task-mismatch-defect-swe-20261386` 的 PR #153 merge-guard FAIL（head b56e2d85ec7cd5b8b45f82e1c489c5fca0e70b29），PR https://github.com/wusung/oh-my-moda/pull/153
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 7f3918b oh-my-moda/tests/acceptance/SA-206-swe-ommd-task-mismatch-defect.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-206-swe-ommd-task-mismatch-defect` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #165 merge-guard FAIL（head cfc227f37645cf27a1cb031b30c76992c01bb8b5）
**來源：** 任務分支 `SA-206-swe-ommd-task-mismatch-defect-swe-20261405` 的 PR #165 merge-guard FAIL（head cfc227f37645cf27a1cb031b30c76992c01bb8b5），PR https://github.com/wusung/oh-my-moda/pull/165
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-206-swe-ommd-task-mismatch-defect` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
