use super::decode;

#[test]
fn escapes_become_characters() {
    let rows = [
        ("$'touch'", "touch"),
        (r"$'\x74ouch'", "touch"),
        (r"$'\x{74}ouch'", "touch"),
        (r"$'\164ouch'", "touch"),
        (r"$'\u0074ouch'", "touch"),
        (r"$'\U00000074ouch'", "touch"),
        (r"$'a[\x24(b)]'", "a[$(b)]"),
        (r"$'it\'s\ta\\b'", "it's\ta\\b"),
        (r"$'\cAb'", "\u{1}b"),
        (r"$'\q'", r"\q"),
        (r"$'a\0b'", "a"),
        ("$''", ""),
    ];
    for (raw, text) in rows {
        assert_eq!(decode(raw).as_deref(), Some(text), "{raw}");
    }
    assert_eq!(decode("'a'"), None);
    assert_eq!(decode("$HOME"), None);
}
