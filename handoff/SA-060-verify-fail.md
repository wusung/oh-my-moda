**Task ID:** SA-060
**來源：** 任務分支 `SA-060-qa-acceptance-sh` 的 PR #177 merge-guard FAIL（head eca4648e82cc2fa74068edb5170fafc500896114），PR https://github.com/wusung/oh-my-moda/pull/177
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 eca4648 oh-my-moda/tests/acceptance/SA-060.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-060` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
