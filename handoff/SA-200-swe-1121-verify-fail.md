**失敗項目**：測試失敗：d018_per_key_echo_visible_before_enter（新失敗）、d018_pretyped_input_not_double_echoed（既有失敗）

**真實輸出**：
running 4 tests
test d018_pretyped_input_not_double_echoed ... FAILED
test d018_echo_restored_after_session_exit ... ok
test d018_backspace_edits_line ... ok
test d018_per_key_echo_visible_before_enter ... FAILED

failures:

---- d018_pretyped_input_not_double_echoed stdout ----

thread 'd018_pretyped_input_not_double_echoed' (2140906) panicked at crates/oh-my-moda-cli/tests/d018_input_echo.rs:375:9:
assertion `left == right` failed: exactly one model call expected
  left: 0
 right: 1
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- d018_per_key_echo_visible_before_enter stdout ----

thread 'd018_per_key_echo_visible_before_enter' (2140905) panicked at crates/oh-my-moda-cli/tests/d018_input_echo.rs:297:5:
prompt never appeared; output: ""


failures:
    d018_per_key_echo_visible_before_enter
    d018_pretyped_input_not_double_echoed

test result: FAILED. 2 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.01s

**建議修正點**：檢查相關測試失敗，修正代碼使測試通過。

**分類：** 實作缺陷