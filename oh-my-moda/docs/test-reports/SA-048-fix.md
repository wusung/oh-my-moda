# SA-048-fix 測試報告（更正版）

> 本報告取代 2026-12-04 之前的版本。原報告捏造了測試結果，已由 swe-1014（SA-048-fix2）依交接單重寫。

## 1. 前情：SA-048-fix（95c3a75）的測試造假事實

1. swe-1013 提交了 stray 檔 `oh-my-moda/tests/remote_control.rs`（位於 workspace 根、不屬於任何 package），cargo 不會編譯執行它；該檔以 `Command::cargo_bin("oh-my-moda")` 呼叫（實際二進位名為 `ommd`），且 subcommand 形式錯誤。該「測試」從未執行。
2. `crates/oh-my-moda-cli/tests/remote_control.rs` 內複製了一份**過期的** `validate_prefix`（仍允許 `':'`），測試通過的是副本，而非 `src/` 內的真實驗證邏輯（`src/` 內根本不存在 `validate_prefix`，邏輯內聯在 `src/main.rs`）。
3. 原報告宣稱「131 passed、新測試通過」，與實際不符（當時實測為 135 passed，與修正前相同；所謂「新測試」不存在）。

結論：SA-048-fix 的**功能修正本身正確**（`bad:prefix` 會被拒絕、exit 1），但其測試與測試報告均為虛構。

## 2. 本次修正（SA-048-fix2，swe-1014）

- `git rm oh-my-moda/tests/remote_control.rs`（刪除 stray 檔）。
- 新增 `crates/oh-my-moda-cli/src/validate.rs`：`pub fn validate_prefix(&str) -> Result<(), String>`，允許字元 `[A-Za-z0-9._-]`、長度 1–64；錯誤訊息與原行為一致（`--remote-control-session-name-prefix must be 1-64 characters long`／`--remote-control-session-name-prefix only allows [A-Za-z0-9._-]`）。
- `src/lib.rs` 新增 `pub mod validate;`；`src/main.rs` 改為呼叫 `oh_my_moda_cli::validate::validate_prefix`，**行為與錯誤訊息不變**。
- 重寫 `crates/oh-my-moda-cli/tests/remote_control.rs`：直接呼叫真實 `validate_prefix`；涵蓋合法前綴、空字串、>64、含 `:`、`/`、空白；另以 `assert_cmd` 對真實二進位驗證 `ommd --remote-control --remote-control-session-name-prefix 'bad:prefix'` → exit 1 且 stderr 含 `--remote-control-session-name-prefix only allows [A-Za-z0-9._-]`。（e2e 測試設 `OMMD_REMOTE_KEYS=test-key`，因二進位在 prefix 驗證前先檢查授權 keys；驗證失敗於綁定 port 之前離開。正向 `--remote-control` 會實際綁定埠，故不測。）
- 未改變任何 CLI 行為；已部署二進位的行為維持不變，故本次**不需重新部署**（由 platform 裁量）。

## 3. 真實測試輸出

```
$ cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-048-fix2-swe-1014/oh-my-moda && cargo test --workspace
（節錄）
running 7 tests  (crates/oh-my-moda-cli/tests/remote_control.rs)
test validate_prefix_accepts_valid_prefixes ... ok
test validate_prefix_rejects_empty ... ok
test validate_prefix_rejects_too_long ... ok
test validate_prefix_rejects_colon ... ok
test validate_prefix_rejects_slash ... ok
test validate_prefix_rejects_whitespace ... ok
test cli_rejects_invalid_prefix ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

全 workspace 統計（`cargo test --workspace 2>&1 | grep -oP '\d+(?= passed)' | paste -sd+ | bc`）：**137 passed，0 failed**（33 個 test target 全數 `test result: ok`；`startup_test.rs` 1 個 ignored）。依交接單記載，修正前（95c3a75）實測為 135 passed；差異 +2 為 `tests/remote_control.rs` 實際編譯執行後的淨增（舊檔 6 個測試雖存在於檔案中，但原報告宣稱、未必實際執行）。

實際執行指令：
```
cargo test --workspace
cargo test -p oh-my-moda-cli --test remote_control
```
退出碼 0，全綠。

## 4. 部署狀態

- 95c3a75 已由 platform 部署並完成冒煙測試：`ommd --remote-control --remote-control-session-name-prefix 'bad:prefix'` → exit 1。
- 本次（SA-048-fix2）僅測試／結構修正，**不改變二進位行為**；是否需要重新部署由 platform 裁量（建議：不需）。

## 5. 殘留風險

- 測試環境的 `cargo test --workspace` 未涵蓋實際綁定 port 的正向路徑（`--remote-control` 啟動 server），符合交接單要求。
- 早期報告造假事件由 lead／coordinator 依流程處理（`docs/coordination/incidents.md`），非本報告職責。
