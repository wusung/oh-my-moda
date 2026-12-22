use super::*;

fn line(e: &mut Editor, bytes: &[u8]) -> Line {
    match e.feed(bytes) {
        Fed::Line(l) => l,
        other => panic!("{other:?}"),
    }
}

#[test]
fn edits_and_submits() {
    let mut e = Editor::default();
    assert_eq!(e.feed("ab字".as_bytes()), Fed::Pending);
    e.feed(b"\x7f");
    assert_eq!(e.display(), "ab");
    e.feed(b" cd\x17");
    assert_eq!(e.display(), "ab ");
    let l = line(&mut e, b"x\nrest");
    assert_eq!((l.text.as_str(), l.rest.as_slice()), ("ab x\n", &b"rest"[..]));
    assert!(e.is_empty());
    assert_eq!(e.feed(b"\x04"), Fed::Eof);
}

#[test]
fn split_utf8_and_escape_sequences() {
    let mut e = Editor::default();
    let bytes = "字".as_bytes();
    e.feed(&bytes[..1]);
    e.feed(&bytes[1..]);
    e.feed(b"\x1b[");
    e.feed(b"Aa\x1b");
    e.feed(b"b\x1bOC");
    assert_eq!(e.display(), "字ab");
}

#[test]
fn paste_is_one_item_and_survives_round_trip() {
    let mut e = Editor::default();
    e.feed(b"x \x1b[200~1\n2\n3\n4\x1b[20");
    e.feed(b"1~ y");
    assert_eq!(e.display(), "x [Pasted text +4 lines] y");
    let mut again = Editor::default();
    assert_eq!(again.feed(&e.to_bytes()), Fed::Pending);
    assert_eq!(again.display(), e.display());
    e.feed(b"\x1b[200~5\n6\x1b[201~");
    assert_eq!(line(&mut e, b"\n").text, "x \x1b[200~1\n2\n3\n4\x1b[201~ y5\n6\n");
    again.feed(b"\x7f\x7f\x7f");
    assert_eq!(again.display(), "x ");
}

#[test]
fn replay_shows_queued_lines_and_draft() {
    assert_eq!(Editor::replay(b"on\x7fe\n\x04tw\x15two"), "oe\ntwo");
    assert_eq!(Editor::replay(b""), "");
}
