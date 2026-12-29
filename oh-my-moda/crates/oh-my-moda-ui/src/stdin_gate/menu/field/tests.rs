use super::*;

fn fed(bytes: &[u8]) -> String {
    let mut f = Field::new(false);
    f.feed(bytes);
    f.text().to_string()
}

/// 一般可列印字元附在結尾。
#[test]
fn visible_chars_appended_at_end() {
    assert_eq!(fed(b"abc"), "abc");
    assert_eq!(fed(b"a"), "a");
}

/// 退格刪除一個字（中文一次刪一個字）。
#[test]
fn backspace_deletes_one_char() {
    assert_eq!(fed(b"abc\x7f\x7f"), "a");
    assert_eq!(fed(b"\xe4\xb8\xad\xe6\x96\x87\x7f"), "中"); // 「中文」退格一次刪「文」
    assert_eq!(fed(b"\x7f"), ""); // 空時退格不致命
}

/// 控制字元不收（退格與換行除外）。
#[test]
fn control_chars_ignored() {
    assert_eq!(fed(b"a\x00b\x01c"), "abc");
}

/// 說明欄位保留貼上的換行。
#[test]
fn amend_keeps_newlines() {
    let mut f = Field::new(false);
    f.feed(b"line1\r\nline2");
    assert_eq!(f.text(), "line1\nline2");
}

/// 規則欄位不收換行。
#[test]
fn rule_drops_newlines() {
    let mut f = Field::new(true);
    f.feed(b"echo x\necho y");
    assert_eq!(f.text(), "echo xecho y");
}

/// 未收完的 UTF-8 緩衝：分多次送達中文。
#[test]
fn split_utf8_assembled() {
    let mut f = Field::new(false);
    f.feed(b"\xe4"); // 不完整
    assert_eq!(f.text(), "");
    f.feed(b"\xb8\x83"); // 完成「中」
    assert_eq!(f.text(), "中");
}

/// 貼上標記內的內容進欄位，標記本身不進。
#[test]
fn bracketed_paste_content() {
    assert_eq!(fed(b"\x1b[200~hello\x1b[201~"), "hello");
    assert_eq!(fed(b"a\x1b[200~b c\x1b[201~d"), "a b cd");
}

/// 一次送達多個字元全部進欄位。
#[test]
fn multi_char_at_once() {
    assert_eq!(fed(b"more thing"), "more thing");
}
