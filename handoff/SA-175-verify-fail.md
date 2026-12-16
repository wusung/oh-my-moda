**失敗項目**：分支不存在

**真實輸出**：
找不到分支 SA-175-model-allowlist

**建議修正點**：請確認分支是否正確創建，或者任務是否已經被處理。

**分類：** 實作缺陷

## 重驗：PR #160 review agent FAIL（head 7c09f07072627da113c81e6a716e170832b72595）
**來源：** 任務分支 `SA-175-qa-audit` 的 PR #160 review agent FAIL（head 7c09f07072627da113c81e6a716e170832b72595），PR https://github.com/wusung/oh-my-moda/pull/160
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-175｜實作缺陷｜1) QA-SAMPLE-procedure-lead.md AC#1 要求 audit 檔最後一行必須是 `AUDIT PASS` 或 `AUDIT FAIL`；oh-my-moda/docs/qa/audit/SA-175.md 實際以「參考:platform QA 報告…」作結，`AUDIT PASS（全部 15 項 ✅）` 僅出現在第 248 行，非檔案最後一行。2) PR.diff 夾帶 5 張非 SA-175 任務的交接單異動（MAIN-SYNC-FAIL-coordinator.md、PR-157-done-platform.md、REBRAND-oh-my-jet-1-merge-platform.md、REBRAND-oh-my-jet-1-verify-fail.md、SA-213-merge-platform.md），與 merge 單申明「僅改 oh-my-moda/docs/qa/audit/SA-175.md、純文件」不符；其中 MAIN-SYNC-FAIL-coordinator.md 的 `## Reply` 決策區塊（AGENT

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-175` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #160 與 main 衝突（head 7c09f07072627da113c81e6a716e170832b72595）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-175-qa-audit` 的 PR #160 與 main 衝突（head 7c09f07072627da113c81e6a716e170832b72595），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-qa-audit 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-qa-audit merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-qa-audit commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-175` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #160 與 main 衝突（head 69a2e32a640eebca5a04b7910d4aed4e78a3e75e）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-175-qa-audit` 的 PR #160 與 main 衝突（head 69a2e32a640eebca5a04b7910d4aed4e78a3e75e），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-qa-audit 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-qa-audit merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-qa-audit commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-175` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #168 與 main 衝突（head e5886b8bb4c3998df9040aebb1f87bd1dfe784eb）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-175-audit` 的 PR #168 與 main 衝突（head e5886b8bb4c3998df9040aebb1f87bd1dfe784eb），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-audit-commit 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-audit-commit merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-audit-commit commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-175` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #168 與 main 衝突（head 6ef467d5901c65104ddb93f445b12480b4f53164）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-175-audit` 的 PR #168 與 main 衝突（head 6ef467d5901c65104ddb93f445b12480b4f53164），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-audit-commit 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-audit-commit merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-audit-commit commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-175` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #168 與 main 衝突（head 53670b03a6bfbad0e35c0a6757b76e3c4cbc0a1a）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-175-audit` 的 PR #168 與 main 衝突（head 53670b03a6bfbad0e35c0a6757b76e3c4cbc0a1a），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-audit-commit 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-audit-commit merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-audit-commit commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-175` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #173 與 main 衝突（head b4342c5e6f2b179157562b3075458eea7c88be25）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-175-qa-20261215` 的 PR #173 與 main 衝突（head b4342c5e6f2b179157562b3075458eea7c88be25），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-qa-20261215 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-qa-20261215 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-qa-20261215 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-175` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #168 與 main 衝突（head bc93c336da717c22b81e84d66da7e88b96a3c02f）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-175-audit` 的 PR #168 與 main 衝突（head bc93c336da717c22b81e84d66da7e88b96a3c02f），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-audit 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-audit merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-175-audit commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-175` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
