**Task ID:** D-150
**來源：** 任務分支 `D-150-swe-20262275` 的 PR #663 merge-guard FAIL（head 656466b34988e559d9429532e9655dc2c94797d4），PR https://github.com/wusung/oh-my-moda/pull/663
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 淨刪除 697 行（新增 305）：oh-my-moda/crates/oh-my-moda-cli/tests/sa201_paste_collapse.rs(-91) oh-my-moda/crates/oh-my-moda-cli/tests/d018_input_echo.rs(-84) oh-my-moda/crates/oh-my-moda-cli/tests/d023_interactive_tool_rendering.rs(-63)——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在 PR 說明寫「**大量刪除：** <理由>」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-150` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #663 與 main 衝突（head 656466b34988e559d9429532e9655dc2c94797d4）
**來源：** 推進器（pr_pump.py scan）：分支 `D-150-swe-20262275` 的 PR #663 與 main 衝突（head 656466b34988e559d9429532e9655dc2c94797d4），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-150-swe-20262275 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-150-swe-20262275 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-150-swe-20262275 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-150` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1148 與 main 衝突（head 23c8ff485e2fbd10ce599b7d7934307826dce368）
**來源：** 推進器（pr_pump.py scan）：分支 `D-150-swe-20262775` 的 PR #1148 與 main 衝突（head 23c8ff485e2fbd10ce599b7d7934307826dce368），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-150-swe-20262775 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-150-swe-20262775 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-150-swe-20262775 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-150` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
