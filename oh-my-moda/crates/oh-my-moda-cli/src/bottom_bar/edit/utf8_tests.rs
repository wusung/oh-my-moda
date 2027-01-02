//! D-185／REQ-285 FR-285-03：不合法 UTF-8 的解碼、編輯與整行丟棄（J6）。

use super::*;

fn line(e: &mut Editor, bytes: &[u8]) -> Line {
    match e.feed(bytes) {
        Fed::Line(l) => l,
        other => panic!("{other:?}"),
    }
}

/// 同一段位元組切在每個位置各兩次 `feed`，結果須與一次讀完相同。
#[test]
fn split_at_every_position_matches_single_feed() {
    for text in ["中", "é", "𝄞", "中文a字", "ab中"] {
        let bytes = text.as_bytes();
        let mut whole = Editor::default();
        whole.feed(bytes);
        for cut in 1..bytes.len() {
            let mut split = Editor::default();
            split.feed(&bytes[..cut]);
            split.feed(&bytes[cut..]);
            assert_eq!(split.display(), whole.display(), "text={text} cut={cut}");
            assert_eq!(split.buffer.items(), whole.buffer.items(), "text={text} cut={cut}");
        }
    }
}

/// `to_bytes` 再 `feed` 的結果不變（含未完成的 UTF-8 與不合法位元組）。
#[test]
fn to_bytes_round_trip_keeps_invalid_bytes() {
    let mut e = Editor::default();
    e.feed(b"\xff");
    e.feed("中文".as_bytes());
    e.feed(b"\xe4\xb8");
    let mut again = Editor::default();
    again.feed(&e.to_bytes());
    assert_eq!(again.display(), e.display());
    assert_eq!(again.buffer.items(), e.buffer.items());
    assert_eq!(again.partial, e.partial);
}

#[test]
fn invalid_byte_marks_line_and_is_shown_as_replacement() {
    let mut e = Editor::default();
    assert_eq!(e.feed(b"\xff"), Fed::Pending);
    e.feed("中文測試".as_bytes());
    assert_eq!(e.display().text, "�中文測試");
    let l = line(&mut e, b"\n");
    assert!(l.invalid);
    assert!(e.is_empty());
}

#[test]
fn incomplete_sequence_before_enter_is_invalid() {
    let mut e = Editor::default();
    let l = line(&mut e, b"\xe4\xb8\n");
    assert!(l.invalid);
}

#[test]
fn incomplete_sequence_followed_by_ascii_keeps_ascii() {
    let mut e = Editor::default();
    e.feed(b"\xe4\xb8");
    e.feed(b"ok");
    assert_eq!(e.display().text, "�ok");
    let l = line(&mut e, b"\n");
    assert!(l.invalid);
    assert_eq!(l.text, "�ok\n");
}

#[test]
fn backspace_drops_incomplete_sequence_without_invalid_mark() {
    let mut e = Editor::default();
    e.feed(b"\xe4\xb8");
    e.feed(b"\x7f");
    e.feed(b"ok");
    let l = line(&mut e, b"\n");
    assert!(!l.invalid);
    assert_eq!(l.text, "ok\n");
}

#[test]
fn backspace_removes_one_invalid_item() {
    let mut e = Editor::default();
    e.feed(b"\xff");
    e.feed("中文".as_bytes());
    e.feed(b"\x7f\x7f\x7f");
    assert!(e.buffer.items().is_empty());
    let l = line(&mut e, b"ok\n");
    assert!(!l.invalid);
    assert_eq!(l.text, "ok\n");
}

#[test]
fn ctrl_u_clears_invalid_items() {
    let mut e = Editor::default();
    e.feed(b"\xff\xe4");
    e.feed(b"\x15");
    assert!(e.is_empty());
    let l = line(&mut e, b"ok\n");
    assert!(!l.invalid);
}

#[test]
fn overlong_surrogate_and_out_of_range_are_invalid() {
    for bytes in [&b"\xc0\x80"[..], b"\xed\xa0\x80", b"\xf4\x90\x80\x80", b"\xf5\x80\x80\x80"] {
        let mut e = Editor::default();
        e.feed(bytes);
        e.feed(b"x");
        let l = line(&mut e, b"\n");
        assert!(l.invalid, "bytes={bytes:x?}");
    }
}

#[test]
fn invalid_paste_is_invalid_line() {
    let mut e = Editor::default();
    e.feed(b"\x1b[200~\xff");
    e.feed("中文測試".as_bytes());
    e.feed(b"\x1b[201~");
    let l = line(&mut e, b"\n");
    assert!(l.invalid);
}

#[test]
fn bytes_after_invalid_are_not_lost() {
    let mut e = Editor::default();
    let l = line(&mut e, b"\xff\xfeabc\n");
    assert!(l.invalid);
    assert_eq!(l.rest, Vec::<u8>::new());
    let mut e = Editor::default();
    e.feed(b"\xff");
    assert_eq!(e.feed("中".as_bytes()), Fed::Pending);
    assert_eq!(e.display().text, "�中");
}
