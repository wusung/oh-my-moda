//! 提問卡的讀鍵。單獨 Esc 的判定與 [`crate::select_menu::read_key_within`] 相同，
//! 另外支援左右鍵、多位元組字元與貼上。

use crate::select_menu::{Timed, ESC_WAIT};
use std::io;
use std::time::Duration;

/// 貼上內容中斷超過這個時間就視為結束，避免缺少結尾標記時吃掉之後的按鍵。
const PASTE_WAIT: Duration = Duration::from_secs(1);
const PASTE_END: &[u8] = b"\x1b[201~";

type Next<'a> = &'a mut dyn FnMut(Option<Duration>) -> io::Result<Timed>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Backspace,
    /// 可顯示字元，包含數字與空白。
    Char(char),
    /// 貼上的文字；換行與 Tab 已換成空格，沒有控制字元。
    Paste(String),
    Cancel,
    Other,
}

/// 讀一個按鍵；`None` 是 EOF。
pub fn read(next: Next) -> io::Result<Option<Key>> {
    match next(None)? {
        Timed::Byte(b) => decode(b, next),
        _ => Ok(None),
    }
}

fn decode(first: u8, next: Next) -> io::Result<Option<Key>> {
    Ok(Some(match first {
        b'\r' | b'\n' => Key::Enter,
        0x03 | 0x04 => Key::Cancel,
        0x08 | 0x7f => Key::Backspace,
        0x1b => return escape(next),
        0x20..=0x7e => Key::Char(first as char),
        0xc2..=0xf4 => return multibyte(first, next),
        _ => Key::Other,
    }))
}

/// 收齊 UTF-8 多位元組字元。中途出現別的位元組時，捨棄殘缺的字元，該位元組當成新的按鍵。
fn multibyte(first: u8, next: Next) -> io::Result<Option<Key>> {
    let len = match first {
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        _ => 4,
    };
    let mut bytes = vec![first];
    while bytes.len() < len {
        match next(Some(ESC_WAIT))? {
            Timed::Byte(b @ 0x80..=0xbf) => bytes.push(b),
            Timed::Byte(b) => return decode(b, next),
            Timed::Timeout => return Ok(Some(Key::Other)),
            Timed::Eof => return Ok(None),
        }
    }
    let c = std::str::from_utf8(&bytes).ok().and_then(|s| s.chars().next());
    Ok(Some(c.filter(|c| !c.is_control()).map_or(Key::Other, Key::Char)))
}

fn escape(next: Next) -> io::Result<Option<Key>> {
    Ok(Some(match next(Some(ESC_WAIT))? {
        Timed::Timeout | Timed::Byte(0x1b) => Key::Cancel,
        Timed::Eof => return Ok(None),
        Timed::Byte(b'[') => return csi(next),
        Timed::Byte(b'O') => match next(Some(ESC_WAIT))? {
            Timed::Byte(b) => arrow(b),
            Timed::Timeout => Key::Other,
            Timed::Eof => return Ok(None),
        },
        Timed::Byte(_) => Key::Other,
    }))
}

fn arrow(end: u8) -> Key {
    match end {
        b'A' => Key::Up,
        b'B' => Key::Down,
        b'C' => Key::Right,
        b'D' => Key::Left,
        _ => Key::Other,
    }
}

/// `ESC [` 之後讀到結尾位元組（0x40–0x7e）為止，參數不會漏到下一個按鍵。
fn csi(next: Next) -> io::Result<Option<Key>> {
    let mut params = Vec::new();
    loop {
        match next(Some(ESC_WAIT))? {
            Timed::Byte(b @ 0x20..=0x3f) => params.push(b),
            Timed::Byte(b'~') if params == b"200" => return paste(next),
            Timed::Byte(b) if params.is_empty() => return Ok(Some(arrow(b))),
            Timed::Byte(_) | Timed::Timeout => return Ok(Some(Key::Other)),
            Timed::Eof => return Ok(None),
        }
    }
}

fn paste(next: Next) -> io::Result<Option<Key>> {
    let mut bytes = Vec::new();
    while !bytes.ends_with(PASTE_END) {
        match next(Some(PASTE_WAIT))? {
            Timed::Byte(b) => bytes.push(b),
            Timed::Timeout => break,
            Timed::Eof => return Ok(None),
        }
    }
    let body = bytes.strip_suffix(PASTE_END).unwrap_or(&bytes);
    let text = String::from_utf8_lossy(body).replace("\r\n", " ").replace(['\r', '\n', '\t'], " ");
    Ok(Some(Key::Paste(text.chars().filter(|c| !c.is_control()).collect())))
}

#[cfg(test)]
mod tests;
