# T-005 驗證報告 (M0)

## 1. 執行步驟與結果

### 1.1 `cargo build --workspace`
- 指令: `cargo build --workspace`
- 退出碼: **0**（成功）
- 輸出摘要：編譯通過，僅顯示一些未使用匯入與依賴的警告，未見錯誤。

### 1.2 `cargo test --workspace`
- 指令: `cargo test --workspace`
- 退出碼: **101**（失敗）
- 輸出摘要：多個 crate 的單元測試皆通過，唯獨 `oh-my-moda-skills` crate 的 doctest 失敗。

### 1.3 重現 doctest 失敗
- 指令: `cargo test -p oh-my-moda-skills --doc 2>&1`
- 退出碼: 101
- 失敗詳細資訊：
  - 測試名稱: `crates/oh-my-moda-skills/src/lib.rs - (line 21)`
  - 錯誤訊息:
    ```
    thread 'main' (3777942) panicked at /tmp/rustdoctest5kdjW2/doctest_bundle_2024.rs:14:40:
    MODA_API_KEY must be set: NotPresent
    note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
    ```
  - 檔案位置: `crates/oh-my-moda-skills/src/lib.rs` 第 21 行。

## 2. 與 T-004 變更的關聯性判斷
- T-004 變更僅在 `crates/oh-my-moda-cli/src/main.rs` 第 x 行（將 `let agent` 改為 `let mut agent`），目的為修正編譯錯誤。
- 此變更與 `oh-my-moda-skills` crate 無關，亦未涉及環境變數 `MODA_API_KEY` 或 doctest 內容。
- **結論**：doctest 失敗 **與 T-004 變更無關**，乃預先存在的環境依賴問題。

## 3. 缺陷報告

### 3.1 重現步驟
1. 進入專案根目錄 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda`。
2. 執行 `cargo test -p oh-my-moda-skills --doc`。
3. 觀察 doctest 因 `MODA_API_KEY` 未設定而panic。

### 3.2 預期結果
- doctest 應該成功執行（或在缺少必要 API 金鑰時優雅地跳過，而非 panic）。

### 3.3 實際結果
- doctest panic，錯誤訊息顯示 `MODA_API_KEY must be set: NotPresent`，導致測試失敗。

### 3.4 嚴重度
- **中等**：此問題影響自動化測試的可靠性，但不影響實際功能（因為只在 doctest 中出現，且可透過設定環境變數規避）。若將此 crate 發布至 crates.io，使用者在執行 `cargo test --doc` 時會遇到相同問題。

### 3.5 建議歸屬
- 指派給 `oh-my-moda-skills` crate 的維護者（或負責該 doctest 的開發者），考慮以下其中一種方案：
  a. 在 doctest 中使用 `#[cfg(feature = "with-api-key")]` 或類似機制，僅在設定特定環境變數時執行。
  b. 使用 `std::env::var("MODA_API_KEY").ok()` 檢查，若未設定則略過測試或使用 mock。
  c. 在 CI 文件中預設提供測試用的 `MODA_API_KEY`（例如假值），以免 doctest 因環境 missing 而失敗。

## 4. 結論
- `cargo build --workspace` 通過。
- `cargo test --workspace` 失敗，失敗原因 solely 為 `oh-my-moda-skills` doctest 需要 `MODA_API_KEY` 環境變數。
- 該失敗與 T-004 無關。
- 建議修正 doctest 以在缺少 API 金鑰時不 panic，以提升測試穩定性。

報告產生時間: 2026-12-02