use super::*;

#[test]
fn read_only_messages() {
    for text in ["touch: cannot touch 'x': Read-only file system", "touch: 無法 touch 'x': 唯讀檔案系統", "mv: Device or resource busy"] {
        assert!(is_write_denied(text), "{text}");
    }
    assert!(!is_write_denied("Permission denied"));
}

