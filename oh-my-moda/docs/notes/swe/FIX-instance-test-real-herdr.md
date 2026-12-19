# FIX-instance-test-real-herdr swe 筆記

## 2026-12-19 swe-20261795

結果：CI FAIL 於 `ommd::commands::autocompact::tests::set_percent_writes_settings`（verify-fail 原文：`CI NEWFAIL 1 ommd::commands::autocompact::tests::set_percent_writes_settings run=50433236959 base=50414178961`）。本分支並無 `crates/oh-my-moda-cli/src/commands/autocompact/`；該測試來自 main（SA-113），經 PR 之 merge-commit CI 併入驗證。

根因：將 main 的 autocompact 程式碼取出到本分支後，`set_percent_writes_settings`、`instance` 與 lib 57 測試皆綠；CI 單次失敗未在本機重現，未改動測試或實作（代碼修正已於 7ffde8a44 完成）。

教訓：下一輪若同一測試再 FAIL，先以 main 的 autocompact 碼在本機重現；重複失敗再改程式碼，避免將非本任務的 SA-113 程式碼摻入本分支。
