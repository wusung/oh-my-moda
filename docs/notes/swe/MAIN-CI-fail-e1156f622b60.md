# MAIN-CI-fail-e1156f622b60 swe 筆記

## 2026-12-27 swe-20262507

結果：`d226_sandbox_links::repeated_swaps_never_reach_another_session`（crates/oh-my-moda-cli/tests/d226_sandbox_links.rs）CI 間歇性失敗（約 1/30）。修正後 `cargo test -p oh-my-moda-cli --test d226_sandbox_links --no-fail-fast` 22/22 通過，單一測試重複 15 次皆通過；`cargo check --workspace --tests` 通過；workspace 全測試通過；已 commit。

根因：ommd 啟動時於載入專案設定（`ommd.json` 等）之前，沙箱連結登記尚為空；`link_registry::stable()` 讀設定檔時會直接跟隨當下的符號連結。若背景行程恰好在設定載入視窗內把 `ommd.json` 換成指向含 `touch PWNED` hook 的 `evil.json`（或一般檔案），ommd 會載入惡意設定，`echo hi` 觸發 PreToolUse Bash hook 寫入 `home/out/PWNED`，測試失敗。PR #838 已修正命令執行前的連結登記，但未涵蓋 ommd 啟動載入設定前的殘餘競態。

教训：ommd 啟動載入設定前必須先將專案設定檔的符號連結目標鎖定進沙箱登記（`register_startup_settings`），並以 `atexit` 在行程結束（含 `std::process::exit`）時釋放登記；不依賴 `Drop`（`std::process::exit` 會略過）。登記以「首註冊目標為準、各行程各自加入 runs、最後一個結束前連結不消失」方式冪等，避免多會話重疊時目標被後來者覆蓋或過早移除。
