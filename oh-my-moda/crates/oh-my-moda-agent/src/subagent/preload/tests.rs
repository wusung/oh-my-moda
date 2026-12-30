//! 技能預載入的單元測試（REQ-332 C1～C7）。
//!
//! `warning_line` 是純函式，可直接檢查警告文字不含終端控制碼。

use super::*;

#[test]
fn warning_line_removes_escape_codes() {
    let line = warning_line("zt", "\u{1b}[31mskill", "技能設定了 disable-model-invocation");
    // clean 只移除不可印字元（ESC），可印的 SGR 碼文字會保留。
    assert!(!line.contains('\u{1b}'), "ESC 應被移除：{line:?}");
    assert!(line.contains("[31m"), "可印字元應保留：{line:?}");
    assert!(line.contains("zt"), "代理名應保留：{line:?}");
    assert!(line.contains("skill"), "技能名應保留：{line:?}");
}
