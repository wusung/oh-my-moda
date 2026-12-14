**Task ID:** QA-ACCEPTANCE-BATCH
**來源：** 任務分支 `QA-ACCEPTANCE-BATCH-swe-20261361` 的 PR #146 merge-guard FAIL（head 52f2050749b745fb19b61e5e7561c6d1b61e3c6a），PR https://github.com/wusung/oh-my-moda/pull/146
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 8 52f2050 oh-my-moda/tests/acceptance/CC-ALLTOOLS.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；52f2050 oh-my-moda/tests/acceptance/D-019.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；52f2050 oh-my-moda/tests/acceptance/SA-060-swe-ommd-regex-defect.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；52f2050 oh-my-moda/tests/acceptance/SA-060.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；52f2050 oh-my-moda/tests/accep

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open QA-ACCEPTANCE-BATCH` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #146 merge-guard FAIL（head c1d2efab31741e57d6f939bb5a6a458675983898）
**來源：** 任務分支 `QA-ACCEPTANCE-BATCH-swe-20261361` 的 PR #146 merge-guard FAIL（head c1d2efab31741e57d6f939bb5a6a458675983898），PR https://github.com/wusung/oh-my-moda/pull/146
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 8 52f2050 oh-my-moda/tests/acceptance/CC-ALLTOOLS.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；52f2050 oh-my-moda/tests/acceptance/D-019.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；52f2050 oh-my-moda/tests/acceptance/SA-060-swe-ommd-regex-defect.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；52f2050 oh-my-moda/tests/acceptance/SA-060.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；52f2050 oh-my-moda/tests/accep

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open QA-ACCEPTANCE-BATCH` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #146 merge-guard FAIL（head 13c12ae5c91387bf49d4f4852cad4bc858512623）
**來源：** 任務分支 `QA-ACCEPTANCE-BATCH-swe-20261361` 的 PR #146 merge-guard FAIL（head 13c12ae5c91387bf49d4f4852cad4bc858512623），PR https://github.com/wusung/oh-my-moda/pull/146
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 8 52f2050 oh-my-moda/tests/acceptance/CC-ALLTOOLS.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；52f2050 oh-my-moda/tests/acceptance/D-019.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；52f2050 oh-my-moda/tests/acceptance/SA-060-swe-ommd-regex-defect.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；52f2050 oh-my-moda/tests/acceptance/SA-060.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；52f2050 oh-my-moda/tests/accep

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open QA-ACCEPTANCE-BATCH` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #148 與 main 衝突（head 3a7b6fa050480c19c208a7e8018389d374fe622a）
**來源：** 推進器（pr_pump.py scan）：分支 `QA-ACCEPTANCE-BATCH-swe-20261361` 的 PR #148 與 main 衝突（head 3a7b6fa050480c19c208a7e8018389d374fe622a），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/QA-ACCEPTANCE-BATCH-swe-20261361 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/QA-ACCEPTANCE-BATCH-swe-20261361 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/QA-ACCEPTANCE-BATCH-swe-20261361 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open QA-ACCEPTANCE-BATCH` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
