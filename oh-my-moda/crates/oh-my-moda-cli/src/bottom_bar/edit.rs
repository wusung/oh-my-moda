//! 輸入列的行編輯：把鍵盤位元組重播成「目前這一行」。
//!
//! 閒置與 turn 期間共用：turn 期間位元組仍存在 `stdin_gate` pending，底部區每次以
//! [`Editor::replay`] 重播出要顯示的文字；閒置時由互動迴圈逐批 [`Editor::feed`]。
//!
//! 貼上編號（NFR-201-03）：開始標記 `ESC[200;N~` 攜帶編號 N 並沿用；原始 `ESC[200~`（未經
//! `paste::canonical_bytes` 改寫的位元組）在開始時配發新 N。重播不會重新配號。

mod utf8;

use crate::paste::{is_oversized, next_paste_n, placeholder, tagged_start};

const ESC: u8 = 0x1b;
const PASTE_START: &str = "\x1b[200~";
const PASTE_END: &str = "\x1b[201~";
/// 不合法位元組的顯示字元（D-185）。
const INVALID_SHOWN: char = '\u{FFFD}';

/// 一次貼上作業：編號與完整內容（不含標記）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasteItem {
    pub id: usize,
    pub text: String,
}

impl PasteItem {
    /// 新的貼上作業，配發新編號（只用於確定是新事件的內容，例如排隊時的一段突發輸入）。
    pub fn new(text: String) -> Self {
        Self { id: next_paste_n(), text }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Char(char),
    /// 一次 bracketed paste 的內容；Backspace 整段刪除。
    Paste(PasteItem),
    /// 不合法的 UTF-8 位元組（D-185）：顯示為 `�`，按 Enter 時整行丟棄並警告。
    Invalid(Vec<u8>),
}

/// 按下 Enter 完成的一行。
#[derive(Debug, PartialEq, Eq)]
pub struct Line {
    /// 送出的內容（含結尾 `\n`；一段貼上以 `ESC[200;N~ … ESC[201~` 標記）。
    pub text: String,
    /// 顯示用文字（長貼上已折疊）。
    pub shown: String,
    /// 這一行的內容，逐字與逐段貼上。
    pub items: Vec<Item>,
    /// 這一行之後尚未處理的位元組。
    pub rest: Vec<u8>,
    /// 這一行含不合法的 UTF-8（D-185）：不得送出，呼叫端警告並丟棄整行。
    pub invalid: bool,
}

/// 一次 `feed` 的結果。
#[derive(Debug, PartialEq, Eq)]
pub enum Fed {
    /// 尚未完成一行。
    Pending,
    /// 完成一行。
    Line(Line),
    /// 按下 ↑，附其後尚未處理的位元組；只有 [`Editor::reporting_up`] 會回報。
    Up(Vec<u8>),
    /// 空行按 Ctrl+D，附其後尚未處理的位元組（同一批的第二次 Ctrl+D 不得遺失）。
    Eof(Vec<u8>),
}

/// 輸入列要畫出的文字與游標。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Shown {
    pub text: String,
    /// 游標在 `text` 的位元組位置。
    pub caret: usize,
}

#[derive(Debug, Default)]
pub struct Editor {
    items: Vec<Item>,
    /// 未完成的 UTF-8 字元。
    partial: Vec<u8>,
    /// 未完成的 ESC 序列。
    esc: Vec<u8>,
    /// 進行中的貼上內容：（編號，已收到的位元組）。
    paste: Option<(usize, Vec<u8>)>,
    report_up: bool,
}

/// 完整內容（貼上展開，不含標記）。
pub fn plain_text(items: &[Item]) -> String {
    let mut out = String::new();
    for item in items {
        match item {
            Item::Char(c) => out.push(*c),
            Item::Paste(p) => out.push_str(&p.text),
            Item::Invalid(_) => out.push(INVALID_SHOWN),
        }
    }
    out
}

