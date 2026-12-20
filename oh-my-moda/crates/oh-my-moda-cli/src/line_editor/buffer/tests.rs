use super::*;

#[test]
fn cjk_width_is_two() {
    assert_eq!(char_width('a'), 1);
    assert_eq!(char_width('你'), 2);
    assert_eq!(char_width('！'), 2);
    assert_eq!(char_width('\u{301}'), 0);
}

#[test]
fn backspace_removes_whole_char_and_reports_width() {
    let mut b = LineBuffer::new();
    for c in "你好a".chars() {
        b.insert_char(c);
    }
    assert_eq!(b.width(), 5);
    assert_eq!(b.backspace(), Some(1));
    assert_eq!(b.backspace(), Some(2));
    b.insert_char('嗎');
    assert_eq!(b.text(), "你嗎");
    assert_eq!(b.clear(), 4);
    assert_eq!(b.backspace(), None);
}

#[test]
fn single_line_paste_inserts_chars() {
    let mut b = LineBuffer::new();
    assert_eq!(b.insert_paste("hi\t!"), "hi!");
    assert_eq!(b.text(), "hi!");
    assert_eq!(b.backspace(), Some(1));
}

#[test]
fn multi_line_paste_is_one_segment_wrapped_in_markers() {
    let mut b = LineBuffer::new();
    b.insert_char('>');
    let shown = b.insert_paste("a\nb\nc\nd\n");
    assert_eq!(shown, "[Pasted text +4 lines]");
    assert_eq!(b.text(), ">\x1b[200~a\nb\nc\nd\n\x1b[201~");
    assert_eq!(b.backspace(), Some(shown.len()));
    assert_eq!(b.take(), ">");
    assert!(b.is_empty());
}
