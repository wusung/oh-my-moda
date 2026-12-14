# AC-197-10 Windows 路徑實作報告（Scratchpad）

## 目的
REQ-197-10 / AC-197-10 規定 Windows 上 scratchpad 路徑須有實作；因本 CI 無 Windows 節點，以本報告與 `#[cfg(windows)]` 單元測試作為實作證據。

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
`crates/oh-my-moda-agent/src/scratchpad/tests.rs`，皆 `#[cfg(windows)]`：
- `scratchpad_windows_hash16_stable_and_hex16`：同一 slug hash16 穩定、長度 16、僅含小寫 hex。
- `scratchpad_windows_path_uses_backslash_and_scratchpad`：路徑含 `\ommd\`、以 `\scratchpad` 結尾、不出現正斜線 `/`。

## 已知缺口
無 Windows CI 節點，上述測試與 Windows 路徑分支未於 CI 執行；需在可用 Windows 節點時補上實機驗證。
