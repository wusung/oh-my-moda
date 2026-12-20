//! 焦點監看期間的行編輯：回顯、刪除、送出、EOF、貼上交回。

use super::*;

fn feed_all(e: &mut LineEdit, chunks: &[&[u8]]) -> (Fed, String) {
    let mut echo = String::new();
    let mut last = Fed::Pending;
    for c in chunks {
        last = e.feed(c, &mut echo);
    }
    (last, echo)
}

#[test]
fn backspace_erases_first_typed_wide_char() {
    let mut e = LineEdit::default();
    let (fed, echo) = feed_all(&mut e, &["中a".as_bytes(), b"\x7f\x7f", b"/recap\n"]);
    assert_eq!(fed, Fed::Line(b"/recap\n".to_vec()));
    assert_eq!(echo, "中a\x08 \x08\x08\x08  \x08\x08/recap\n");
}

#[test]
fn utf8_split_across_chunks_is_reassembled() {
    let mut e = LineEdit::default();
    let bytes = "中".as_bytes();
    let (fed, echo) = feed_all(&mut e, &[&bytes[..1], &bytes[1..], b"\r"]);
    assert_eq!(fed, Fed::Line("中\n".as_bytes().to_vec()));
    assert_eq!(echo, "中\n");
}

#[test]
fn ctrl_u_and_ctrl_w_erase() {
    let mut e = LineEdit::default();
    let (fed, _) = feed_all(&mut e, &[b"abc def\x17x\x15yz\n"]);
    assert_eq!(fed, Fed::Line(b"yz\n".to_vec()));
}

#[test]
fn ctrl_d_on_empty_line_is_eof_only_when_empty() {
    assert_eq!(feed_all(&mut LineEdit::default(), &[b"\x04"]).0, Fed::Eof);
    assert_eq!(feed_all(&mut LineEdit::default(), &[b"a\x04"]).0, Fed::Pending);
}

#[test]
fn arrow_keys_are_ignored() {
    let mut e = LineEdit::default();
    assert_eq!(feed_all(&mut e, &[b"a\x1b[Ab\x1bOC\n"]).0, Fed::Line(b"ab\n".to_vec()));
}

#[test]
fn paste_start_hands_over_text_and_rest() {
    let mut e = LineEdit::default();
    let (fed, _) = feed_all(&mut e, &[b"x\x1b[200~p1\np2\x1b[201~"]);
    assert_eq!(fed, Fed::Handover(b"x\x1b[200~p1\np2\x1b[201~".to_vec()));
}

#[test]
fn bytes_after_enter_are_kept_in_order() {
    let mut e = LineEdit::default();
    assert_eq!(feed_all(&mut e, &[b"a\nb"]).0, Fed::Line(b"a\nb".to_vec()));
}
