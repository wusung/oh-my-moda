# SA-214 Windows scratchpad 路徑實作報告（AC-197-10）

## 背景

REQ-197 session scratchpad 在 Windows 上的路徑為 `%TEMP%\ommd\<hash16>\<session-id>\scratchpad\`，hash16 ＝ SHA-256(slug) 的前 16 個 hex 字元（slug ＝ cwd 中所有非 `[A-Za-z0-9]` 字元替換為 `-`）。本 CI 無 Windows 節點，故僅補 `#[cfg(windows)]` 實作與單元測試，不在 Linux cargo test 內驗證；Windows 正確性以部屬環境實測為準。

## 實作內容

`crates/oh-my-moda-agent/src/scratchpad.rs`：

- `Scratchpad::new` 新增 Windows 分支：Windows 時建立 `<root>\ommd\<hash16>\<session-id>\scratchpad\`，root＝scratchpad_root()（OMMD_TMPDIR ＞ %TEMP%），不建立 omod-<uid> 層（Windows current_uid 回傳 "0"，不依賴 uid）；非 Windows 維持既有 `<root>/ommd-<uid>/<slug>/<session-id>/scratchpad/`。
- 新增純 Rust SHA-256 輔助函式 `sha256_hex16`（FIPS 180-4），回傳雜湊值小寫 hex 的前 16 字元，避免新增 crypto crate 相依。
- 既有 symlink 防護（REQ-197-09）與 `create_dir_all` 於 Windows 分支同樣適用；`ensure_dir_700` 在 Windows 僅建立目錄（oh-my-moda-config 既有行為）。

## 測試

`crates/oh-my-moda-agent/src/scratchpad/tests.rs`（`#[cfg(windows)]`）：

- `scratchpad_windows_hash16_stable_and_hex16`：同一 slug 產出相同 16 字元小寫 hex（hash 穩定性）。
- `scratchpad_windows_path_uses_backslash_and_scratchpad`：組裝路徑含 `\ommd\`、以 `\scratchpad` 結尾、不出現正斜線（分隔符）。

## 限制

無 Windows CI，上述 `#[cfg(windows)]` 分支與測試不在本 CI 合併門檻內編譯；SHA-256 純 Rust 實作未在本環境跑過對照向量。