/// 顯示用文字：長貼上折疊為 `[Pasted text #N +M lines]`（門檻同 FR-201-01）。
pub fn shown_text(items: &[Item]) -> String {
    let mut out = String::new();
    for item in items {
        match item {
            Item::Char(c) => out.push(*c),
            Item::Paste(p) if is_oversized(&p.text) => out.push_str(&placeholder(p.id, p.text.lines().count())),
            Item::Paste(p) => out.push_str(&p.text),
            Item::Invalid(_) => out.push(INVALID_SHOWN),
        }
    }
    out
}

/// 開始標記的編號：`ESC[200~` 配發新編號；`ESC[200;N~` 取 N。其他序列回傳 `None`。
fn paste_start_id(esc: &[u8]) -> Option<usize> {
    if esc == PASTE_START.as_bytes() {
        return Some(next_paste_n());
    }
    let s = std::str::from_utf8(esc).ok()?;
    s.strip_prefix("\x1b[200;")?.strip_suffix('~')?.parse().ok()
}

impl Editor {
    /// 按下 ↑ 時由 [`Editor::feed`] 回報 [`Fed::Up`]（工作中取回排隊訊息）。
    pub fn reporting_up() -> Self {
        Self { report_up: true, ..Self::default() }
    }

    /// 把內容插到目前輸入之前。
    pub fn prepend(&mut self, items: Vec<Item>) {
        self.items.splice(..0, items);
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty() && self.partial.is_empty() && self.paste.is_none()
    }

    pub fn clear(&mut self) {
        *self = Self { report_up: self.report_up, ..Self::default() };
    }

    pub fn feed(&mut self, bytes: &[u8]) -> Fed {
        for (i, &b) in bytes.iter().enumerate() {
            if self.paste.is_some() {
                self.feed_paste(b);
                continue;
            }
            // 單獨的 ESC 鍵後接一般按鍵：ESC 丟棄，該位元組照常處理（AC-285-09）。
            if self.esc == [ESC] && !matches!(b, b'[' | b'O') {
                self.esc.clear();
            }
            if !self.esc.is_empty() {
                if self.feed_escape(b) && self.report_up {
                    return Fed::Up(bytes[i + 1..].to_vec());
                }
                continue;
            }
            match b {
                ESC => {
                    self.flush_partial();
                    self.esc.push(b);
                }
                b'\n' | b'\r' => {
                    self.flush_partial();
                    let invalid = self.items.iter().any(|i| matches!(i, Item::Invalid(_)));
                    let (text, shown) = (self.submit_text(), shown_text(&self.items));
                    let line = Line {
                        text,
                        shown,
                        items: std::mem::take(&mut self.items),
                        rest: bytes[i + 1..].to_vec(),
                        invalid,
                    };
                    self.clear();
                    return Fed::Line(line);
                }
                0x04 if self.is_empty() => return Fed::Eof(bytes[i + 1..].to_vec()),
                // Backspace 先丟掉未完成的序列（不算不合法），沒有才刪前一個項目。
                0x7f | 0x08 => {
                    if self.partial.is_empty() {
                        self.items.pop();
                    } else {
                        self.partial.clear();
                    }
                }
                0x15 => {
                    self.items.clear();
                    self.partial.clear();
                }
                0x17 => {
                    self.flush_partial();
                    self.erase_word();
                }
                // 自己打的 Tab 不成為文字（AC-285-09）；貼上內容中的 Tab 保留（paste 路徑）。
                b'\t' => self.flush_partial(),
                0x20..=0x7e => {
                    self.flush_partial();
                    self.items.push(Item::Char(b as char));
                }
                0x80.. => utf8::push_byte(&mut self.partial, &mut self.items, b),
                _ => self.flush_partial(),
            }
        }
        // 結尾的單獨 ESC 保留到下一批位元組再判定（序列可能分次到達）。
        Fed::Pending
    }

    fn flush_partial(&mut self) {
        utf8::flush(&mut self.partial, &mut self.items);
    }

