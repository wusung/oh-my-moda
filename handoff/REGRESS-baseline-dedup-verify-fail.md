**Task ID:** REGRESS-baseline-dedup
**來源：** 任務分支 `REGRESS-baseline-dedup` 的 PR #862 merge-guard FAIL（head 74d7c443c063a2b8983c5e82aff2207b0330fe33），PR https://github.com/wusung/oh-my-moda/pull/862
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」，純設定任務寫「**純設定：** 是」
> 出版線修正分支範圍過大：改到 .github/ 或 scripts/：scripts/regress-acceptance.sh——請拆單：本分支只留讓出版線恢復的最小修正，.github/、scripts/ 與格式化另開任務走一般流程
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 74d7c44 scripts/regress-acceptance.sh:116 tool elif grep -qP "^\| $id \| (FAIL|TIMEOUT) " <<<"$prevtxt"; then :

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REGRESS-baseline-dedup` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #862 merge-guard FAIL（head c8ce0f1d41a7141851d8fcbdeeb218e3f863773e）
**來源：** 任務分支 `REGRESS-baseline-dedup` 的 PR #862 merge-guard FAIL（head c8ce0f1d41a7141851d8fcbdeeb218e3f863773e），PR https://github.com/wusung/oh-my-moda/pull/862
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」，純設定任務寫「**純設定：** 是」
> 出版線修正分支範圍過大：改到 .github/ 或 scripts/：scripts/regress-acceptance.sh——請拆單：本分支只留讓出版線恢復的最小修正，.github/、scripts/ 與格式化另開任務走一般流程
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 74d7c44 scripts/regress-acceptance.sh:116 tool elif grep -qP "^\| $id \| (FAIL|TIMEOUT) " <<<"$prevtxt"; then :

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REGRESS-baseline-dedup` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決（2026-12-26，事實核對）

主 working tree 中 `scripts/regress-acceptance.sh` 的未提交修改（與 PR #862 分支內容重複）已還原，主 tree 工作樹乾淨（`git checkout -- scripts/regress-acceptance.sh`）。變更不會丟失：已安全保留於 PR #862 分支 `/home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-baseline-dedup`，兩筆 commit：
- `74d7c443c`：prev 報告已列失敗不重判（scripts/regress-acceptance.sh 第 116-121 行）
- `c8ce0f1d4`：將 `grep -qP` 改為 `grep -qE`，避免 bash_lint.py tool 違規（第 116 行）

主 tree 守則禁止直接 commit scripts/（僅透過 task PR / pr/* PR 合入），故未於主 tree commit。主 tree 仍有其他角色的未提交檔（docs/bootstrap/ommd-watch.md、handoff/PR-797-review.md、handoff/PR-857-review.md、handoff/PR-858-done-platform.md、handoff/PR-836-review.md），未動。

**下一步（qa）：** 確認 PR #862 分支已 push 至 origin 並 head 為 `c8ce0f1d4`（或更新），然後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REGRESS-baseline-dedup` 重推 PR，重新送 merge-guard 審查。PR 說明補「純設定：是」，僅改 regress-acceptance.sh，不碰 .github/ 與格式化。

## 重驗：PR #864 merge-guard FAIL（head 2d4e0c7d8065dcb74756f7c0fc32ad5d5eac889d）
**來源：** 任務分支 `REGRESS-baseline-dedup` 的 PR #864 merge-guard FAIL（head 2d4e0c7d8065dcb74756f7c0fc32ad5d5eac889d），PR https://github.com/wusung/oh-my-moda/pull/864
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」，純設定任務寫「**純設定：** 是」
> 出版線修正分支範圍過大：改到 .github/ 或 scripts/：scripts/regress-acceptance.sh——請拆單：本分支只留讓出版線恢復的最小修正，.github/、scripts/ 與格式化另開任務走一般流程

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REGRESS-baseline-dedup` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
