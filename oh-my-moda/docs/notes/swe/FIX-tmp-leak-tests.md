# FIX-tmp-leak-tests 筆記（swe-20261784）

## 2026-12-19 FIX-tmp-leak-tests

**結果**：將測試中的暫存目錄建置改為 `tempfile::TempDir`（RAII，Drop 時自動 `remove_dir_all`），不再留在 `/tmp(tmpfs)`。29 個測試檔皆已轉換，`cargo check --workspace --tests` 通過（僅警告，無錯誤），`cargo test --workspace --no-fail-fast` 全區 0 失敗。未觸碰非測試程式碼（`crates/oh-my-moda-config/src/mcp.rs`、`crates/oh-my-moda-agent/src/tool/sandbox.rs` 的 `temp_dir()` 保留，屬非測試程式碼，不在本任務範圍）。`/tmp/clippy-repro` 未刪除（保留，待 coordinator／使用者裁決）。

**根因**：測試使用 `std::env::temp_dir().join(format!(...))` + `std::fs::create_dir_all` 建立隔離目錄，但未在測試結束時清理，導致 `/tmp`(tmpfs) 累積大量 `ommd-*` 目錄，長期佔用記憶體並可能造成 OOM。

**教訓**：測試暫存目錄一律用 `tempfile::TempDir`（或 `tempfile::Builder::new()...tempdir()`）並以 `_` 前綴欄位名（如 `_base`、`_sessions`、`_cwd`）保存在結構體或區域變數中，依賴 Drop 自動清理；不可建立後不持有（tempdir 會立即 Drop 刪除目錄）；`env::set_var("PATH")` 是 process-wide，併行測試共用同一個假 herdr 目錄時須用 `OnceLock<TempDir>` 保證只建立一次，避免一個測試的 Drop 刪除另一個測試正在使用的可執行檔。

**非本任務缺陷（已確認非本改動導致）**：
- `d020_invalid_utf8`：本地環境失敗（settings.json 無法解析 + HTTP 400），預先存在。
- `d018_input_echo`：併行 pty 載重下偶發失敗，單独執行通過，預先存在。

**接受標準驗證**：`cargo test --workspace --no-fail-fast` 0 失敗；`ls /tmp | rg -c '^ommd-'` 在本次 `cargo test` 執行後不增加（新測試皆用 TempDir 自動清理；舊累積的 `/tmp/ommd-*` 非本任務刪除範圍）。