    /// 回傳是否剛讀完一個 ↑。
    fn feed_escape(&mut self, b: u8) -> bool {
        self.esc.push(b);
        let done = match self.esc.get(1) {
            Some(b'[') => self.esc.len() > 2 && (0x40..=0x7e).contains(&b),
            Some(b'O') => self.esc.len() > 2,
            _ => true,
        };
        if done {
            if let Some(id) = paste_start_id(&self.esc) {
                self.paste = Some((id, Vec::new()));
            }
            let up = matches!(self.esc.as_slice(), b"\x1b[A" | b"\x1bOA");
            self.esc.clear();
            return up;
        }
        false
    }

    fn feed_paste(&mut self, b: u8) {
        let Some((_, buf)) = self.paste.as_mut() else { return };
        buf.push(b);
        if buf.ends_with(PASTE_END.as_bytes()) {
            buf.truncate(buf.len() - PASTE_END.len());
            let Some((id, raw)) = self.paste.take() else { return };
            if raw.is_empty() {
                return;
            }
            // 貼上含不合法位元組：整段成為一個不合法項目（D-185 做法 5）。
            match String::from_utf8(raw) {
                Ok(text) => self.items.push(Item::Paste(PasteItem { id, text: text.replace("\r\n", "\n").replace('\r', "\n") })),
                Err(e) => self.items.push(Item::Invalid(e.into_bytes())),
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

    /// 送出的一行。貼上處理一行只認一組標記：給第一段要折疊的貼上，其餘以純文字併入。
    fn submit_text(&self) -> String {
        let paste = |long: bool| self.items.iter().position(|i| matches!(i, Item::Paste(p) if !long || is_oversized(&p.text)));
        let marked = paste(true).or_else(|| paste(false));
        let mut out = String::new();
        for (i, item) in self.items.iter().enumerate() {
            match item {
                Item::Char(c) => out.push(*c),
                Item::Paste(p) if marked == Some(i) => out.push_str(&format!("{}{}{PASTE_END}", tagged_start(p.id), p.text)),
                Item::Paste(p) => out.push_str(&p.text),
                Item::Invalid(_) => out.push(INVALID_SHOWN),
            }
        }
        out.push('\n');
        out
    }

    /// 尚未送出的內容，還原成可再次 `feed` 的位元組（交回 `stdin_gate` pending）。
    /// 不合法位元組原樣保留（D-185 做法 7）；貼上編號一併保留（重播不重新配號）。
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for item in &self.items {
            match item {
                Item::Char(c) => out.extend_from_slice(c.to_string().as_bytes()),
                Item::Paste(p) => out.extend_from_slice(format!("{}{}{PASTE_END}", tagged_start(p.id), p.text).as_bytes()),
                Item::Invalid(b) => out.extend_from_slice(b),
            }
        }
        if let Some((id, buf)) = &self.paste {
            out.extend_from_slice(tagged_start(*id).as_bytes());
            out.extend_from_slice(buf);
        }
        out.extend_from_slice(&self.partial);
        out.extend_from_slice(&self.esc);
        out
    }

    /// 顯示用文字（見 [`shown_text`]）與游標。
    pub fn display(&self) -> Shown {
        let text = shown_text(&self.items);
        Shown { caret: text.len(), text }
    }

    /// 重播 pending：已按 Enter 的行（排隊中）與打到一半的行，各佔一行。
    /// `_width`：一個畫面列的欄數，游標移動（下一步）依它折行。
    pub fn replay(bytes: &[u8], _width: usize) -> Shown {
        let mut editor = Self::default();
        // Ctrl+D 只在閒置的空行有意義。
        let mut rest: Vec<u8> = bytes.iter().copied().filter(|&b| b != 0x04).collect();
        let mut out = String::new();
        while let Fed::Line(line) = editor.feed(&rest) {
            out.push_str(&line.shown);
            out.push('\n');
            rest = line.rest;
        }
        let draft = editor.display();
        let caret = out.len() + draft.caret;
        out.push_str(&draft.text);
        Shown { text: out, caret }
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod utf8_tests;
