use super::*;
use std::io::Cursor;

#[test]
fn read_api_key_non_tty_empty_input_is_cancel() {
    assert_eq!(
        read_api_key(Cursor::new(b"\n"), false),
        ReadResult::Empty
    );
}

#[test]
fn read_api_key_non_tty_eof_is_cancel() {
    assert_eq!(read_api_key(Cursor::new(b""), false), ReadResult::Empty);
}

#[test]
fn read_api_key_non_tty_key_input() {
    assert_eq!(
        read_api_key(Cursor::new(b"sk-ant-abc123\n"), false),
        ReadResult::Key("sk-ant-abc123".to_string())
    );
}
