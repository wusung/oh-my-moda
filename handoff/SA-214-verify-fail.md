**Task ID:** SA-214
**來源：** 任務分支 `SA-214-swe-20261310` 的 PR #114 review agent FAIL（head 75222d8b4859e34a982064b7514bb37a51adbbcb），PR https://github.com/wusung/oh-my-moda/pull/114
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-214｜實作缺陷｜crates/oh-my-moda-hooks/src/hook/tests.rs 仍呼叫舊簽名的 `run_pre_tool_use`（4 引數）與 `run_stop`（2 引數）；PR 為 FR-197-06 將兩函式新增 `scratchpad_dir` 參數，唯未同步更新該測試檔呼叫點 → `cargo test` 編譯失敗，CI build/test 不通過。
> SA-214｜實作缺陷｜crates/oh-my-moda-agent/src/scratchpad/tests.rs `scratchpad_slug_replaces_non_alphanumeric` 以 `/tmp/my project-1.0` 期待 `-my-project-1-0`，但 slugify 依規格「所有非 [A-Za-z0-9] → `-`」會產出 `-tmp-my-project--1-0` → 斷言錯誤，執行時期測試失敗。
> SA-214｜需求待釐清｜scratchpad 停用（enabled=false）時，`Agent::run` 仍呼叫 `loop_.set_scratchpad_dir(空路徑)`，PreToolUse／Stop  stdin 會帶入 `scratchpad_dir=""`，違反 FR-197-08「停用時 hooks 不帶該欄位」。
> SA-214｜需求待釐清｜Windows 路徑（`%TEMP%\ommd\<hash16>\<session-id>\scratchpad\`、AC-197-10）在 `Scratchpad::new` 中未實作，僅 Linux 路徑分支；AC-197-10 規定無 Windows CI 時須附實作報告，本 PR 未附。

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

## Reply（PM 釐清，2026-12-14 08:42）

**釐清完成：** 2026-12-14 08:42 PM —— dev 要做：
1. crates/oh-my-moda-hooks/src/hook/tests.rs：同步更新 run_pre_tool_use 與 run_stop 的呼叫點，加上新增的 scratchpad_dir 參數（FR-197-06），使 cargo test 編譯通過（實作缺陷，非需求變更）。
2. crates/oh-my-moda-agent/src/scratchpad/tests.rs：修正 slugify 斷言期望值，依規格「所有非 [A-Za-z0-9] → `-`」應為 `-tmp-my-project--1-0`（實作缺陷，測試期望值錯誤）。
3. Agent::run：當 scratchpad 停用（enabled=false）時，不呼叫 loop_.set_scratchpad_dir(空路徑)，使 PreToolUse／Stop hook stdin 不帶 scratchpad_dir 欄位（依 FR-197-08「hooks 不帶該欄位」），而非帶入 scratchpad_dir=""。
4. Scratchpad::new：補 Windows 路徑分支（%TEMP%\ommd\<hash16>\<session-id>\scratchpad\）；因無 Windows CI，依 AC-197-10 附實作報告 + 路徑單元測試（hash 穩定性、分隔符）。
dev 不做：無。
REQ：docs/requirements/sa/REQ-197-scratchpad.md（無修訂，FR-197-08 / AC-197-10 已足夠明確）。

## 重驗：PR #114 review agent FAIL（head 1d1a0c8e52c9690b6eb2bdbf4c2dd29ae63a480a）
**來源：** 任務分支 `SA-214-swe-20261310` 的 PR #114 review agent FAIL（head 1d1a0c8e52c9690b6eb2bdbf4c2dd29ae63a480a），PR https://github.com/wusung/oh-my-moda/pull/114
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-214｜實作缺陷｜`crates/oh-my-moda-agent/src/loop_.rs`:`permission_gate` 新增 `matches!(rule, RuleDecision::Deny(_))`，但 `RuleDecision` 未實作 `Copy`（derives 僅 Debug/Clone/PartialEq/Eq），`matches!` 會 move `rule`，緊接著 `decide(..., &rule, ...)` 借用已移動的值 → rustc E0382，`cargo build`/`cargo test` 無法編譯；應改為 `matches!(&rule, RuleDecision::Deny(_))`。
> SA-214｜實作缺陷｜`crates/oh-my-moda-agent/src/scratchpad/tests.rs`:`scratchpad_slug_replaces_non_alphanumeric` 輸入 `/tmp/my project-1.0`，依規格「所有非 [A-Za-z0-9] → `-`」正確輸出為 `-tmp-my-project-1-0`，斷言期待 `-tmp-my-project--1-0` 多了一個 `-`，`cargo test` 會於此斷言失敗。

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #114 review agent FAIL（head 5613c1196487228019244793573326311669122d）
**來源：** 任務分支 `SA-214-swe-20261310` 的 PR #114 review agent FAIL（head 5613c1196487228019244793573326311669122d），PR https://github.com/wusung/oh-my-moda/pull/114
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-214｜實作缺陷｜AC-197-10 實作報告重複新增於兩處（repo 根目錄 docs/qa/SA-214-windows-scratchpad.md 與 oh-my-moda/docs/qa/SA-214-windows-scratchpad.md），內容事實近似但標題不同；PR 說明僅宣告一個新增檔案，與該輪「教訓」（PR 說明列的新增檔案必須與 commit 實際內容一致）相衝突，亦與 SA 系列 QA 報告集中於 oh-my-moda/docs/qa/、根目錄 docs/qa/ 僅收 T-* 協調檔的庫慣例不符。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #114 與 main 衝突（head 5613c1196487228019244793573326311669122d）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-214-swe-20261310` 的 PR #114 與 main 衝突（head 5613c1196487228019244793573326311669122d），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-swe-20261310 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-swe-20261310 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-swe-20261310 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #172 merge-guard FAIL（head ca8a17d31932e2507aac49b79a7dd5d9c3d8da85）
**來源：** 任務分支 `SA-214-swe-20261422` 的 PR #172 merge-guard FAIL（head ca8a17d31932e2507aac49b79a7dd5d9c3d8da85），PR https://github.com/wusung/oh-my-moda/pull/172
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 2 ca8a17d oh-my-moda/tests/acceptance/CC-ALLTOOLS.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；ca8a17d oh-my-moda/tests/acceptance/SA-214.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #176 與 main 衝突（head fee6086f532185a73814ab399210329d11d300ec）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-214-swe-20261422` 的 PR #176 與 main 衝突（head fee6086f532185a73814ab399210329d11d300ec），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/coordinator-cleanup-20261215 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/coordinator-cleanup-20261215 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/coordinator-cleanup-20261215 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #176 與 main 衝突（head 4a631609cfa3f93832284bf49aaa598dc26c7649）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-214-swe-20261422` 的 PR #176 與 main 衝突（head 4a631609cfa3f93832284bf49aaa598dc26c7649），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/coordinator-cleanup-20261215 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/coordinator-cleanup-20261215 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/coordinator-cleanup-20261215 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #176 與 main 衝突（head c62c32db3dbf30e0cba857b8c5d75eab4dc1285c）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-214-swe-20261422` 的 PR #176 與 main 衝突（head c62c32db3dbf30e0cba857b8c5d75eab4dc1285c），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/coordinator-cleanup-20261215 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/coordinator-cleanup-20261215 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/coordinator-cleanup-20261215 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #179 merge-guard FAIL（head a3824d4a8ce0b7b3682d5e0ed70271251ffe3e4d）
**來源：** 任務分支 `SA-214-qa-materials-20261215` 的 PR #179 merge-guard FAIL（head a3824d4a8ce0b7b3682d5e0ed70271251ffe3e4d），PR https://github.com/wusung/oh-my-moda/pull/179
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 2 a3824d4 oh-my-moda/tests/acceptance/CC-ALLTOOLS.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）；a3824d4 oh-my-moda/tests/acceptance/SA-214.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #180 merge-guard FAIL（head 4135477ec0867e7b4990a6fccdfe83cf8c389a92）
**來源：** 任務分支 `SA-214-qa-acceptance` 的 PR #180 merge-guard FAIL（head 4135477ec0867e7b4990a6fccdfe83cf8c389a92），PR https://github.com/wusung/oh-my-moda/pull/180
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 4135477 oh-my-moda/tests/acceptance/SA-214.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #181 merge-guard FAIL（head aa579a9cf4616fc958b35b5103d1ef159998febd）
**來源：** 任務分支 `SA-214-qa-acceptance` 的 PR #181 merge-guard FAIL（head aa579a9cf4616fc958b35b5103d1ef159998febd），PR https://github.com/wusung/oh-my-moda/pull/181
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/SA-214-merge-platform.md handoff/SA-214-round-limit-lead.md handoff/SA-214-swe-20261431.md handoff/SA-214-verify-fail.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #181 merge-guard FAIL（head 87ac908b013a60ae200f91c20b202a1e545cc4d4）
**來源：** 任務分支 `SA-214-qa-acceptance` 的 PR #181 merge-guard FAIL（head 87ac908b013a60ae200f91c20b202a1e545cc4d4），PR https://github.com/wusung/oh-my-moda/pull/181
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/SA-011-merge-platform.md handoff/SA-214-verify-fail.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #181 merge-guard FAIL（head a7cd5838b6315576aba41a801c1316177aae3c8b）
**來源：** 任務分支 `SA-214-qa-acceptance` 的 PR #181 merge-guard FAIL（head a7cd5838b6315576aba41a801c1316177aae3c8b），PR https://github.com/wusung/oh-my-moda/pull/181
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/SA-011-merge-platform.md handoff/SA-214-verify-fail.md——請 git checkout <merge-base> -- handoff/ 還原後重推
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 a7cd583 oh-my-moda/tests/acceptance/SA-214.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #183 merge-guard FAIL（head 0e43065bea2319f82a00887462fde7fca3515f0f）
**來源：** 任務分支 `SA-214-qa-acceptance` 的 PR #183 merge-guard FAIL（head 0e43065bea2319f82a00887462fde7fca3515f0f），PR https://github.com/wusung/oh-my-moda/pull/183
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/SA-011-merge-platform.md handoff/SA-214-verify-fail.md——請 git checkout <merge-base> -- handoff/ 還原後重推
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 0e43065 oh-my-moda/tests/acceptance/SA-214.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #184 merge-guard FAIL（head 81df516a76676444836f3c18ff2f779362dd9267）
**來源：** 任務分支 `SA-214-qa-acceptance` 的 PR #184 merge-guard FAIL（head 81df516a76676444836f3c18ff2f779362dd9267），PR https://github.com/wusung/oh-my-moda/pull/184
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/SA-011-merge-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #184 review agent FAIL（head 99d47d0a32706aafe13b292a11db88a839ddb634）
**來源：** 任務分支 `SA-214-qa-acceptance` 的 PR #184 review agent FAIL（head 99d47d0a32706aafe13b292a11db88a839ddb634），PR https://github.com/wusung/oh-my-moda/pull/184
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-214｜實作缺陷｜合併單明文「task PR 不得改 handoff/」，惟本 PR 異動 14 個 handoff/ 檔案，其中竄改他人任務交接單（CC-ALLTOOLS-merge-platform.md 由 PR #170 內容替換為 #174；SA-011-merge-platform.md 由 #175 替換為 #182；MAIN-SYNC-FAIL-coordinator.md 改同步紀錄；新增 PR-174-review.md、PR-175-review.md、SA-011-swe-20261432/35/37/39.md、SA-011-verify-fail.md、TASKPR-SA-011-pm-accept-pr-fail-triage.md），與驗收條件「handoff/、docs/bootstrap/ommd-watch.md:還原至 main 合流點」矛盾；PR 頭訊息謊稱「還原 handoff/ 至 main 合流點」與 diff 不符；docs/bootstrap/ommd-watch.md 新增 22 行與 SA-214 無關的重複 triage 

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #184 merge-guard FAIL（head d8aa6587639678904a50974148cdadd9470a9795）
**來源：** 任務分支 `SA-214-qa-acceptance` 的 PR #184 merge-guard FAIL（head d8aa6587639678904a50974148cdadd9470a9795），PR https://github.com/wusung/oh-my-moda/pull/184
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/RELEASE-PLAN-v0.7.0-pm.md handoff/SA-011-merge-platform.md handoff/SA-214-merge-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推
> 新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：BASH-LINT FAIL 1 d8aa658 oh-my-moda/tests/acceptance/SA-214.sh:1 new-file 新增 .sh 檔（新腳本請寫 Python：scripts/py/）

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #184 merge-guard FAIL（head 308fc2d97e786dd36f972ca176da1cb1e25bc40e）
**來源：** 任務分支 `SA-214-qa-acceptance` 的 PR #184 merge-guard FAIL（head 308fc2d97e786dd36f972ca176da1cb1e25bc40e），PR https://github.com/wusung/oh-my-moda/pull/184
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/LEAD-dispatch-20261215-lead.md handoff/MAIN-SYNC-FAIL-coordinator.md handoff/PR-163-done-platform.md handoff/RELEASE-PLAN-v0.7.0-pm.md handoff/SA-011-merge-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #184 merge-guard FAIL（head 5017c18f85f1c976a03b81081a433dd66c0e08be）
**來源：** 任務分支 `SA-214-qa-acceptance` 的 PR #184 merge-guard FAIL（head 5017c18f85f1c976a03b81081a433dd66c0e08be），PR https://github.com/wusung/oh-my-moda/pull/184
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/LEAD-dispatch-20261215-lead.md handoff/MAIN-SYNC-FAIL-coordinator.md handoff/PR-163-done-platform.md handoff/RELEASE-PLAN-v0.7.0-pm.md handoff/SA-011-merge-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #184 merge-guard FAIL（head ea369b162b35b6f7cb61fb136fb7b3f8365c08f2）
**來源：** 任務分支 `SA-214-qa-acceptance` 的 PR #184 merge-guard FAIL（head ea369b162b35b6f7cb61fb136fb7b3f8365c08f2），PR https://github.com/wusung/oh-my-moda/pull/184
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #184 merge-guard FAIL（head 916ee33c8707fa2aa6ca7a14aa1c7c6a45433b35）
**來源：** 任務分支 `SA-214-qa-acceptance` 的 PR #184 merge-guard FAIL（head 916ee33c8707fa2aa6ca7a14aa1c7c6a45433b35），PR https://github.com/wusung/oh-my-moda/pull/184
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/PR-150-review.md handoff/PR-163-done-platform.md handoff/PR-198-done-platform.md handoff/PR-199-done-platform.md handoff/PR-200-done-platform.md——請 git checkout <merge-base> -- handoff/ 還原後重推

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #184 與 main 衝突（head 7be97630aa429bb5f952efb7ff2429aed8ff18cd）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-214-qa-acceptance` 的 PR #184 與 main 衝突（head 7be97630aa429bb5f952efb7ff2429aed8ff18cd），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #184 review agent FAIL（head 384a0136073bc5c6f70e349af0e177860ea63352）
**來源：** 任務分支 `SA-214-qa-acceptance` 的 PR #184 review agent FAIL（head 384a0136073bc5c6f70e349af0e177860ea63352），PR https://github.com/wusung/oh-my-moda/pull/184
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-214｜實作缺陷｜PR 淨異動含非本任務檔案:docs/bootstrap/ommd-watch.md 追加 SA-060/D-026 watch log、docs/notes/swe/SA-085.md、docs/qa/SA-085.md、docs/test-reports/SA-085.md（皆為 SA-085 任務內容），與合併單宣稱「僅異動 SA-214 筆記」且「非本任務異動已還原至 main」不符；純文件任務不應帶入其他任務筆記與 watch log。須以 `git checkout main -- <檔>` 還除非 SA-214 檔案後僅保留 docs/notes/swe/SA-214.md，並產生新 head 重推。（註:docs/bootstrap/ommd-watch.md:1-2 的 openai-key 為預存標題行，非本 PR 新增，不列為本次缺陷。）

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-214` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## PM 裁決：PR #184 最新一段（head ff25a5e4847ba37cd5700986b2203bf9ee2d0d62，對應 review 段 head 384a0136）
**裁決：** 修正（實作缺陷）。非本任務檔案異動可透過 `git checkout main -- <檔>` 還原，僅保留 docs/notes/swe/SA-214.md，產生新 head 重推；不屬需求待釐清，無需協同 SA。main 無變動，PR 未合併，不關 PR（交使用者/lead 依 pr-merge.sh 流程處理）。
