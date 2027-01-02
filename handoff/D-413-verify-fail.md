**Task ID:** D-413
**來源：** 推進器（pr_pump.py scan）：分支 `D-413-swe-20262796` 的 PR #1166 與 main 衝突（head 6b807f599a69e537a39c207cb6de48d66261a04d），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-413` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1166 merge-guard FAIL（head 092c6c718cc2058f1bdf787aa65c5a4fa56714d4）
**來源：** 任務分支 `D-413-swe-20262796` 的 PR #1166 merge-guard FAIL（head 092c6c718cc2058f1bdf787aa65c5a4fa56714d4），PR https://github.com/wusung/oh-my-moda/pull/1166
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 淨刪除 413 行（新增 387）：oh-my-moda/crates/oh-my-moda-agent/src/skills.rs(-182) oh-my-moda/crates/oh-my-moda-agent/src/skills/tests.rs(-121) oh-my-moda/crates/oh-my-moda-agent/src/slash_commands/top_level_skill.rs(-37)——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在 PR 說明寫「**大量刪除：** <理由>」

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-413` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1166 CI FAIL（run 53060076011）（head ab2d206cab518caa1a59b5108ac81b18efb23997）
**來源：** 任務分支 `D-413-swe-20262796` 的 PR #1166 CI FAIL（run 53060076011）（head ab2d206cab518caa1a59b5108ac81b18efb23997），PR https://github.com/wusung/oh-my-moda/pull/1166
**失敗項目**：CI FAIL（run 53060076011）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53060076011 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-413` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1166 與 main 衝突（head 59b5d9f91e45291c095adc6c47fa55e28f9a9401）
**來源：** 推進器（pr_pump.py scan）：分支 `D-413-swe-20262796` 的 PR #1166 與 main 衝突（head 59b5d9f91e45291c095adc6c47fa55e28f9a9401），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-413` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1166 與 main 衝突（head e860dff432bd5fac2eb916be8d3e1388b1b6c5ea）
**來源：** 推進器（pr_pump.py scan）：分支 `D-413-swe-20262796` 的 PR #1166 與 main 衝突（head e860dff432bd5fac2eb916be8d3e1388b1b6c5ea），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-413` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

**lead 指示（2027-01-02，head 8565908320 的修正）：** CI 只剩 lint「受管呼叫的位置」失敗：把新增的呼叫入口寫進 `scripts/callsites.json`（照 `callsite_lint` 的輸出），併 main 後重推。不改其他東西。

## 重驗：PR #1166 與 main 衝突（head 65e2dc92e1036ff651eda0df765966cf5e439404）
**來源：** 推進器（pr_pump.py scan）：分支 `D-413-swe-20262796` 的 PR #1166 與 main 衝突（head 65e2dc92e1036ff651eda0df765966cf5e439404），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-413-swe-20262796 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-413` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
