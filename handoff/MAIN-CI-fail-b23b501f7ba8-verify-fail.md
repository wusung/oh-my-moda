**Task ID:** MAIN-CI-fail-b23b501f7ba8
**來源：** PR #370 合入 main（merge commit b23b501f7ba82229486bfa8e6857c599b16c5a2c）後，main push CI 失敗；相對合併前基準（b23b501f7ba8^1）是新失敗（CI NEWFAIL）。
**失敗項目：** `ommd::commands::autocompact::tests::set_percent_writes_settings`（build-test job failure）

**原因（ci-result.sh 真實輸出）：**
> RUN 50442964137 commit=b23b501f7ba82229486bfa8e6857c599b16c5a2c
> JOB changes success
> JOB lint success
> JOB build-test failure
> JOB scripts-e2e success
> JOB windows-build failure
> JOB deps success
> JOB fmt success
> JOB release-bin skipped
> FAILED ommd::commands::autocompact::tests::set_percent_writes_settings
> BASE 50442174430 failed=0
> CI NEWFAIL 1 ommd::commands::autocompact::tests::set_percent_writes_settings run=50442964137 base=50442174430

**根因：** PR #370 修改了 `oh-my-moda/crates/oh-my-moda-cli/src/commands/autocompact/tests.rs`（8 insertions, 7 deletions），將 `set_percent_writes_settings` 的測試預置鍵從 `autoCompactWindow`（camelCase，與實作一致）改為 `autocompact`（小寫，與實作不一致）。實作 `set_window`（`autocompact.rs`）及 `oh-my-moda-config` `SETTINGS_KEY = "autoCompactWindow"` 皆使用 camelCase，導致設定讀寫鍵名不一致。

**建議修正點：**
1. `oh-my-moda/crates/oh-my-moda-cli/src/commands/autocompact/tests.rs`：`set_percent_writes_settings` 測試預置鍵 `autocompact` 改回 `autoCompactWindow`，與實作及 `SETTINGS_KEY` 保持一致
2. 本機先跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 都通過後 commit（CI 仍為最終判定）
3. 僅修本任務的問題；不合併、不直接執行 gh、不 prompt platform

**分類：** 實作缺陷（CI NEWFAIL，build-test job）

## 重驗：PR #372 merge-guard FAIL（head 3b0819902c03415eb377004895d809a8ecd059e9）
**來源：** 任務分支 `MAIN-CI-fail-b23b501f7ba8-swe-20261805` 的 PR #372 merge-guard FAIL（head 3b0819902c03415eb377004895d809a8ecd059e9），PR https://github.com/wusung/oh-my-moda/pull/372
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-b23b501f7ba8` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
