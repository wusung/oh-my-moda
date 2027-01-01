//! 把一次讀到的位元組拆成按鍵。

/// 選單認得的按鍵。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// `↑` 或 `Ctrl+P`。
    Up,
    /// `↓` 或 `Ctrl+N`。
    Down,
    Left,
    Right,
    Tab,
    BackTab,
    Enter,
    Esc,
    /// `Ctrl+C`。
    Interrupt,
    Char(char),
    Other,
}

/// 一次送達多個按鍵時逐一取出。貼上的內容（bracketed paste）整段算一個 `Other`，
/// 其中的換行不會選定項目。
pub fn keys(bytes: &[u8]) -> Vec<Key> {
    let text = String::from_utf8_lossy(bytes);
    let mut rest = text.as_ref();
    let mut out = Vec::new();
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        out.push(match c {
            '\r' | '\n' => Key::Enter,
            '\t' => Key::Tab,
            '\u{3}' => Key::Interrupt,
            '\u{10}' => Key::Up,
            '\u{e}' => Key::Down,
            '\u{1b}' => escape(&mut rest),
            c if c.is_control() => Key::Other,
            c => Key::Char(c),
        });
    }
    out
}

/// `ESC` 之後的序列；後面沒有 `[` 或 `O` 時是單獨的 Esc。
fn escape(rest: &mut &str) -> Key {
    if let Some(after) = rest.strip_prefix('O') {
        let last = after.chars().next();
        *rest = &after[last.map_or(0, char::len_utf8)..];
        return last.map_or(Key::Other, |c| arrow("", c));
    }
    let Some(after) = rest.strip_prefix('[') else { return Key::Esc };
    let Some(end) = after.find(|c: char| ('\u{40}'..='\u{7e}').contains(&c)) else {
        *rest = "";
        return Key::Other;
    };
    let (params, tail) = after.split_at(end);
    let last = tail.chars().next().unwrap_or('~');
    *rest = &tail[last.len_utf8()..];
    if params == "200" && last == '~' {
        *rest = rest.split_once("\u{1b}[201~").map_or("", |(_, after)| after);
        return Key::Other;
    }
    arrow(params, last)
}

fn arrow(params: &str, last: char) -> Key {
    match (params, last) {
        ("", 'A') => Key::Up,
        ("", 'B') => Key::Down,
        ("", 'C') => Key::Right,
        ("", 'D') => Key::Left,
        ("", 'Z') => Key::BackTab,
        _ => Key::Other,
    }
}
