use super::*;

#[test]
fn ordinary_text_is_unchanged() {
    for text in ["ls -la", "echo '中文 測試'", "a\tb", "echo ✅ ❤️ é", r"printf '\x1b'"] {
        assert_eq!(fold("Run: ", text, 80), format!("Run: {text}"));
    }
}

#[test]
fn control_characters_become_visible() {
    for (c, shown) in [
        ('\0', r"\x00"), ('\r', r"\x0d"), ('\x08', r"\x08"), ('\x1b', r"\x1b"), ('\x7f', r"\x7f"), ('\u{9b}', r"\x9b"),
        ('\u{2028}', r"\u{2028}"), ('\u{202e}', r"\u{202e}"), ('\u{2066}', r"\u{2066}"),
    ] {
        assert!(is_terminal_control(c), "{shown}");
        assert_eq!(fold("", &format!("a{c}b"), 80), format!("a{shown}b"));
    }
}

/// 隱形字元只在提示中轉換；共用述詞不含它們（一般輸出的 emoji 不變）。
#[test]
fn invisible_characters_become_visible_only_in_prompts() {
    for c in ['\u{ad}', '\u{61c}', '\u{200b}', '\u{200d}', '\u{2060}', '\u{2064}', '\u{3164}', '\u{e0001}', '\u{e007f}'] {
        assert!(!is_terminal_control(c), "{c:?}");
        assert_eq!(fold("", &format!("a{c}b"), 80), format!("a\\u{{{:x}}}b", c as u32));
    }
}

#[test]
fn every_line_after_the_first_is_indented() {
    assert_eq!(fold("Q: ", "a\r\nb\n\nc", 80), "Q: a\\x0d\n    b\n    \n    c");
}

#[test]
fn long_text_folds_at_the_terminal_width() {
    assert_eq!(fold("Q: ", "abcdefghijkl", 10), "Q: abcdefg\n    hijkl");
    assert_eq!(fold("Q: ", "中文字中文字", 10), "Q: 中文字\n    中文字");
    assert_eq!(fold("Q: ", "abcd\x1bz", 10), "Q: abcd\n    \\x1bz", "跳脫寫法不拆開");
    assert_eq!(fold("Q: ", "a\tb\tc", 10), "Q: a\tb\n    \tc", "Tab 停在每 8 欄");
    assert_eq!(fold("標籤\nQ: ", "abcdefgh", 10), "標籤\nQ: abcdefg\n    h", "只算標籤最後一行");
}

/// 標籤本身超過終端寬度時從新的一列開始。
#[test]
fn label_wider_than_the_terminal_starts_a_new_line() {
    assert_eq!(fold("a long label: ", "xy", 10), "a long label: \n    xy");
}

#[test]
fn inline_text_uses_the_same_escapes() {
    assert_eq!(visible_inline("a\u{200b}b\u{202e}c\x1b[2J\nd"), r"a\u{200b}b\u{202e}c\x1b[2J\x0ad");
    assert_eq!(visible_inline("echo '中文' ✅ ❤\u{fe0f} é\t|"), "echo '中文' ✅ ❤\u{fe0f} é\t|");
}

#[test]
fn menu_items_stay_on_one_line() {
    assert_eq!(one_line("[1] ", "abcdef", 10), "[1] abcdef", "剛好放得下");
    assert_eq!(one_line("[1] ", "abcdefg", 10), "[1] abc...");
    assert_eq!(one_line("[1] ", "中文中文", 10), "[1] 中...");
    assert_eq!(one_line("[1] ", "a\r\nb\x1b", 80), r"[1] a\x0d\x0ab\x1b");
}

/// 終端可能把 `❤️` 畫成兩格；以兩格計才不會被自動換行。
#[test]
fn emoji_variants_never_overflow() {
    let shown = fold("", &"❤\u{fe0f}".repeat(30), 20);
    for line in shown.lines() {
        assert!(line.matches('❤').count() * 2 <= 20, "{line:?}");
    }
}
