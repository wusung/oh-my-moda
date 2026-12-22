//! 輸入列的行編輯：把鍵盤位元組重播成「目前這一行」。
//!
//! 閒置與 turn 期間共用：turn 期間位元組仍存在 `stdin_gate` pending，底部區每次以
//! [`Editor::replay`] 重播出要顯示的文字；閒置時由互動迴圈逐批 [`Editor::feed`]。

const ESC: u8 = 0x1b;
const PASTE_START: &str = "\x1b[200~";
const PASTE_END: &str = "\x1b[201~";

#[derive(Debug, Clone, PartialEq, Eq)]
enum Item {
    Char(char),
    /// 一次 bracketed paste 的內容；Backspace 整段刪除。
    Paste(String),
}

/// 按下 Enter 完成的一行。
#[derive(Debug, PartialEq, Eq)]
pub struct Line {
    /// 送出的內容（含結尾 `\n`；第一段貼上保留 bracketed paste 標記）。
    pub text: String,
    /// 顯示用文字（長貼上已折疊）。
    pub shown: String,
    /// 這一行之後尚未處理的位元組。
    pub rest: Vec<u8>,
}

/// 一次 `feed` 的結果。
#[derive(Debug, PartialEq, Eq)]
pub enum Fed {
    /// 尚未完成一行。
    Pending,
    /// 完成一行。
    Line(Line),
    /// 空行按 Ctrl+D。
    Eof,
}

#[derive(Debug, Default)]
pub struct Editor {
    items: Vec<Item>,
    /// 未完成的 UTF-8 字元。
    partial: Vec<u8>,
    /// 未完成的 ESC 序列。
    esc: Vec<u8>,
    /// 進行中的貼上內容。
    paste: Option<Vec<u8>>,
}

impl Editor {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty() && self.partial.is_empty() && self.paste.is_none()
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn feed(&mut self, bytes: &[u8]) -> Fed {
        for (i, &b) in bytes.iter().enumerate() {
            if self.paste.is_some() {
                self.feed_paste(b);
                continue;
            }
            if !self.esc.is_empty() {
                self.feed_escape(b);
                continue;
            }
            match b {
                ESC => self.esc.push(b),
                b'\n' | b'\r' => {
                    let line = Line { text: self.submit_text(), shown: self.display(), rest: bytes[i + 1..].to_vec() };
                    self.clear();
                    return Fed::Line(line);
                }
                0x04 if self.is_empty() => return Fed::Eof,
                0x7f | 0x08 => {
                    self.items.pop();
                }
                0x15 => self.items.clear(),
                0x17 => self.erase_word(),
                b'\t' | 0x20..=0x7e => self.items.push(Item::Char(b as char)),
                0x80.. => self.feed_utf8(b),
                _ => {}
            }
        }
        // 單獨的 ESC 鍵不等後續位元組，避免吃掉下一個字。
        if self.esc == [ESC] {
            self.esc.clear();
        }
        Fed::Pending
    }

    fn feed_utf8(&mut self, b: u8) {
        self.partial.push(b);
        if let Ok(s) = std::str::from_utf8(&self.partial) {
            self.items.extend(s.chars().map(Item::Char));
            self.partial.clear();
        } else if self.partial.len() >= 4 {
            self.partial.clear();
        }
    }

    fn feed_escape(&mut self, b: u8) {
        self.esc.push(b);
        let done = match self.esc.get(1) {
            Some(b'[') => self.esc.len() > 2 && (0x40..=0x7e).contains(&b),
            Some(b'O') => self.esc.len() > 2,
            _ => true,
        };
        if done {
            if self.esc == PASTE_START.as_bytes() {
                self.paste = Some(Vec::new());
            }
            self.esc.clear();
        }
    }

    fn feed_paste(&mut self, b: u8) {
        let Some(buf) = self.paste.as_mut() else { return };
        buf.push(b);
        if buf.ends_with(PASTE_END.as_bytes()) {
            buf.truncate(buf.len() - PASTE_END.len());
            let text = String::from_utf8_lossy(buf).replace("\r\n", "\n").replace('\r', "\n");
            self.paste = None;
            if !text.is_empty() {
                self.items.push(Item::Paste(text));
            }
        }
    }

    /// Ctrl+W：結尾空白＋前一個詞。
    fn erase_word(&mut self) {
        let blank = |i: &Item| matches!(i, Item::Char(c) if c.is_whitespace());
        while self.items.last().is_some_and(blank) {
            self.items.pop();
        }
        while self.items.last().is_some_and(|i| !blank(i)) {
            self.items.pop();
        }
    }

    /// 送出的一行。貼上處理一行只認一組標記，第二段起以純文字併入。
    fn submit_text(&self) -> String {
        let mut marked = false;
        let mut out = String::new();
        for item in &self.items {
            match item {
                Item::Char(c) => out.push(*c),
                Item::Paste(p) if marked => out.push_str(p),
                Item::Paste(p) => {
                    marked = true;
                    out.push_str(&format!("{PASTE_START}{p}{PASTE_END}"));
                }
            }
        }
        out.push('\n');
        out
    }

    /// 尚未送出的內容，還原成可再次 `feed` 的位元組（交回 `stdin_gate` pending）。
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for item in &self.items {
            match item {
                Item::Char(c) => out.extend_from_slice(c.to_string().as_bytes()),
                Item::Paste(p) => out.extend_from_slice(format!("{PASTE_START}{p}{PASTE_END}").as_bytes()),
            }
        }
        if let Some(buf) = &self.paste {
            out.extend_from_slice(PASTE_START.as_bytes());
            out.extend_from_slice(buf);
        }
        out.extend_from_slice(&self.partial);
        out.extend_from_slice(&self.esc);
        out
    }

    /// 顯示用文字：長貼上折疊為 `[Pasted text +M lines]`（門檻同 FR-201-01）。
    pub fn display(&self) -> String {
        let mut out = String::new();
        for item in &self.items {
            match item {
                Item::Char(c) => out.push(*c),
                Item::Paste(p) if p.lines().count() > 3 || p.chars().count() > 800 => {
                    out.push_str(&format!("[Pasted text +{} lines]", p.lines().count()));
                }
                Item::Paste(p) => out.push_str(p),
            }
        }
        out
    }

    /// 重播 pending：已按 Enter 的行（排隊中）與打到一半的行，各佔一行。
    pub fn replay(bytes: &[u8]) -> String {
        let mut editor = Self::default();
        // Ctrl+D 只在閒置的空行有意義。
        let mut rest: Vec<u8> = bytes.iter().copied().filter(|&b| b != 0x04).collect();
        let mut out = String::new();
        while let Fed::Line(line) = editor.feed(&rest) {
            out.push_str(&line.shown);
            out.push('\n');
            rest = line.rest;
        }
        out + &editor.display()
    }
}

#[cfg(test)]
mod tests;
