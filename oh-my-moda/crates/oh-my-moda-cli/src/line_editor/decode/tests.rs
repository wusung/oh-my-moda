use super::*;

fn keys(bytes: &[u8]) -> Vec<Input> {
    let mut d = Decoder::new();
    let mut out = d.feed(bytes);
    out.extend(d.flush());
    out
}

fn ch(c: char) -> Input {
    Input::key(KeyCode::Char(c))
}

#[test]
fn printable_enter_backspace() {
    assert_eq!(
        keys(b"a\x7f\x08\r\n"),
        vec![ch('a'), Input::key(KeyCode::Backspace), Input::key(KeyCode::Backspace), Input::key(KeyCode::Enter), Input::key(KeyCode::Enter)]
    );
}

#[test]
fn ctrl_c_and_ctrl_d() {
    assert_eq!(keys(b"\x03\x04"), vec![Input::ctrl('c'), Input::ctrl('d')]);
}

#[test]
fn utf8_split_across_feeds_waits_for_rest() {
    let mut d = Decoder::new();
    let bytes = "你".as_bytes();
    assert!(d.feed(&bytes[..1]).is_empty());
    assert!(d.pending());
    assert_eq!(d.feed(&bytes[1..]), vec![ch('你')]);
    assert!(!d.pending());
}

#[test]
fn incomplete_utf8_dropped_on_flush_and_on_control() {
    let mut d = Decoder::new();
    assert!(d.feed(&"好".as_bytes()[..2]).is_empty());
    assert!(d.flush().is_empty());
    assert!(!d.pending());
    // 不完整序列後接控制鍵：丟掉殘片，控制鍵照常。
    let mut bytes = "好".as_bytes()[..2].to_vec();
    bytes.push(b'\r');
    assert_eq!(keys(&bytes), vec![Input::key(KeyCode::Enter)]);
}

#[test]
fn arrows_tab_esc_fully_consumed() {
    assert_eq!(
        keys(b"ab\x1b[A\t\x1bc\r"),
        vec![
            ch('a'),
            ch('b'),
            Input::key(KeyCode::Up),
            Input::key(KeyCode::Tab),
            Input::key(KeyCode::Esc),
            ch('c'),
            Input::key(KeyCode::Enter)
        ]
    );
}

#[test]
fn lone_esc_waits_then_flushes() {
    let mut d = Decoder::new();
    assert!(d.feed(b"\x1b").is_empty());
    assert_eq!(d.flush(), vec![Input::key(KeyCode::Esc)]);
}

#[test]
fn csi_tilde_and_ss3_and_unknown() {
    assert_eq!(
        keys(b"\x1b[3~\x1bOP\x1b[1;5C\x1b[99x"),
        vec![Input::key(KeyCode::Delete), Input::key(KeyCode::F(1)), Input::key(KeyCode::Right), Input::key(KeyCode::Null)]
    );
}

#[test]
fn bracketed_paste_is_one_event_with_newlines_normalised() {
    let mut d = Decoder::new();
    assert!(d.feed(b"x\x1b[200~a\r\nb\rc").iter().eq([ch('x')].iter()));
    // 結尾標記未到：flush 也不能丟。
    assert!(d.flush().is_empty());
    assert_eq!(d.feed(b"\nd\x1b[201~y"), vec![Input::Paste("a\nb\nc\nd".into()), ch('y')]);
}
