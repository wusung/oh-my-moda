//! REQ-285 按鍵解碼：raw 模式下 stdin 位元組 → crossterm 按鍵事件。
//!
//! 事件型別沿用 crossterm（`KeyEvent`／`KeyCode`），上層（REQ-286 選單、REQ-126
//! 補全）以同一介面接手。解碼自寫而不用 `crossterm::event::read`：crossterm 0.29 的
//! mio 事件源在 stdin EOF／掛斷時 `read` 回 0 或 EIO 會原地空轉，無法回報 EOF
//! （FR-285-08 的 stdin EOF 路徑）。
//!
//! 規則：
//! - 可列印 UTF-8 → `Char`；不完整序列等待後續位元組，逾時（[`Decoder::flush`]）或
//!   遇到非接續位元組時丟棄（FR-285-03）。
//! - `\r`／`\n` → Enter；`0x7f`／`0x08` → Backspace；其他 C0 → Ctrl+字母。
//! - CSI／SS3 序列整段解析，認得的對應方向鍵等，其餘為 `KeyCode::Null`，
//!   殘餘位元組不會變成文字（FR-285-09）。
//! - `ESC` 後接一般字元 → `Esc` 再加該字元（不當成 Alt 組合鍵）。
//! - `ESC[200~ … ESC[201~` → 一個 `Input::Paste`（FR-285-05），換行統一為 `\n`。

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// bracketed paste 起訖標記（DECSET 2004）。
pub const PASTE_START: &[u8] = b"\x1b[200~";
pub const PASTE_END: &[u8] = b"\x1b[201~";

/// 解碼結果：一個按鍵或一次完整貼上。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    Key(KeyEvent),
    Paste(String),
}

impl Input {
    fn key(code: KeyCode) -> Self {
        Input::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    fn ctrl(c: char) -> Self {
        Input::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL))
    }
}

/// 逐塊餵入位元組的解碼器；跨塊的不完整序列留在內部緩衝。
#[derive(Debug, Default)]
pub struct Decoder {
    buf: Vec<u8>,
}

enum Step {
    /// 需要更多位元組才能判斷。
    Need,
    /// 消耗 n 個位元組，產出 0 或 1 個事件。
    Done(usize, Option<Input>),
}

impl Decoder {
    pub fn new() -> Self {
        Self::default()
    }

    /// 餵入一塊位元組，回傳能完整解出的事件。
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Input> {
        self.buf.extend_from_slice(bytes);
        self.drain(false)
    }

    /// 輸入暫停（逾時）：單獨的 ESC 視為 Esc 鍵，不完整的 UTF-8／CSI 丟棄；
    /// 未結束的 bracketed paste 保留繼續等待。
    pub fn flush(&mut self) -> Vec<Input> {
        self.drain(true)
    }

    /// 內部是否還有未解完的位元組。
    pub fn pending(&self) -> bool {
        !self.buf.is_empty()
    }

    fn drain(&mut self, flush: bool) -> Vec<Input> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < self.buf.len() {
            match step(&self.buf[i..], flush) {
                Step::Need => break,
                Step::Done(n, ev) => {
                    out.extend(ev);
                    i += n.max(1);
                }
            }
        }
        self.buf.drain(..i);
        out
    }
}

fn step(b: &[u8], flush: bool) -> Step {
    match b[0] {
        0x1b => escape(b, flush),
        b'\r' | b'\n' => Step::Done(1, Some(Input::key(KeyCode::Enter))),
        0x7f | 0x08 => Step::Done(1, Some(Input::key(KeyCode::Backspace))),
        b'\t' => Step::Done(1, Some(Input::key(KeyCode::Tab))),
        0x00 => Step::Done(1, Some(Input::key(KeyCode::Null))),
        c @ 0x01..=0x1a => Step::Done(1, Some(Input::ctrl((c - 1 + b'a') as char))),
        0x1c..=0x1f => Step::Done(1, Some(Input::key(KeyCode::Null))),
        0x20..=0x7e => Step::Done(1, Some(Input::key(KeyCode::Char(b[0] as char)))),
        _ => utf8(b, flush),
    }
}

