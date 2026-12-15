**Task ID:** SA-060-swe-ommd-regex-defect
**來源：** 任務分支 `SA-060-swe-ommd-regex-defect-qa` 的 PR #185 merge-guard FAIL（head 195640adb9a2022304d7eed546e1aca437d6eb34），PR https://github.com/wusung/oh-my-moda/pull/185
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 195640a oh-my-moda/tests/acceptance/SA-060-swe-ommd-regex-defect.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-060-swe-ommd-regex-defect` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #187 merge-guard FAIL（head 4007039754bd0ab17c91be05dcbabdd29d35564b）
**來源：** 任務分支 `SA-060-swe-ommd-regex-defect-qa` 的 PR #187 merge-guard FAIL（head 4007039754bd0ab17c91be05dcbabdd29d35564b），PR https://github.com/wusung/oh-my-moda/pull/187
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/PR-163-done-platform.md handoff/RELEASE-PLAN-v0.7.0-pm.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-060-swe-ommd-regex-defect` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #187 review agent FAIL（head 9117e6ec433c898841ceecff30baf85d0b4ec4a1）
**來源：** 任務分支 `SA-060-swe-ommd-regex-defect-qa` 的 PR #187 review agent FAIL（head 9117e6ec433c898841ceecff30baf85d0b4ec4a1），PR https://github.com/wusung/oh-my-moda/pull/187
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-060-swe-ommd-regex-defect｜實作缺陷｜PR head 中 oh-my-moda/docs/acceptance/SA-060-swe-ommd-regex-defect.md 合併衝突標記殘留未清除:第 13 行為 `<<<<<<< HEAD`（無對應 `=======`／`>>>>>>>`），顯示 merge main 解決 PR #187 與 main 衝突後未乾淨即 commit；須回 SA-060-swe-ommd-regex-defect-qa 分支，徹底清除衝突標記並重新解決，再重推。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-060-swe-ommd-regex-defect` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
