**Task ID:** MAIN-CI-fail-78fb153c319f
**來源：** main CI 失敗（run 50433943659，commit 78fb153c319f67c1fd64a775500a44637a107eb9），非 task PR 合入，主 tree 上次綠 f4ac6428a00a 之後僅為 wusung 自動化／watch／收尾提交。
**失敗項目：** `ommd::commands::autocompact::tests::set_percent_writes_settings`（build-test job failure）

**原因（ci-result.sh 真實輸出）：**
> JOB build-test failure
> FAILED ommd::commands::autocompact::tests::set_percent_writes_settings
> CI FAIL 50433943659 tests=1 ommd::commands::autocompact::tests::set_percent_writes_settings

**根因（推斷）：** 設定讀寫鍵名不一致。
- `crates/oh-my-moda-cli/src/commands/autocompact/tests.rs:61` 測試預置 `context.autocompact`（小寫）
- `crates/oh-my-moda-cli/src/commands/autocompact.rs` `set_window` 讀寫 `context.autoCompactWindow`（camelCase，行 133, 167, 174, 182）
- `crates/oh-my-moda-config/src/autocompact_window.rs:20` `SETTINGS_KEY = "autoCompactWindow"`，與 CLI `set_window` 一致
- 測試讀取 `read_auto_compact_window` 亦用 `context.autoCompactWindow`（tests.rs:16）

測試預置鍵名與實作讀寫鍵名不一致，導致 `set_percent_writes_settings` 無法正確驗證設定寫入。

**建議修正點：**
1. `oh-my-moda/crates/oh-my-moda-cli/src/commands/autocompact/tests.rs`：`set_percent_writes_settings` 測試預置鍵 `autocompact` 改為 `autoCompactWindow`，與實作及 `SETTINGS_KEY` 保持一致
2. 本機先跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 都通過後 commit（CI 仍為最終判定）
3. 僅修本任務的問題；不合併、不直接執行 gh、不 prompt platform

**分類：** 實作缺陷
