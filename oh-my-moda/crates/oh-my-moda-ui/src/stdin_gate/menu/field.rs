//! 單行文字欄位：只能在結尾輸入與退格（REQ-316 FR-316-21、22）。
//!
//! 用於附加說明（`tab to amend`）與修改規則（K6）。說明欄位貼上的換行保留（畫面顯示為空白）；
//! 規則欄位不收換行。控制字元（退格除外）不收；未收完的 UTF-8 緩衝；括號貼上標記
//! (`ESC [200~` / `ESC [201~`) 內的內容當作貼上。貼上與一次送達的多個字元全部進欄位。

use std::str::from_utf8;

const PASTE_START: &[u8] = b"\x1b[200~";
const PASTE_END: &[u8] = b"\x1b[201~";
const BACKSPACE: u8 = 0x7f;

/// 單行文字欄位。`rule` 為 true 時不收換行（修改規則）；false 時換行保留（附加說明）。
#[derive(Debug, Clone, Default)]
pub struct Field {
    text: String,
    /// 尚未組成完整字元的位元組。
    partial: Vec<u8>,
    /// 目前是否在括號貼上標記內。
    in_paste: bool,
    /// 規則文字時不收換行。
    rule: bool,
}

impl Field {
    pub fn new(rule: bool) -> Self {
        Self { text: String::new(), partial: Vec::new(), in_paste: false, rule }
    }

    pub fn text(&self) -> &str { &self.text }

    /// 文字是否為空（含尚未組成的位元組都算沒有可見內容時視為空）。
    pub fn is_empty(&self) -> bool { self.text.is_empty() }

    /// 單一字元：可列印則附在結尾；退格刪除一個字；換行依 `rule` 決定；其餘控制字元不收。
    fn feed_char(&mut self, ch: char) {
        match ch {
            '\u{7f}' => { self.text.pop(); }
            '\n' => { if !self.rule { self.text.push('\n'); } }
            ch if ch.is_control() => {} // 控制字元不收
            ch => { self.text.push(ch); }
        }
    }

    /// 單次送達的位元組：組成完整字元後交給 `feed_char`；貼上標記內的內容照常進欄位。
    pub fn feed(&mut self, bytes: &[u8]) {
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i..].starts_with(PASTE_START) {
                self.in_paste = true;
                i += PASTE_START.len();
                continue;
            }
            if bytes[i..].starts_with(PASTE_END) {
                self.in_paste = false;
                i += PASTE_END.len();
                continue;
            }
            let b = bytes[i];
            if !self.partial.is_empty() || b >= 0x80 {
                self.partial.push(b);
                // 只有完整的 UTF-8 序列才解碼；不完整則繼續累積。
                if let Ok(s) = from_utf8(&self.partial) {
                    if s.as_bytes().len() == self.partial.len() {
                        let chars: Vec<char> = s.chars().collect();
                        self.partial.clear();
                        for ch in chars { self.feed_char(ch); }
                    }
                }
                i += 1;
                continue;
            }
            match b {
                b'\r' => self.feed_char('\n'),
                b if b < 0x20 => {}, // 控制字元不收（\r 已上方換行處理）
                BACKSPACE => { self.text.pop(); }
                b => self.text.push(b as char),
            }
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests;
