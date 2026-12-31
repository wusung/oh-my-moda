use super::*;

/// U1：表中每一列都查得到，沒有重複的位元組。
#[test]
fn every_row_is_found_and_unique() {
    for (i, (bytes, edit)) in KEYS.iter().enumerate() {
        assert_eq!(lookup(bytes), Some(*edit), "{bytes:?}");
        assert!(KEYS[..i].iter().all(|(other, _)| other != bytes), "重複：{bytes:?}");
    }
}

/// SA-398 的按鍵與一般字元不在表中。
#[test]
fn other_keys_are_not_listed() {
    for key in [&b"\x19"[..], b"\x1f", b"\x1by", b"\x1b[45;6u", b"b", b"\r", b"\t", b"\x1b"] {
        assert_eq!(lookup(key), None, "{key:?}");
    }
}
