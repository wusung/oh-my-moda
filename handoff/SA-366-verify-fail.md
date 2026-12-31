**Task ID:** SA-366
**來源：** 推進器（pr_pump.py scan）：分支 `SA-366-swe-20262757` 的 PR #1087 與 main 衝突（head 4ff149399cd4f3bbadf146ee3a9e5065b881ce14），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262757 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262757 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-366-swe-20262757 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-366` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1097 CI FAIL（run 52952467999）（head bc373ee530d48deb97e10a1667ec93bc0937e6ff）
**來源：** 任務分支 `SA-366-swe-20262771` 的 PR #1097 CI FAIL（run 52952467999）（head bc373ee530d48deb97e10a1667ec93bc0937e6ff），PR https://github.com/wusung/oh-my-moda/pull/1097
**失敗項目**：CI FAIL（run 52952467999）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 ommd::commands::auth::chatgpt::tests::labels_fall_back_to_the_subject_and_drop_control_codes run=52952467999 base=52936080510

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-366` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### Lead 指示（2026-12-31，優先於上面的建議修正點）

原因已查明：`commands/auth/chatgpt.rs` 的 `label` 用 `for_stdout`，只有 stdout 是終端時才去除控制碼；CI 沒有終端，所以測試失敗。測試的期望正確，不可修改。

修正、commit、併入 main、測試與更新 PR #1097 都寫在同一支腳本，只做這一步：

1. 用 Bash 工具（`run_in_background: true`）執行 `bash /tmp/lead-3662/ci.sh > /tmp/lead-fix2/3662e.out 2>&1`，再 `ls -l /tmp/lead-fix2/3662e.out`，回覆「已啟動」並停下。
2. 執行期間不改檔、不 commit、不自己跑測試，也不要自己執行 `task_pr.py`（腳本會更新 PR，說明也由腳本填寫）。
