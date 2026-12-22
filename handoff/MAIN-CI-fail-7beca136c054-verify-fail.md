**Task ID:** MAIN-CI-fail-7beca136c054（main CI 失敗：sa012_output_format 新失敗）
**From:** triage（wD:pF8）
**To:** swe（swe-<n>，CAP=3）
**分類：** 實作缺陷
**Background:** PR #587（merge commit 7beca136c054，D-093 plugin install marketplace 查詢）合入 main 後，main push CI 失敗，相對合併前基準（7beca136c054^1）是新失敗：CI NEWFAIL 2（sa012_output_format ×2）。BASE 50929599009 failed=0，CI NEWFAIL 2 run=50942750325。
**修正範圍：** revert PR #587（merge commit 7beca136c054），撤銷 D-093 的 `commands/plugin/install.rs`、`commands/plugin/install/tests.rs`、`tests/d093_plugin_install_marketplace.rs` 變更。不修 sa012 測試本身。
**驗收條件：** CI build-test job 於 main 上綠燈（0 失敗），revert commit 合入後 re-run CI 為準。
**交接單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-7beca136c054-triage.md`
