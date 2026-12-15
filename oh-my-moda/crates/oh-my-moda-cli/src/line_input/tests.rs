use super::*;
use std::io::Cursor;

/// "中" is E4 B8 AD; one backspace without IUTF8 leaves E4 B8.
const BROKEN: &[u8] = b"\xe4\xb8\nhello\n";

#[test]
fn valid_line_is_text() {
    let mut r = Cursor::new("中文\n".as_bytes());
    assert_eq!(read_raw_line(&mut r).unwrap(), RawLine::Text("中文\n".into()));
    assert_eq!(read_raw_line(&mut r).unwrap(), RawLine::Eof);
}

#[test]
fn invalid_line_is_reported_and_next_line_still_reads() {
    let mut r = Cursor::new(BROKEN);
    assert!(matches!(read_raw_line(&mut r).unwrap(), RawLine::InvalidUtf8(_)));
    assert_eq!(read_raw_line(&mut r).unwrap(), RawLine::Text("hello\n".into()));
}

#[test]
fn tty_invalid_line_warns_and_skips() {
    let mut warn = Vec::new();
    let raw = Ok(RawLine::InvalidUtf8("\u{fffd}\n".into()));
    assert_eq!(classify(raw, true, &mut warn).unwrap(), NextLine::Skip);
    let msg = String::from_utf8(warn).unwrap();
    assert!(msg.contains("not valid UTF-8") && msg.contains("stty iutf8"), "{msg}");
}

#[test]
fn non_tty_invalid_line_is_an_error() {
    let raw = Ok(RawLine::InvalidUtf8("\u{fffd}\n".into()));
    let err = classify(raw, false, &mut Vec::new()).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidData);
}
