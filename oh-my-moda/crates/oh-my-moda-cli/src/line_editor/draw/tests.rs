use super::*;

#[test]
fn erase_covers_width() {
    assert_eq!(erase(2), "\x08\x08  \x08\x08");
    assert_eq!(erase(0), "");
}

#[test]
fn hint_keeps_cursor() {
    let h = hint("x");
    assert!(h.starts_with("\x1b7") && h.ends_with("\x1b8") && h.contains('x'));
}
