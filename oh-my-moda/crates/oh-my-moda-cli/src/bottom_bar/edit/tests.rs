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
    // 分兩批到達的 ESC、b 是 Alt+B：游標移到單字開頭（字 與 a 各是一個單字）。
    e.feed(b"b\x1bOC");
    assert_eq!((e.display().text.as_str(), e.display().caret), ("字a", 4));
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
    assert_eq!(l.text, "a\tb\n"); // 短貼上是一般字元
}

#[test]
fn replay_shows_queued_lines_and_draft() {
    assert_eq!(Editor::replay(b"on\x7fe\n\x04tw\x15two", 80).text, "oe\ntwo");
    assert_eq!(Editor::replay(b"", 80).text, "");
}

/// U5：每個按鍵後經 `to_bytes` 換一個新的 `Editor`，文字、游標與欄位都和不換的一樣。
#[test]
fn caret_survives_the_byte_round_trip() {
    let keys: &[&[u8]] = &[
        b"abc def\x1b[200;7~1\n2\x1b[201~", b"\x1b[D", b"\x1b[D", "字".as_bytes(), b"\x1b[A", b"\x1b[B", b"\x01", b"\x06", b"\x1bf",
        b"X", b"\x1bb", b"\x1b[3~", b"\x0b", b"\x15", b"\x17", b"\x7f", b"\x1b[H", b"\x1b[F", b"\x1b[1;5D", b"\x1bd", b"tail",
    ];
    let mut direct = Editor::default().with_width(6);
    let mut carried = Editor::default().with_width(6);
    for key in keys {
        direct.feed(key);
        let mut next = Editor::default().with_width(6);
        next.feed(&carried.to_bytes());
        next.feed(key);
        carried = next;
        assert_eq!(carried.display(), direct.display(), "{key:?}");
        assert_eq!(carried.to_bytes(), direct.to_bytes(), "{key:?}");
    }
}

/// U7：數值過大不 panic；貼上內容裡的標記不移動游標。
#[test]
fn forged_marks_are_harmless() {
    for mark in [&b"\x1b[?99999999999999999999;0D"[..], b"\x1b[?500;500D"] {
        let mut e = Editor::default();
        e.feed(b"ab");
        e.feed(mark);
        assert_eq!(e.display().caret, 0, "{mark:?}");
    }
    let mut e = Editor::default();
    e.feed(b"ab\x1b[?1;0D");
    assert_eq!(e.display().caret, 1, "對照：不在貼上內時游標會動");
    let mut e = Editor::default();
    e.feed(b"ab\x1b[200~\x1b[?1;0D\x1b[201~");
    assert_eq!(e.display().caret, e.display().text.len());
}

#[test]
fn line_bytes_drop_the_mark_and_wrap_controls() {
    let mut e = Editor::default();
    e.feed(b"ab\x1b[D");
    assert!(e.to_bytes().ends_with(b"\x1b[?1;0D"));
    assert_eq!(e.to_line_bytes(), b"ab");
    let mut e = Editor::default();
    e.feed(b"x\x1b[200~1\n2\x1b[201~y");
    let line = String::from_utf8(e.to_line_bytes()).unwrap();
    assert!(line.starts_with("x1\x1b[200;") && line.ends_with("~\n\x1b[201~2y"), "{line:?}");
    let draft = Editor::line_draft(b"queued\nab\x1b[?1;0D");
    assert_eq!(draft, b"queued\nab");
    assert_eq!(Editor::line_draft(b"\x04"), b"\x04");
}

#[test]
fn lone_escape_does_not_become_alt() {
    let mut e = Editor::default();
    e.feed(b"foo \x1b");
    e.settle();
    e.feed(b"b");
    assert_eq!(e.display().text, "foo b");
}

/// U6：刪掉短貼上中的字湊成貼上結束標記後，重播仍是草稿，後面的換行不會變成 Enter。
#[test]
fn edited_paste_never_submits_on_replay() {
    let mut e = Editor::default();
    e.feed(b"\x1b[200~\x1b[20X1~\n/exit\n\x1b[201~");
    e.feed(&b"\x1b[D".repeat(9));
    assert_eq!(e.feed(b"\x7f"), Fed::Pending);
    assert_eq!(e.display().text, "\x1b[201~\n/exit\n");
    let mut again = Editor::default();
    assert_eq!(again.feed(&e.to_bytes()), Fed::Pending);
    assert_eq!(again.display(), e.display());
}

/// 交給逐行輸出時只改最後一行的草稿；貼上標記內的換行不算行尾。
#[test]
fn line_draft_keeps_wrapped_newlines_together() {
    let mut e = Editor::default();
    e.feed(b"\x1b[200~a\nb\x1b[201~");
    let out = Editor::line_draft(&[&b"one\n"[..], &e.to_bytes()].concat());
    let rest = String::from_utf8(out.strip_prefix(b"one\n").unwrap().to_vec()).unwrap();
    assert!(rest.starts_with("a\x1b[200;") && rest.ends_with("~\n\x1b[201~b"), "{rest:?}");
}
