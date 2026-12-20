use super::*;

fn keys(bytes: &[u8]) -> Vec<Key> {
    let mut it = bytes.iter().copied();
    let mut next = move || -> io::Result<Option<u8>> { Ok(it.next()) };
    let mut out = Vec::new();
    while let Some(k) = read_key(&mut next).unwrap() {
        out.push(k);
    }
    out
}

#[test]
fn parses_arrows_enter_digits_and_cancel() {
    assert_eq!(
        keys(b"\x1b[A\x1b[B\x1bOA\x1bOB\r\n3\x03x"),
        vec![Key::Up, Key::Down, Key::Up, Key::Down, Key::Enter, Key::Enter, Key::Digit(3), Key::Cancel, Key::Other]
    );
}

#[test]
fn step_moves_wraps_and_chooses() {
    assert_eq!(step(0, 3, Key::Down), Step::Moved(1));
    assert_eq!(step(2, 3, Key::Down), Step::Moved(0));
    assert_eq!(step(0, 3, Key::Up), Step::Moved(2));
    assert_eq!(step(1, 3, Key::Enter), Step::Chosen(1));
    assert_eq!(step(0, 3, Key::Digit(3)), Step::Chosen(2));
    assert_eq!(step(0, 3, Key::Digit(4)), Step::Ignored);
    assert_eq!(step(0, 3, Key::Cancel), Step::Cancelled);
}

#[test]
fn option_line_marks_cursor() {
    assert_eq!(option_line(0, "accept-auto", true), "❯ 1. accept-auto");
    assert_eq!(option_line(2, "keep-planning", false), "  3. keep-planning");
}
