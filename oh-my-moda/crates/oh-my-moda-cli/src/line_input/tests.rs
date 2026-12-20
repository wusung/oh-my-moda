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

/// SA-110 Redo（REQ-091 NFR-091-02）：goal 迴圈中打的第二行字元在 pending、
/// Enter 晚到 fd 時，第二行不得遺失或與下一行黏在一起。
#[test]
fn pending_partial_line_is_not_overtaken_by_later_stdin() {
    let _ = oh_my_moda_ui::stdin_gate::take_pending_bytes();
    oh_my_moda_ui::stdin_gate::push_pending(b"/goal stop\n/goal");
    let mut fd = Cursor::new(b"\n/exit\n".to_vec());
    assert_eq!(read_raw_line_with_pending(&mut fd).unwrap(), RawLine::Text("/goal stop\n".into()));
    assert!(!may_drain_stdin(true, false), "pending 未取完不得續讀 fd");
    assert_eq!(read_raw_line_with_pending(&mut fd).unwrap(), RawLine::Text("/goal\n".into()));
    assert!(may_drain_stdin(true, false));
    assert!(!may_drain_stdin(false, false) && !may_drain_stdin(true, true));
    assert_eq!(read_raw_line_with_pending(&mut fd).unwrap(), RawLine::Text("/exit\n".into()));
}
