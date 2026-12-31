//! Unit tests for `/statusline` argument parsing (D-090).
//!
//! `parse_statusline_args` 是純函數，不觸及檔案系統，可獨立單元測試。

use super::{parse_statusline_args, StatusLineAction};

#[test]
fn parse_statusline_no_args_shows_current() {
    assert_eq!(parse_statusline_args(&["/statusline"]), StatusLineAction::Show);
}

#[test]
fn parse_statusline_single_delete_clear_remove_is_remove() {
    for cmd in ["delete", "clear", "remove"] {
        assert_eq!(
            parse_statusline_args(&["/statusline", cmd]),
            StatusLineAction::Remove,
            "{cmd}"
        );
    }
}

#[test]
fn parse_statusline_multi_word_description_is_set() {
    assert_eq!(
        parse_statusline_args(&["/statusline", "multi", "word", "desc"]),
        StatusLineAction::Set("multi word desc".to_string())
    );
}

#[test]
fn parse_statusline_delete_with_extra_word_is_not_remove() {
    // delete/clear/remove 只有單字時才視為子命令；其餘當成描述全文。
    assert_eq!(
        parse_statusline_args(&["/statusline", "delete", "foo"]),
        StatusLineAction::Set("delete foo".to_string())
    );
    assert_eq!(
        parse_statusline_args(&["/statusline", "clear", "me"]),
        StatusLineAction::Set("clear me".to_string())
    );
}
