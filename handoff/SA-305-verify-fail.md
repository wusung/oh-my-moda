**Task ID:** SA-305
**來源：** 推進器（pr_pump.py scan）：分支 `SA-305-swe-20261957` 的 PR #492 與 main 衝突（head 1a4496aa03af1d18dde96584ad8c3b5291ccf773），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-305` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #492 與 main 衝突（head 9ca05065bf731cdb138868bb032e767d831ae458）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-305-swe-20261957` 的 PR #492 與 main 衝突（head 9ca05065bf731cdb138868bb032e767d831ae458），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-305` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## Reply
lead 2026-12-20（work_audit 稽核 PR #492 73 分無進展）：`git merge-tree --write-tree main SA-305-swe-20261957` → 只有 `oh-my-moda/crates/oh-my-moda-mcp/src/pool.rs` 內容衝突；原 swe tab 已關，以 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-fix-start.sh SA-305` 開修正 swe → `SWE-FIX STARTED swe-20261990 wD:p2A0`，交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-305-swe-20261990.md。SA-305 屬 SPRINT-FOCUS 目標清單 C（High In Progress），優先佔名額。

## 重驗：PR #492 與 main 衝突（head b8a1a049b4052334b78ede34b07ec758b2e1b2a4）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-305-swe-20261957` 的 PR #492 與 main 衝突（head b8a1a049b4052334b78ede34b07ec758b2e1b2a4），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-305` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

### Reply（b8a1a049b 輪）
lead 2026-12-20：`git merge-tree --write-tree main SA-305-swe-20261957` → `CONFLICT (content): Merge conflict in oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`（SA-202 #491 f96173efe2af 合入後新增；pool.rs 已於前輪解掉）。以 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-fix-start.sh SA-305` 開修正 swe → `SWE-FIX STARTED swe-20261999 wD:p2BE`。

## 重驗：PR #492 與 main 衝突（head 11d85ac75fb21e5652aff54a6fe5950ef01d7138）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-305-swe-20261957` 的 PR #492 與 main 衝突（head 11d85ac75fb21e5652aff54a6fe5950ef01d7138），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-305` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #492 CI FAIL（run 50601107596）（head ff77c34f4d72183156f5e21c6fa4eb3c5f420134）
**來源：** 任務分支 `SA-305-swe-20261957` 的 PR #492 CI FAIL（run 50601107596）（head ff77c34f4d72183156f5e21c6fa4eb3c5f420134），PR https://github.com/wusung/oh-my-moda/pull/492
**失敗項目**：CI FAIL（run 50601107596）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 15 sa305_mcp_permissions::ac_287_08_deny_rules_remove_tools_from_the_request,sa305_mcp_permissions::ac_287_09_allow_rules_follow_claude_code,sa305_mcp_permissions::ac_287_10_parameter_level_disallowed_tools_rule,sa305_mcp_tools_list::ac_287_01_each_tool_is_offered_with_its_description_and

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-305` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #492 與 main 衝突（head 6d549a0edfcfd92d16120a89660a1dedb29f5f5b）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-305-swe-20261957` 的 PR #492 與 main 衝突（head 6d549a0edfcfd92d16120a89660a1dedb29f5f5b），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-305` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

**lead 處置（2026-12-20 19:10，工作歸屬稽核）：** 實測 `git merge-tree --write-tree main SA-305-swe-*`（分支 head 770af63e5）衝突在 `oh-my-moda/crates/.../loop_.rs`，確為衝突退回；本檔已有衝突退回段，由推進器規則 10 以 swe-fix-start.sh 開 swe 在原 worktree `git merge main` 解衝突、task_pr.py 重推（lead 不代解）。目前 swe 4/4 已滿，等名額。另：PR #492 的 CI 失敗同屬 main 互鎖（#513／#514），由 /home/ubuntu/Workspace/oh-my-moda/handoff/D-060-unblock-main-swe.md 解；swe 併 main 時請在 #514 合入之後併，可一次帶入修正。

