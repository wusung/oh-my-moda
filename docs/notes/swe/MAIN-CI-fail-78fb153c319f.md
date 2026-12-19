# swe-20261797 筆記

## 2026-12-19 swe-20261797

**結果**：main CI 失敗項目 `ommd::commands::autocompact::tests::set_percent_writes_settings` 未過（參考 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-78fb153c319f-verify-fail.md：CI FAIL 50433943659，測試預置 `context.autocompact` 與實作讀寫 `context.autoCompactWindow` 鍵名不一致）。

**根因**：`crates/oh-my-moda-cli/src/commands/autocompact/tests.rs:61` 預置鍵寫 `autocompact`（小寫），但 `set_window` 寫入並以 `read_auto_compact_window` 讀回的鍵是 `autoCompactWindow`（camelCase，與 `oh-my-moda-config` `SETTINGS_KEY` 一致）；寫入後讀回取得 `None`，斷言 `Some("80%")` 失敗。

**教訓**：設定鍵名必須與 `SETTINGS_KEY`／實作讀寫鍵一致；變更設定鍵時須同步檢查測試預置資料與斷言。
