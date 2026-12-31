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
    assert_eq!(e.display().text, "ab");
    e.feed(b" cd\x17");
    assert_eq!(e.display().text, "ab ");
    let l = line(&mut e, b"x\nrest");
    assert_eq!((l.text.as_str(), l.rest.as_slice()), ("ab x\n", &b"rest"[..]));
    assert!(e.is_empty());
    assert_eq!(e.feed(b"\x04"), Fed::Eof(Vec::new()));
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
    assert_eq!(e.display().text, "字ab");
}

#[test]
fn paste_is_one_item_and_survives_round_trip() {
    let mut e = Editor::default();
    e.feed(b"x \x1b[200~1\n2\n3\n4\x1b[20");
    e.feed(b"1~ y");
    let shown = e.display().text;
    assert!(shown.starts_with("x [Pasted text #") && shown.ends_with("+4 lines] y"), "{shown}");
    // 重播位元組保留同一編號（NFR-201-03：重繪不得重新配號）。
    let mut again = Editor::default();
    assert_eq!(again.feed(&e.to_bytes()), Fed::Pending);
    assert_eq!(again.display(), e.display());
    e.feed(b"\x1b[200~5\n6\x1b[201~");
    let text = line(&mut e, b"\n").text;
    assert!(text.starts_with("x \x1b[200;") && text.ends_with("\x1b[201~ y5\n6\n"), "{text:?}");
    again.feed(b"\x7f\x7f\x7f");
    assert_eq!(again.display().text, "x ");
}

/// AC-285-09：Tab、方向鍵與單獨 Esc 不成為文字；序列分次到達也一樣；貼上內的 Tab 保留。
#[test]
fn unsupported_keys_are_dropped_not_inserted() {
    let mut e = Editor::default();
    e.feed(b"ab\x1b[A\tc");
    assert_eq!(e.display().text, "abc");
    let mut split = Editor::default();
    split.feed(b"x\x1b");
    split.feed(b"[");
    split.feed(b"A");
    split.feed(b"\x1b");
    assert_eq!(split.feed(b"c\n"), Fed::Line(Line {
        text: "xc\n".into(),
        shown: "xc".into(),
        items: vec![Item::Char('x'), Item::Char('c')],
        rest: Vec::new(),
        invalid: false,
    }));
    let mut paste = Editor::default();
    let l = line(&mut paste, b"\x1b[200~a\tb\x1b[201~\n");
    assert!(l.text.starts_with("\x1b[200;") && l.text.ends_with("a\tb\x1b[201~\n"), "{:?}", l.text);
}

#[test]
fn replay_shows_queued_lines_and_draft() {
    assert_eq!(Editor::replay(b"on\x7fe\n\x04tw\x15two", 80).text, "oe\ntwo");
    assert_eq!(Editor::replay(b"", 80).text, "");
}
