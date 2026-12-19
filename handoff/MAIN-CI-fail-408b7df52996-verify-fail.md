**Task ID:** MAIN-CI-fail-408b7df52996
**來源：** PR #367 合入 main（merge commit 408b7df52996559b8ab32753eb73411e63f05c0b）後，main push CI 失敗；相對合併前基準（408b7df52996^1）是新失敗（CI NEWFAIL）。
**失敗項目：** `ommd::commands::autocompact::tests::set_percent_writes_settings`（build-test job failure）

**原因（ci-result.sh 真實輸出）：**
> RUN 50440955127 commit=408b7df52996559b8ab32753eb73411e63f05c0b
> JOB changes success
> JOB lint success
> JOB windows-build failure
> JOB scripts-e2e success
> JOB fmt success
> JOB deps success
> JOB build-test failure
> JOB release-bin skipped
> FAILED ommd::commands::autocompact::tests::set_percent_writes_settings
> BASE 50438519239 failed=0
> CI NEWFAIL 1 ommd::commands::autocompact::tests::set_percent_writes_settings run=50440955127 base=50438519239

**根因（推斷）：** autocompact 設定讀寫鍵名不一致。此為與 MAIN-CI-fail-78fb153c319f 相同的測試失敗（`set_percent_writes_settings`）。PR #367 合入 main 後，相對基準出現新失敗，說明 autocompact 設定讀寫路徑在合併後的 main 上仍未達到一致。

**建議修正點：**
1. 檢查 `oh-my-moda/crates/oh-my-moda-cli/src/commands/autocompact/tests.rs` 的 `set_percent_writes_settings` 測試預置鍵名與實作 `set_window`（`autocompact.rs`）及 `oh-my-moda-config` `SETTINGS_KEY = "autoCompactWindow"` 是否一致
2. 本機先跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 都通過後 commit（CI 仍為最終判定）
3. 僅修本任務的問題；不合併、不直接執行 gh、不 prompt platform

**分類：** 實作缺陷（CI NEWFAIL，build-test job）
