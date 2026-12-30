//! 技能預載入的單元測試（REQ-332 C1～C7）。
//!
//! `warning_line` 是純函式，可直接檢查警告文字不含終端控制碼。

use super::*;

#[test]
fn warning_line_removes_escape_codes() {
    let line = warning_line("zt", "\u{1b}[31mskill", "技能設定了 disable-model-invocation");
    assert!(!line.contains('\u{1b}'), "警告文字不應含 ESC：{line:?}");
    assert!(!line.contains("[31m"), "警告文字不應殘留 SGR 碼：{line:?}");
    assert!(line.contains("zt"), "代理名應保留：{line:?}");
    assert!(line.contains("skill"), "技能名應保留：{line:?}");
}
