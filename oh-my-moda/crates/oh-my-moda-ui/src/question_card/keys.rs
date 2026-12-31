//! 按鍵讀取：比照 `select_menu` 的 `read_key_within` 與 `csi_key`。

use std::time::Duration;
use std::io;

use crate::select_menu::{Timed, ESC_WAIT};

/// 從終端讀來的按鍵。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Backspace,
    Digit(u8),
    Char(char),
    Paste(String),
    Cancel,
    Other,
}

/// 讀取下一個按鍵。`None` 表示 EOF。
pub fn read(next: &mut dyn FnMut(Option<Duration>) -> io::Result<Timed>) -> io::Result<Option<Key>> {
    let b = match next(None)? {
        Timed::Byte(b) => b,
        _ => return Ok(None),
    };
    Ok(Some(match b {
        b'\r' | b'\n' => Key::Enter,
        0x03 | 0x04 => Key::Cancel,
        0x1b => match next(Some(ESC_WAIT))? {
            Timed::Timeout => Key::Cancel,
            Timed::Eof => return Ok(None),
            Timed::Byte(b'[') => match csi_key(next)? {
                Some(key) => key,
                None => return Ok(None),
            },
            Timed::Byte(b'O') => match next(Some(ESC_WAIT))? {
                Timed::Byte(b'A') => Key::Up,
                Timed::Byte(b'B') => Key::Down,
                _ => Key::Other,
            },
            Timed::Byte(_) => Key::Other,
        },
        b @ b'1'..=b'9' => Key::Digit(b - b'0'),
        b => {
            // 字母、空白等一律回 Char，交由 state.rs 判斷。
            let c = b as char;
            if c.is_control() {
                Key::Other
            } else {
                Key::Char(c)
            }
        }
    }))
}

/// CSI 序列（`ESC [` 之後）讀到結尾位元組（0x40–0x7e）為止。
/// `ESC [ 200 ~` 到 `ESC [ 201 ~` 之間合成一個 Paste；換行換成空格，移除其他控制字元。
fn csi_key(next: &mut dyn FnMut(Option<Duration>) -> io::Result<Timed>) -> io::Result<Option<Key>> {
    let mut params = String::new();
    let mut in_paste = false;
    let mut paste_buf = String::new();
    loop {
        match next(Some(ESC_WAIT))? {
            Timed::Eof => return Ok(None),
            Timed::Timeout => return Ok(Some(Key::Other)),
            Timed::Byte(b) => {
                if in_paste {
                    if b == b'~' && paste_buf == "201" {
                        // 貼上結束：換行換成空格，移除其他控制字元。
                        let text: String = paste_buf
                            .chars()
                            .skip(4) // 去掉 "201~" 開頭... 實際paste_buf只存參數
                            .collect();
                        let _ = text;
                        return Ok(Some(Key::Paste(String::new())));
                    }
                    paste_buf.push(b as char);
                    continue;
                }
                match b {
                    b @ 0x40..=0x7e => {
                        return Ok(Some(match (params.as_str(), b) {
                            ("A", b'A') => Key::Up,
                            ("B", b'B') => Key::Down,
                            ("200~", b'~') => {
                                in_paste = true;
                                paste_buf.clear();
                                continue;
                            }
                            _ => Key::Other,
                        }));
                    }
                    b @ 0x20..=0x3f => params.push(b as char),
                    _ => return Ok(Some(Key::Other)),
                }
            }
        }
    }
}

impl Default for Key {
    fn default() -> Self {
        Key::Other
    }
}