## 重驗：PR #577 與 main 衝突（head 65869d864e5972a24eef11a6e25ca25a8cfc4835）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-305-swe-20262147` 的 PR #577 與 main 衝突（head 65869d864e5972a24eef11a6e25ca25a8cfc4835），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262147 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262147 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262147 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-305` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #577 CI FAIL（run 50816647100）（head 0bc8f954e8829297b4a3ff3685fc593340eb422c）
**來源：** 任務分支 `SA-305-swe-20262147` 的 PR #577 CI FAIL（run 50816647100）（head 0bc8f954e8829297b4a3ff3685fc593340eb422c），PR https://github.com/wusung/oh-my-moda/pull/577
**失敗項目**：CI FAIL（run 50816647100）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50816647100 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-305` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #577 review agent FAIL（head 58035ed6e402f25d21a6198845fbb05a2696562a）
**來源：** 任務分支 `SA-305-swe-20262147` 的 PR #577 review agent FAIL（head 58035ed6e402f25d21a6198845fbb05a2696562a），PR https://github.com/wusung/oh-my-moda/pull/577
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-305｜實作缺陷｜plugin/mod.rs:65 呼叫 register_effective_tools 後未配套呼叫 register_mcp_tools，且 register_effective_tools 內 "mcp" 分支已清空；導致 plugin 路徑下 generic mcp 工具與 mcp__<server>__<tool> 個別工具皆不註冊，SA-272 參數級規則失效，SA-305 核心功能在 plugin 路徑不可用（既有行為回溯，與「SA-272 不退步」衝突）。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-305` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #577 CI FAIL（run 50873983560）（head 6b98cab2514712cd89995ca893603237cba1a252）
**來源：** 任務分支 `SA-305-swe-20262147` 的 PR #577 CI FAIL（run 50873983560）（head 6b98cab2514712cd89995ca893603237cba1a252），PR https://github.com/wusung/oh-my-moda/pull/577
**失敗項目**：CI FAIL（run 50873983560）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50873983560 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-305` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #577 review agent FAIL（head f75f9095ff24246157bc41ca6f691d4d23a4585d）
**來源：** 任務分支 `SA-305-swe-20262147` 的 PR #577 review agent FAIL（head f75f9095ff24246157bc41ca6f691d4d23a4585d），PR https://github.com/wusung/oh-my-moda/pull/577
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-305｜實作缺陷｜loop_.rs 非測試程式碼在 permission_gate 呼叫 `mcp_permission::mcp_rule_decision(...)`（mcp / `mcp__<server>__<tool>` 參數級規則決策），但 `mod mcp_permission;` 的唯一宣告在 main 中即位於 `#[cfg(test)]`（loop_.rs:1171），並被本 PR 移除（PR.diff:101-102），未補回非測試模組宣告。非測試建置會找不到 `mcp_permission` 模組，`cargo check` 編譯失敗，與自行宣稱「cargo check --workspace --tests:通過（exit 0）」不符；必須在 loop_.rs 以非 `#[cfg(test)]` 方式宣告 `mod mcp_permission;`（或將 `mcp_rule_decision` 移至常編譯模組），再以 cargo check / cargo test / module_lint 重驗後，才能以 pr-merge.sh 合入。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-305` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #605 CI FAIL（run 51066010205）（head bb2adfbb643b6ac3d8b455d85b5f97a1908dc6d4）
**來源：** 任務分支 `SA-305-swe-20262211` 的 PR #605 CI FAIL（run 51066010205）（head bb2adfbb643b6ac3d8b455d85b5f97a1908dc6d4），PR https://github.com/wusung/oh-my-moda/pull/605
**失敗項目**：CI FAIL（run 51066010205）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 51066010205 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-305` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1205 merge-guard FAIL（head c4fd3e153205d1fa31a0685701e80aa93591371a）
**來源：** 任務分支 `SA-305-swe-20262897` 的 PR #1205 merge-guard FAIL（head c4fd3e153205d1fa31a0685701e80aa93591371a），PR https://github.com/wusung/oh-my-moda/pull/1205
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」，純設定任務寫「**純設定：** 是」

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-305` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
