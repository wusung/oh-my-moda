use super::*;
use std::collections::VecDeque;

/// 依序送出各段位元組，段與段之間逾時一次；不限時的讀取略過逾時。
fn keys(parts: &[&[u8]]) -> Vec<Key> {
    let mut queue: VecDeque<Timed> = VecDeque::new();
    for part in parts {
        queue.extend(part.iter().map(|&b| Timed::Byte(b)));
        queue.push_back(Timed::Timeout);
    }
    let mut next = move |wait: Option<Duration>| {
        while wait.is_none() && queue.front() == Some(&Timed::Timeout) {
            queue.pop_front();
        }
        Ok(queue.pop_front().unwrap_or(Timed::Eof))
    };
    std::iter::from_fn(|| read(&mut next).unwrap()).collect()
}

fn text(s: &str) -> Vec<Key> {
    s.chars().map(Key::Char).collect()
}

#[test]
fn arrows_in_both_modes() {
    let all = vec![Key::Up, Key::Down, Key::Right, Key::Left];
    assert_eq!(keys(&[b"\x1b[A\x1b[B\x1b[C\x1b[D"]), all);
    assert_eq!(keys(&[b"\x1bOA\x1bOB\x1bOC\x1bOD"]), all);
}

#[test]
fn single_byte_keys() {
    assert_eq!(keys(&[b"\r\n\x7f\x08\x03\x04\x01"]), vec![
        Key::Enter, Key::Enter, Key::Backspace, Key::Backspace, Key::Cancel, Key::Cancel, Key::Other
    ]);
    assert_eq!(keys(&[b"a 1"]), text("a 1"));
}

#[test]
fn lone_escape_cancels_without_taking_the_next_key() {
    assert_eq!(keys(&[b"\x1b", b"x"]), vec![Key::Cancel, Key::Char('x')]);
    assert_eq!(keys(&[b"\x1b\x1b"]), vec![Key::Cancel]);
}

#[test]
fn multibyte_characters_arrive_whole() {
    assert_eq!(keys(&["自填é😀".as_bytes()]), text("自填é😀"));
}

#[test]
fn a_broken_character_does_not_take_the_next_key() {
    assert_eq!(keys(&[b"\xe8\x87", b"x"]), vec![Key::Other, Key::Char('x')]);
    assert_eq!(keys(&[b"\xe8\x87x"]), vec![Key::Char('x')]);
    assert_eq!(keys(&[b"\xe8\x1b[A"]), vec![Key::Up]);
    // C1 控制字元不是可顯示字元。
    assert_eq!(keys(&[b"\xc2\x9b"]), vec![Key::Other]);
}

#[test]
fn unknown_and_cut_sequences_do_not_leak() {
    assert_eq!(keys(&[b"\x1b[1;5Ax"]), vec![Key::Other, Key::Char('x')]);
    assert_eq!(keys(&[b"\x1b[3~x"]), vec![Key::Other, Key::Char('x')]);
    assert_eq!(keys(&[b"\x1b[1", b"x"]), vec![Key::Other, Key::Char('x')]);
    assert_eq!(keys(&[b"\x1bO", b"x"]), vec![Key::Other, Key::Char('x')]);
}

#[test]
fn paste_is_one_key_without_control_characters() {
    let pasted = |s: &str| Key::Paste(s.to_string());
    assert_eq!(keys(&["\x1b[200~甲\r\n乙\n丙\t1\x07\x1b[201~x".as_bytes()]), vec![pasted("甲 乙 丙 1"), Key::Char('x')]);
    // 貼上內容裡的 Esc 不是取消。
    assert_eq!(keys(&[b"\x1b[200~a\x1bb\x1b[201~"]), vec![pasted("ab")]);
}

#[test]
fn paste_without_an_end_stops_waiting() {
    assert_eq!(keys(&[b"\x1b[200~ab", b"x"]), vec![Key::Paste("ab".to_string()), Key::Char('x')]);
}
