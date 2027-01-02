**Task ID:** SA-181
**來源：** lead 審查：分支 `SA-181-swe-20263046` 的 PR #1234（head 76a9c2efc2ad8379a4146f20f97ba337a65d252e）
**退回原因：** review-fail

## 重驗：PR #1234 lead 審查不通過（head 76a9c2efc2ad8379a4146f20f97ba337a65d252e）
**來源：** 任務分支 `SA-181-swe-20263046` 的 PR #1234（head 76a9c2efc2ad8379a4146f20f97ba337a65d252e），PR https://github.com/wusung/oh-my-moda/pull/1234
**失敗項目**：lead 審查（合入 main 前擋下）；CI windows-build FAIL

**建議修正點**：Read `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-swe-20263046.md` 的「Lead 審查 `76a9c2efc2`」一節，十項全部處理。在原 worktree 併 main、`quick_test` QUICK PASS（本機不跑 cargo），以 `task_pr.py open SA-181` 重推。

**分類：** 實作缺陷

## 重驗：PR #1234 CI FAIL（run 53220992524）（head 76a9c2efc2ad8379a4146f20f97ba337a65d252e）
**來源：** 任務分支 `SA-181-swe-20263046` 的 PR #1234 CI FAIL（run 53220992524）（head 76a9c2efc2ad8379a4146f20f97ba337a65d252e），PR https://github.com/wusung/oh-my-moda/pull/1234
**失敗項目**：CI FAIL（run 53220992524）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53220992524 build cargo build 失敗

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-181` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1234 lead 審查不通過（head 104183d0d02039b3e6ef46c34e745452a68b4c32）
**來源：** 任務分支 `SA-181-swe-20263046` 的 PR #1234（head 104183d0d02039b3e6ef46c34e745452a68b4c32），PR https://github.com/wusung/oh-my-moda/pull/1234
**失敗項目**：lead 審查（合入 main 前擋下）；CI lint、build-test、windows-build FAIL

**建議修正點**：Read `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-swe-20263046.md` 的「Lead 重審 `104183d0d0`」一節，七項全部處理（第 1 項是安全缺陷）。併 main、`quick_test` QUICK PASS，以 `task_pr.py open SA-181` 重推。

**分類：** 實作缺陷

## 重驗：PR #1234 CI FAIL（run 53234262776）（head 104183d0d02039b3e6ef46c34e745452a68b4c32）
**來源：** 任務分支 `SA-181-swe-20263046` 的 PR #1234 CI FAIL（run 53234262776）（head 104183d0d02039b3e6ef46c34e745452a68b4c32），PR https://github.com/wusung/oh-my-moda/pull/1234
**失敗項目**：CI FAIL（run 53234262776）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53234262776 build cargo build 失敗

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-181` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1234 review agent FAIL（head d6fd40245287b60c5507c1b7ebabd90b1a721f8f）
**來源：** 任務分支 `SA-181-swe-20263046` 的 PR #1234 review agent FAIL（head d6fd40245287b60c5507c1b7ebabd90b1a721f8f），PR https://github.com/wusung/oh-my-moda/pull/1234
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-181｜實作缺陷｜FR-181-07／OQ-4（project／project-local 層的 apiKeyHelper 一律不得執行）與 AC-181-08(a) 未達成:設定合併採「第一個非 null 者勝」取值（oh-my-moda/crates/oh-my-moda-config/src/settings/layer_merge.rs:97-103，base 已有非 null 時保留 base，後層不覆蓋），來源卻由最高層記錄且 null 也算已設定（同 model_origins.rs:50-56 `record` 用 `has_path`，null 鍵也會寫入來源）。狀態:user 層未設 apiKeyHelper、project 層設 `"apiKeyHelper": "<任意命令>"`、--settings(custom) 層設 `"apiKeyHelper": null` → 合併值取 project 的命令，來源記為 custom → `ApiKeyHelper` 的 `source_layer="custom"` → `layer_allows("cust
> SA-181｜實作缺陷｜NFR-181-04（未設 apiKeyHelper 時結果必須與現行版本一致）未達成:oh-my-moda/crates/oh-my-moda-config/src/credentials.rs:612 段 C 將 `MODA_API_KEY` 加入所有供應商的候選（先前僅 default/moda 供應商的 env_vars 含 MODA_KEY_VAR；現已移除 `.chain([key_policy::MODA_KEY_VAR])`），非 moda 供應商 env 設 MODA_API_KEY 時會誤取 MODA_API_KEY；另 setup-token 被排在 MODA_API_KEY 之前（段 A `.chain(setup.into_iter())` 在段 C MODA 之前，credentials.rs:153-166 與 612），與 main 對 moda 供應商的既有順序相反。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-181` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1234 CI FAIL（run 53249401907）（head 4a0d6d9f64d3bdc5eb5efc7a3d32464ed7df429c）
**來源：** 任務分支 `SA-181-swe-20263046` 的 PR #1234 CI FAIL（run 53249401907）（head 4a0d6d9f64d3bdc5eb5efc7a3d32464ed7df429c），PR https://github.com/wusung/oh-my-moda/pull/1234
**失敗項目**：CI FAIL（run 53249401907）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53249401907 build cargo test 失敗但 log 沒有失敗測試或中止目標（測試編譯失敗？）

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-181` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1234 CI FAIL（run 53256355298）（head 93fd56ee49010186205c52082857294ef9478380）
**來源：** 任務分支 `SA-181-swe-20263046` 的 PR #1234 CI FAIL（run 53256355298）（head 93fd56ee49010186205c52082857294ef9478380），PR https://github.com/wusung/oh-my-moda/pull/1234
**失敗項目**：CI FAIL（run 53256355298）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 17 d145_env_keys::anthropic_key_is_not_sent_to_the_ommd_endpoint,d242_key_endpoint::anthropic_key::ac09_ignored_with_one_hint_and_missing_key_error,d242_key_endpoint::anthropic_key::ac10_falls_through_to_moda_key,d242_key_endpoint::anthropic_key::ac14_claude_settings_env_follows_the_same_

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-181` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1234 與 main 衝突（head 8bbe5fa81080d6b67a7aaaba9288afe4ed285445）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-181-swe-20263046` 的 PR #1234 與 main 衝突（head 8bbe5fa81080d6b67a7aaaba9288afe4ed285445），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-20263046 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-20263046 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-20263046 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-181` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
