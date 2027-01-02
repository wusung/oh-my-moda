**Task ID:** SA-444
**來源：** 任務分支 `SA-444-swe-20262796` 的 PR #1217 merge-guard FAIL（head f0578ca7fce2ec51f84ca6359b5066153cf7f46d），PR https://github.com/wusung/oh-my-moda/pull/1217
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/ACC-IMPACT-20270101-rel-triage.md handoff/ACCEPT-deployed-unjudged-20270101-qa.md handoff/CALLSITES-inflight-lead.md handoff/CC-PROBE-20270101-sa.md handoff/CC-probe-batch-sa.md——請 git checkout <merge-base> -- handoff/ 還原後重推
> crates/ 淨刪除 6280 行（新增 1739）：oh-my-moda/crates/oh-my-moda-config/data/provider-catalog/approved.json(-336) oh-my-moda/crates/oh-my-moda-cli/tests/it/sa415_param_rules.rs(-289) oh-my-moda/crates/oh-my-moda-config/data/provider-catalog/catalog.jsonl(-286)——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在 PR 說明寫「**大量刪除：** <理由>」

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-444` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1217 與 main 衝突（head 9902b8ef0f4c735cfa564329eeed52ed5319cdc0）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-444-swe-20262796` 的 PR #1217 與 main 衝突（head 9902b8ef0f4c735cfa564329eeed52ed5319cdc0），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-444` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1217 review agent FAIL（head 6b88f3f2fa44891634b2c4d24cd029262d720ce0）
**來源：** 任務分支 `SA-444-swe-20262796` 的 PR #1217 review agent FAIL（head 6b88f3f2fa44891634b2c4d24cd029262d720ce0），PR https://github.com/wusung/oh-my-moda/pull/1217
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-444｜實作缺陷｜oh-my-moda/crates/oh-my-moda-hooks/src/hook.rs:265-267:移除 D-405 安全行為 `withhold_approval()`，帶 `condition` 的 PreToolUse hook 現在能核准工具呼叫（原擋下），與 SA-444 無關，安全退化。
> SA-444｜實作缺陷｜oh-my-moda/crates/oh-my-moda-agent/src/tool/bash.rs:80-142、187-191:回復 D-391（PR #1196），前景預設逾時 120s→30s、忽略 per-call `timeout` 引數、移除 `BASH_DEFAULT_TIMEOUT_MS`/`BASH_MAX_TIMEOUT_MS`，與 SA-444 無關，現有行為退化。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-444` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1217 merge-guard FAIL（head f545f76afef91cbe6aae75e24ace37365e26b527）
**來源：** 任務分支 `SA-444-swe-20262796` 的 PR #1217 merge-guard FAIL（head f545f76afef91cbe6aae75e24ace37365e26b527），PR https://github.com/wusung/oh-my-moda/pull/1217
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/PR-1214-review.md handoff/SA-122-lead.md handoff/SA-361-merge-platform.md handoff/SA-444-merge-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 3 5d74000 docs/architecture/SANDBOX-RENAME/proto/extra.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；5d74000 docs/architecture/SANDBOX-RENAME/proto/pin.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；5d74000 docs/architecture/SANDBOX-RENAME/proto/socket.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-444` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1217 merge-guard FAIL（head fe6799df6c62b8f7290483939cd75248b35d4869）
**來源：** 任務分支 `SA-444-swe-20262796` 的 PR #1217 merge-guard FAIL（head fe6799df6c62b8f7290483939cd75248b35d4869），PR https://github.com/wusung/oh-my-moda/pull/1217
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 3 5d74000 docs/architecture/SANDBOX-RENAME/proto/extra.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；5d74000 docs/architecture/SANDBOX-RENAME/proto/pin.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；5d74000 docs/architecture/SANDBOX-RENAME/proto/socket.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-444` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1224 與 main 衝突（head b1336944d4fe0dd832b3317276e5206aa521bec7）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-444-swe-20262796` 的 PR #1224 與 main 衝突（head b1336944d4fe0dd832b3317276e5206aa521bec7），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-444` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