/// 多位元組 UTF-8：完整則為字元；不完整等待（flush 時丟棄）；非法丟掉首位元組。
fn utf8(b: &[u8], flush: bool) -> Step {
    let len = match b[0] {
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => return Step::Done(1, None),
    };
    let avail = b.len().min(len);
    if b[1..avail].iter().any(|&x| x & 0xc0 != 0x80) {
        return Step::Done(1, None);
    }
    if b.len() < len {
        return if flush { Step::Done(b.len(), None) } else { Step::Need };
    }
    match std::str::from_utf8(&b[..len]) {
        Ok(s) => Step::Done(len, s.chars().next().map(|c| Input::key(KeyCode::Char(c)))),
        Err(_) => Step::Done(1, None),
    }
}

fn escape(b: &[u8], flush: bool) -> Step {
    if b.starts_with(PASTE_START) {
        return paste(b);
    }
    if b.len() == 1 {
        return if flush { Step::Done(1, Some(Input::key(KeyCode::Esc))) } else { Step::Need };
    }
    match b[1] {
        b'[' => csi(b, flush),
        b'O' => match b.get(2) {
            None if flush => Step::Done(2, Some(Input::key(KeyCode::Null))),
            None => Step::Need,
            Some(&f) => Step::Done(3, Some(Input::key(ss3_code(f)))),
        },
        // ESC 後接其他位元組：Esc 鍵，後面的位元組照常解碼。
        _ => Step::Done(1, Some(Input::key(KeyCode::Esc))),
    }
}

fn paste(b: &[u8]) -> Step {
    let body = &b[PASTE_START.len()..];
    match body.windows(PASTE_END.len()).position(|w| w == PASTE_END) {
        Some(end) => {
            let text = String::from_utf8_lossy(&body[..end]).replace("\r\n", "\n").replace('\r', "\n");
            Step::Done(PASTE_START.len() + end + PASTE_END.len(), Some(Input::Paste(text)))
        }
        None => Step::Need,
    }
}

/// CSI：`ESC [` 參數／中間位元組，直到結尾位元組 0x40..=0x7e。
fn csi(b: &[u8], flush: bool) -> Step {
    for (i, &x) in b.iter().enumerate().skip(2) {
        match x {
            0x40..=0x7e => {
                let params = &b[2..i];
                return Step::Done(i + 1, Some(Input::key(csi_code(params, x))));
            }
            0x20..=0x3f => {}
            // 序列中斷：丟掉已讀的部分，該位元組重新解碼。
            _ => return Step::Done(i, Some(Input::key(KeyCode::Null))),
        }
    }
    if flush { Step::Done(b.len(), Some(Input::key(KeyCode::Null))) } else { Step::Need }
}

fn csi_code(params: &[u8], fin: u8) -> KeyCode {
    match fin {
        b'A' => KeyCode::Up,
        b'B' => KeyCode::Down,
        b'C' => KeyCode::Right,
        b'D' => KeyCode::Left,
        b'H' => KeyCode::Home,
        b'F' => KeyCode::End,
        b'Z' => KeyCode::BackTab,
        b'~' => match params.split(|&c| c == b';').next().unwrap_or(&[]) {
            b"1" | b"7" => KeyCode::Home,
            b"2" => KeyCode::Insert,
            b"3" => KeyCode::Delete,
            b"4" | b"8" => KeyCode::End,
            b"5" => KeyCode::PageUp,
            b"6" => KeyCode::PageDown,
            _ => KeyCode::Null,
        },
        _ => KeyCode::Null,
    }
}

fn ss3_code(f: u8) -> KeyCode {
    match f {
        b'A' => KeyCode::Up,
        b'B' => KeyCode::Down,
        b'C' => KeyCode::Right,
        b'D' => KeyCode::Left,
        b'H' => KeyCode::Home,
        b'F' => KeyCode::End,
        b'P'..=b'S' => KeyCode::F(1 + f - b'P'),
        _ => KeyCode::Null,
    }
}

#[cfg(test)]
mod tests;
