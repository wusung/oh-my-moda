//! 選項的文字欄位（REQ-316 FR-316-21、22；REQ-335 FR-335-13）：游標與編輯由 [`line_editor`](crate::line_editor) 負責。
//!
//! 文字存在 [`super::Input`]，這裡只處理送達的位元組：未收完的 UTF-8、控制序列與括號貼上。

use crate::line_editor::{lookup, Buffer, Edit};

const ESC: u8 = 0x1b;
const PASTE_START: &[u8] = b"\x1b[200~";
const PASTE_END: &[u8] = b"\x1b[201~";

#[derive(Debug, Default)]
pub(super) struct Editor {
    /// 不收換行（規則）。
    single_line: bool,
    /// 還沒收完的字元或控制序列；控制序列以 ESC 開頭。
    partial: Vec<u8>,
    pasting: bool,
    /// 上一個字元是 CR；接著的 LF 屬於同一個換行。
    after_cr: bool,
    /// 欄位內容與游標；[`Editor::feed`] 結束時寫回呼叫端的文字。
    buffer: Buffer<char>,
}

impl Editor {
    /// 接著編輯 `text`，游標在結尾。
    pub fn new(single_line: bool, text: &str) -> Self {
        Self { single_line, buffer: Buffer::new(text.chars().collect()), ..Self::default() }
    }

    /// 游標在文字中的位元組位置。
    pub fn caret(&self) -> usize {
        self.buffer.caret_byte()
    }

    /// 在括號貼上之中：此時送達的 Enter 與方向鍵都是內容，不是按鍵。
    pub fn pasting(&self) -> bool {
        self.pasting
    }

    /// 把送達的位元組套用到 `text`。
    pub fn feed(&mut self, text: &mut String, bytes: &[u8]) {
        for &byte in bytes {
            if byte == ESC || self.partial.first() == Some(&ESC) {
                self.sequence(byte);
            } else {
                self.character(byte);
            }
        }
        *text = self.buffer.text();
    }

    /// 控制序列不進文字；貼上標記只切換狀態，編輯按鍵移動游標或刪除。
    fn sequence(&mut self, byte: u8) {
        if byte == ESC {
            self.partial.clear();
        }
        self.partial.push(byte);
        let done = match self.partial.as_slice() {
            [_] | [_, b'[' | b'O'] => false,
            [_, b'[', .., last] => (0x40..=0x7e).contains(last),
            _ => true, // `ESC O 字元`，或 Alt 加一個字元
        };
        if !done {
            return;
        }
        match self.partial.as_slice() {
            PASTE_START => self.pasting = true,
            PASTE_END => self.pasting = false,
            key if !self.pasting => {
                let edit = lookup(key);
                self.edit(edit);
            }
            _ => {}
        }
        self.partial.clear();
    }

    /// ↑↓ 在選單是換選項，不在欄位內移動。
    fn edit(&mut self, edit: Option<Edit>) {
        if let Some(edit) = edit.filter(|edit| !matches!(edit, Edit::Up | Edit::Down)) {
            self.buffer.apply(edit, usize::MAX);
        }
    }

    fn character(&mut self, byte: u8) {
        self.partial.push(byte);
        let decoded = match std::str::from_utf8(&self.partial) {
            Ok(done) => done.chars().next(),
            Err(e) if e.error_len().is_none() => return, // 還沒收完
            Err(_) => None,
        };
        let broken = decoded.is_none() && self.partial.len() > 1;
        self.partial.clear();
        match decoded {
            Some(ch) => self.put(ch),
            None if broken => self.character(byte), // 前面是殘缺的字元；這個位元組重新開始
            None => {}
        }
    }

    fn put(&mut self, ch: char) {
        let after_cr = std::mem::replace(&mut self.after_cr, ch == '\r');
        match ch {
            '\n' if after_cr => {}
            '\r' | '\n' if !self.single_line => self.buffer.insert(vec!['\n']),
            '\t' if self.pasting => self.buffer.insert(vec![' ']),
            ch if ch.is_control() => {
                if !self.pasting && ch.is_ascii() {
                    self.edit(lookup(&[ch as u8]));
                }
            }
            ch => self.buffer.insert(vec![ch]),
        }
    }
}

#[cfg(test)]
mod tests;
