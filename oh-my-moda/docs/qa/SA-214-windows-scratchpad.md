# AC-197-10 Windows 路徑實作報告（Scratchpad）

## 目的
REQ-197-10 / AC-197-10 規定 Windows 上 scratchpad 路徑須有實作；因 CI 的 Windows job 只 build、不跑測試，以本報告、Windows 目標編譯與單元測試作為實作證據。

## Windows 路徑格式
`<root>\ommd\<hash16>\<session-id>\scratchpad\`

- `<root>`：`%TEMP%` 環境變數；空白或未設定時退回 `C:\Windows\Temp`（`scratchpad_root()` 的 `#[cfg(not(unix))]` 分支）。
- `<hash16>`：SHA-256(slug) 的小寫 hex 前 16 字元；slug 由 cwd 中所有非 `[A-Za-z0-9]` 字元替換為 `-` 得到（`sha256_hex16`）。
- `<session-id>`：ommd session UUID。

## 與 Linux 分支的差異
- Windows 不依賴 uid：`current_uid()` 回傳固定 `"0"`（OQ-4 裁決），省略 Linux 的 `ommd-<uid>` 權限層與 0700 檢查。
- SHA-256 為純 Rust FIPS 180-4 實作（`scratchpad.rs` `sha256_hex16`），不新增 `crypto` crate 相依。
- 目錄建立後同樣以 `symlink_metadata` 驗證非 symlink（FR-197-09），建立失敗則 `enabled: false` 降級（FR-197-08），不 panic。

## 單元測試
`crates/oh-my-moda-agent/src/scratchpad/tests.rs`（`scratchpad.rs` 以 `#[cfg(test)] mod tests;` 掛入）：
- `scratchpad_sha256_hex16_matches_fips_vectors`（各平台皆跑）：`sha256_hex16` 對 FIPS 180-4 標準向量（空字串、`abc`、56 bytes 跨 block）輸出正確前 16 hex；同一 slug 穩定、長度 16、僅含小寫 hex。
- `scratchpad_windows_path_uses_backslash_and_scratchpad`（`#[cfg(windows)]`）：路徑含 `\ommd\`、以 `\scratchpad` 結尾、不出現正斜線 `/`。

## 編譯驗證
- 本機：`cargo check --workspace --target x86_64-pc-windows-gnu` 與 `cargo check -p oh-my-moda-agent --lib --tests --target x86_64-pc-windows-gnu` 皆 0 error。
- CI：`windows-build` job（windows-latest）執行 `cargo build --workspace`。

## 已知缺口
CI 的 Windows job 只 build、不跑測試；`#[cfg(windows)]` 測試與 Windows 路徑分支的實際建立行為未在 Windows 執行，需在可用 Windows 節點時補實機驗證。
