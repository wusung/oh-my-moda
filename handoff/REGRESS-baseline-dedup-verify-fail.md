**Task ID:** REGRESS-baseline-dedup
**來源：** 任務分支 `REGRESS-baseline-dedup` 的 PR #862 merge-guard FAIL（head 74d7c443c063a2b8983c5e82aff2207b0330fe33），PR https://github.com/wusung/oh-my-moda/pull/862
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」，純設定任務寫「**純設定：** 是」
> 出版線修正分支範圍過大：改到 .github/ 或 scripts/：scripts/regress-acceptance.sh——請拆單：本分支只留讓出版線恢復的最小修正，.github/、scripts/ 與格式化另開任務走一般流程
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 74d7c44 scripts/regress-acceptance.sh:116 tool elif grep -qP "^\| $id \| (FAIL|TIMEOUT) " <<<"$prevtxt"; then :

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REGRESS-baseline-dedup` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
