**Task ID:** SA-200
**日期:** 2026-12-09
**分類：** 實作缺陷
- **失敗：** 驗收條件 AC-200-08 不符（cargo test --workspace 失敗）
- **真實輸出：**
```
test d018_backspace_edits_line ... FAILED
test d018_pretyped_input_not_double_echoed ... FAILED

failures:
---- d018_backspace_edits_line stdout ----

thread 'd018_backspace_edits_line' (332329) panicked at crates/oh-my-moda-cli/tests/d018_input_echo.rs:337:5:
prompt never appeared; output: ""
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- d018_pretyped_input_not_double_echoed stdout ----

thread 'd018_pretyped_input_not_double_echoed' (332332) panicked at crates/oh-my-moda-cli/tests/d018_input_echo.rs:294:17:
ommd did not exit within 20s; output so far: "2+3=?\n/exit\n"


failures:
    d018_backspace_edits_line
    d018_pretyped_input_not_double_echoed

test result: FAILED. 2 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 20.01s

error: test failed, to rerun pass `-p oh-my-moda-cli --test d018_input_echo`
```
- **建議修正點：** 檢查最近的變更是否影響了 input echo 行為，特別是與端末狀態復原或縮排處理相關的程式碼。