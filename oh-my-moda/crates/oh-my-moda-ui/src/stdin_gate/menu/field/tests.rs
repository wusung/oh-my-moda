use super::*;

/// 依序送達 `chunks` 之後的文字。
fn typed(single_line: bool, chunks: &[&[u8]]) -> String {
    let (mut editor, mut text) = (Editor::new(single_line, ""), String::new());
    for chunk in chunks {
        editor.feed(&mut text, chunk);
    }
    text
}

#[test]
fn text_and_backspace() {
    assert_eq!(typed(false, &[b"more thing"]), "more thing");
    assert_eq!(typed(false, &["中文".as_bytes(), b"\x7f"]), "中");
    assert_eq!(typed(false, &[b"ab\x08", b"\x7f\x7f\x7f"]), "", "空的時候退格不作用");
    assert_eq!(typed(false, &[b"a\x00b\x04\tc"]), "abc", "控制字元不收");
}

#[test]
fn characters_split_between_reads() {
    let bytes = "中".as_bytes();
    assert_eq!(typed(false, &[&bytes[..1], &bytes[1..2], &bytes[2..], b"x"]), "中x");
    assert_eq!(typed(false, &[&bytes[..2], b"x", b"\xff", b"y"]), "xy", "殘缺的字元捨棄，後面照常");
}

#[test]
fn newlines_only_in_descriptions() {
    assert_eq!(typed(false, &[b"\x1b[200~a\r\nb\rc\nd\x1b[201~"]), "a\nb\nc\nd");
    assert_eq!(typed(true, &[b"\x1b[200~a\r\nb\x1b[201~"]), "ab");
}

/// 貼上標記、方向鍵與功能鍵都不進文字，分開送達也一樣。
#[test]
fn control_sequences_are_dropped() {
    assert_eq!(typed(false, &[b"a\x1b[200~b\tc\x1b[201~d"]), "ab cd");
    assert_eq!(typed(false, &[b"a\x1b[C\x1bOP\x1b[1;5A\x1bxb"]), "ab");
    assert_eq!(typed(false, &[b"\x1b[20", b"0~x\x1b[2", b"01~y"]), "xy");
}

#[test]
fn pasting_lasts_until_the_end_marker() {
    let (mut editor, mut text) = (Editor::new(false, ""), String::new());
    editor.feed(&mut text, b"\x1b[200~a");
    assert!(editor.pasting());
    editor.feed(&mut text, b"\x1b[201~");
    assert!(!editor.pasting());
}

/// REQ-335：接著編輯現有文字；游標按鍵與行內刪除作用在游標處，↑↓ 不作用。
#[test]
fn edits_at_the_caret() {
    let (mut editor, mut text) = (Editor::new(false, "ac"), String::from("ac"));
    assert_eq!(editor.caret(), 2);
    editor.feed(&mut text, b"\x1b[Db");
    assert_eq!((text.as_str(), editor.caret()), ("abc", 2));
    editor.feed(&mut text, b"\x01X\x1b[A\x1b[B\x1b[C\x0b");
    assert_eq!((text.as_str(), editor.caret()), ("Xa", 2));
    editor.feed(&mut text, b"\x1b[200~\x1b[D\x01y\x1b[201~");
    assert_eq!(text, "Xay", "貼上中的控制序列與字元不是按鍵");
}
