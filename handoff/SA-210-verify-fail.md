**失敗項目**：分支不存在

**真實輸出**：
找不到分支 SA-21

**建議修正點**：請確認分支是否正確創建，或者任務是否已經被處理。

**分類：** 實作缺陷

## 重驗：PR #30 與 main 衝突（head 5e2eacf65606809ca739e3d6cd204be4e918d278）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-210-swe-1167` 的 PR #30 與 main 衝突（head 5e2eacf65606809ca739e3d6cd204be4e918d278），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167 merge main`（不要 rebase／force），解衝突（codemod 改檔），`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167/oh-my-moda && cargo check --workspace`，`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #30 review agent FAIL（head 5e2eacf65606809ca739e3d6cd204be4e918d278）
**來源：** 任務分支 `SA-210-swe-1167` 的 PR #30 review agent FAIL（head 5e2eacf65606809ca739e3d6cd204be4e918d278），PR https://github.com/wusung/oh-my-moda/pull/30
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-210｜實作缺陷｜修改 prompt 函式，使其忽略 session name，導致既有測試失敗（cargo test）

**建議修正點**：在原分支修正、cargo check、commit，再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #30 merge-guard FAIL（head 40dbd96f4b959c98576da7c6c822ddf36d4268c7）
**來源：** 任務分支 `SA-210-swe-1167` 的 PR #30 merge-guard FAIL（head 40dbd96f4b959c98576da7c6c822ddf36d4268c7），PR https://github.com/wusung/oh-my-moda/pull/30
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 淨刪除 4390 行（新增 3918）：oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs.backup(-2310) oh-my-moda/crates/oh-my-moda-cli/src/main.rs(-1164) oh-my-moda/crates/oh-my-moda-cli/tests/sa012_output_format.rs(-92)——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在 PR 說明寫「**大量刪除：** <理由>」
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 273 40dbd96 comprehensive_test.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-005.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-018.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-023.sh:16 tool if echo "$out" | sed -n '/^● Bash(/,/^$/p' | tail -n +2 | head -1 | grep -q '^⎿'；40dbd96 oh-my-moda/tests/accep

**建議修正點**：在原分支修正、cargo check、commit，再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #30 merge-guard FAIL（head 4195a32c0cadc74fdf5cbd71b8a37d63e2aecbf0）
**來源：** 任務分支 `SA-210-swe-1167` 的 PR #30 merge-guard FAIL（head 4195a32c0cadc74fdf5cbd71b8a37d63e2aecbf0），PR https://github.com/wusung/oh-my-moda/pull/30
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 淨刪除 859 行（新增 50）：oh-my-moda/crates/oh-my-moda-cli/src/main.rs(-857) oh-my-moda/crates/oh-my-moda-agent/src/lib.rs(-1) oh-my-moda/crates/oh-my-moda-agent/src/tool_render.rs(-1)——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在 PR 說明寫「**大量刪除：** <理由>」
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 273 40dbd96 comprehensive_test.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-005.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-018.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-023.sh:16 tool if echo "$out" | sed -n '/^● Bash(/,/^$/p' | tail -n +2 | head -1 | grep -q '^⎿'；40dbd96 oh-my-moda/tests/accep

**建議修正點**：在原分支修正、cargo check、commit，再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #30 merge-guard FAIL（head a2ad155dce2be6c5b740a05b199692c3d712f266）
**來源：** 任務分支 `SA-210-swe-1167` 的 PR #30 merge-guard FAIL（head a2ad155dce2be6c5b740a05b199692c3d712f266），PR https://github.com/wusung/oh-my-moda/pull/30
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 淨刪除 878 行（新增 52）：oh-my-moda/crates/oh-my-moda-cli/src/main.rs(-857) oh-my-moda/crates/oh-my-moda-agent/src/agent.rs(-18) oh-my-moda/crates/oh-my-moda-agent/src/lib.rs(-1)——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在 PR 說明寫「**大量刪除：** <理由>」
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 273 40dbd96 comprehensive_test.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-005.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-018.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-023.sh:16 tool if echo "$out" | sed -n '/^● Bash(/,/^$/p' | tail -n +2 | head -1 | grep -q '^⎿'；40dbd96 oh-my-moda/tests/accep

**建議修正點**：在原分支修正、cargo check、commit，再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #30 merge-guard FAIL（head abfb3bbfae536df53dc22d6519ef7efb857fda7a）
**來源：** 任務分支 `SA-210-swe-1167` 的 PR #30 merge-guard FAIL（head abfb3bbfae536df53dc22d6519ef7efb857fda7a），PR https://github.com/wusung/oh-my-moda/pull/30
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 淨刪除 880 行（新增 106）：oh-my-moda/crates/oh-my-moda-cli/src/main.rs(-859) oh-my-moda/crates/oh-my-moda-agent/src/agent.rs(-18) oh-my-moda/crates/oh-my-moda-agent/src/lib.rs(-1)——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在 PR 說明寫「**大量刪除：** <理由>」
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 273 40dbd96 comprehensive_test.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-005.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-018.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-023.sh:16 tool if echo "$out" | sed -n '/^● Bash(/,/^$/p' | tail -n +2 | head -1 | grep -q '^⎿'；40dbd96 oh-my-moda/tests/accep

**建議修正點**：在原分支修正、cargo check、commit，再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #30 merge-guard FAIL（head aed7d8059e67400bcfdb0a97ca4d657813886e63）
**來源：** 任務分支 `SA-210-swe-1167` 的 PR #30 merge-guard FAIL（head aed7d8059e67400bcfdb0a97ca4d657813886e63），PR https://github.com/wusung/oh-my-moda/pull/30
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 淨刪除 880 行（新增 106）：oh-my-moda/crates/oh-my-moda-cli/src/main.rs(-859) oh-my-moda/crates/oh-my-moda-agent/src/agent.rs(-18) oh-my-moda/crates/oh-my-moda-agent/src/lib.rs(-1)——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在 PR 說明寫「**大量刪除：** <理由>」
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 273 40dbd96 comprehensive_test.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-005.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-018.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；40dbd96 oh-my-moda/tests/acceptance/D-023.sh:16 tool if echo "$out" | sed -n '/^● Bash(/,/^$/p' | tail -n +2 | head -1 | grep -q '^⎿'；40dbd96 oh-my-moda/tests/accep

**建議修正點**：在原分支修正、cargo check、commit，再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-210` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #30 重推未修正（head aed7d8059e67400bcfdb0a97ca4d657813886e63）
**來源：** coordinator：上一位修正 swe 未產生新 commit，只改 PR 標題／說明就以同一 head 重推（task_pr.py 舊檢查放行，PR #38 已修），PR 仍停在退回狀態。另 main 編譯失敗已由 PR #39 修復。

**建議修正點**：先 `git merge main`（取得 #39 的編譯修正），依本檔上一段退回原因修正程式碼、commit 產生新 head，再以 task_pr.py open 重推；同一 head 不得重推。

**分類：** 實作缺陷
