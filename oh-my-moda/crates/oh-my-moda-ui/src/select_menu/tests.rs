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

/// 依序回傳預先排好的讀取結果；用完後視為 EOF。
fn timed(events: Vec<Timed>) -> impl FnMut(Option<std::time::Duration>) -> io::Result<Timed> {
    let mut queue = std::collections::VecDeque::from(events);
    move |_| Ok(queue.pop_front().unwrap_or(Timed::Eof))
}

fn key_within(events: Vec<Timed>) -> Option<Key> {
    let mut next = timed(events);
    read_key_within(&mut next).unwrap()
}

#[test]
fn lone_escape_cancels_after_wait() {
    assert_eq!(key_within(vec![Timed::Byte(0x1b), Timed::Timeout]), Some(Key::Cancel));
}

#[test]
fn escape_sequence_arrow_is_up() {
    assert_eq!(key_within(vec![Timed::Byte(0x1b), Timed::Byte(b'['), Timed::Byte(b'A')]), Some(Key::Up));
}

#[test]
fn letter_x_is_letter_key() {
    assert_eq!(key_within(vec![Timed::Byte(b'x')]), Some(Key::Letter(b'x')));
}

#[test]
fn csi_with_parameters_is_other_and_leaves_next_key() {
    // Ctrl+↑（ESC [ 1 ; 5 A）：參數 5 不可漏成選第 5 項，之後的 x 仍是 x。
    let mut next = timed(vec![
        Timed::Byte(0x1b),
        Timed::Byte(b'['),
        Timed::Byte(b'1'),
        Timed::Byte(b';'),
        Timed::Byte(b'5'),
        Timed::Byte(b'A'),
        Timed::Byte(b'x'),
    ]);
    assert_eq!(read_key_within(&mut next).unwrap(), Some(Key::Other));
    assert_eq!(read_key_within(&mut next).unwrap(), Some(Key::Letter(b'x')));
}

#[test]
fn csi_tilde_sequence_is_other_and_leaves_next_key() {
    // ESC [ 1 1 ~：不可留下 1 在確認畫面當成「停止」，之後的 y 仍是 y。
    let mut next = timed(vec![
        Timed::Byte(0x1b),
        Timed::Byte(b'['),
        Timed::Byte(b'1'),
        Timed::Byte(b'1'),
        Timed::Byte(b'~'),
        Timed::Byte(b'y'),
    ]);
    assert_eq!(read_key_within(&mut next).unwrap(), Some(Key::Other));
    assert_eq!(read_key_within(&mut next).unwrap(), Some(Key::Letter(b'y')));
}

#[test]
fn escape_followed_by_letter_is_consumed_as_other() {
    // ESC 後立即來的字母是 Alt 組合，只吞掉這兩個位元組，不當成 x。
    let mut next = timed(vec![Timed::Byte(0x1b), Timed::Byte(b'x'), Timed::Byte(b'y')]);
    assert_eq!(read_key_within(&mut next).unwrap(), Some(Key::Other));
    assert_eq!(read_key_within(&mut next).unwrap(), Some(Key::Letter(b'y')));
}
