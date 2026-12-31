use super::*;

#[test]
fn without_hidden_replaces_control_chars_with_space() {
    // ESC、BEL、ST（ESC+\）、C1、\u{202e}、\u{200b}、換行各一例，都應換成空白。
    // 反字元本身不是控制字元，保留；ESC→空白、BEL→空白、ESC→空白、反字元保留、C1→空白。
    let input = "測試\u{1b}[97;98H\u{7}\u{1b}\\\u{9b}97;98H\u{202e}尾\u{200b}\n";
    // 結果：測試<sp>[97;98H<sp><sp>\<sp>97;98H<sp>尾，前後空白被 trim 掉。
    assert_eq!(without_hidden(input), "測試 [97;98H  \\ 97;98H 尾");
}

#[test]
fn without_hidden_keeps_chinese() {
    assert_eq!(without_hidden("中文名稱"), "中文名稱");
}

#[test]
fn without_hidden_only_control_chars_yields_empty() {
    assert_eq!(without_hidden("\u{1b}\u{7}\u{9b}\n\t"), "");
}

#[test]
fn without_hidden_trims_leading_and_trailing() {
    assert_eq!(without_hidden(" \u{1b}中文\u{9b} "), "中文");
}
