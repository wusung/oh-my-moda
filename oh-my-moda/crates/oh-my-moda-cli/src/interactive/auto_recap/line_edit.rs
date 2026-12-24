//! 焦點監看期間的最小行編輯（REQ-092）。
//!
//! 監看時 ICANON／ECHO 關閉，核心行規不處理輸入；為了讓使用者照常打字、
//! Backspace 可刪，本模組代行：可列印字元回顯、Backspace／Ctrl+U／Ctrl+W 刪除、
//! Enter 送出整行、空行 Ctrl+D＝EOF；方向鍵等 ESC 序列略過；bracketed paste
//! 開頭（`ESC [ 200 ~`）則把目前內容與剩餘位元組原樣交回一般讀行（貼上處理不變）。

/// 一次 `feed` 的結果。
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Fed {
    /// 尚未完成一行。
    Pending,
    /// 完成一行（含結尾 `\n`）；其後若還有位元組一併附上（依序存入 pending）。
    Line(Vec<u8>),
    /// 空行按 Ctrl+D。
    Eof,
    /// 遇到貼上：目前內容＋剩餘位元組原樣交回。
    Handover(Vec<u8>),
}

const PASTE_START: &[u8] = b"\x1b[200~";

#[derive(Default)]
pub(crate) struct LineEdit {
    chars: Vec<char>,
    partial: Vec<u8>,
}

impl LineEdit {
    /// 目前是否沒有任何輸入。
    pub(crate) fn is_empty(&self) -> bool {
        self.chars.is_empty() && self.partial.is_empty()
    }

    /// Ctrl+C（PromptSigint 已印提示）：清掉目前這一行。
    pub(crate) fn clear(&mut self) {
        self.chars.clear();
        self.partial.clear();
    }

    /// 餵入位元組，`echo` 收集要寫到終端的回顯。
    pub(crate) fn feed(&mut self, bytes: &[u8], echo: &mut String) -> Fed {
        let mut i = 0;
        while i < bytes.len() {
            let b = bytes[i];
            if !self.partial.is_empty() || b >= 0x80 {
                self.partial.push(b);
                if let Ok(s) = std::str::from_utf8(&self.partial) {
                    let c = s.chars().next().unwrap_or('\u{fffd}');
                    self.partial.clear();
                    self.push(c, echo);
                } else if self.partial.len() >= 4 {
                    self.partial.clear();
                }
                i += 1;
                continue;
            }
            match b {
                b'\n' | b'\r' => {
                    echo.push('\n');
                    let mut line = self.text().into_bytes();
                    line.push(b'\n');
                    line.extend_from_slice(&bytes[i + 1..]);
                    self.clear();
                    return Fed::Line(line);
                }
                0x04 if self.is_empty() => return Fed::Eof,
                0x7f | 0x08 => self.erase(1, echo),
                0x15 => self.erase(self.chars.len(), echo),
                0x17 => self.erase(self.word_len(), echo),
                0x1b if bytes[i..].starts_with(PASTE_START) => {
                    let mut out = self.text().into_bytes();
                    out.extend_from_slice(&bytes[i..]);
                    self.clear();
                    return Fed::Handover(out);
                }
                0x1b => {
                    i = skip_escape(bytes, i);
                    continue;
                }
                b'\t' => self.push('\t', echo),
                0x20..=0x7e => self.push(b as char, echo),
                _ => {}
            }
            i += 1;
        }
        Fed::Pending
    }

    /// 目前的內容，含未完成的 UTF-8 字元。
    pub(crate) fn to_bytes(&self) -> Vec<u8> {
        [self.text().as_bytes(), &self.partial].concat()
    }

    fn text(&self) -> String {
        self.chars.iter().collect()
    }

    fn push(&mut self, c: char, echo: &mut String) {
        self.chars.push(c);
        echo.push(c);
    }

    fn erase(&mut self, n: usize, echo: &mut String) {
        for _ in 0..n {
            let Some(c) = self.chars.pop() else { break };
            let w = char_cols(c);
            echo.push_str(&"\x08".repeat(w));
            echo.push_str(&" ".repeat(w));
            echo.push_str(&"\x08".repeat(w));
        }
    }

    /// Ctrl+W：結尾空白＋前一個詞。
    fn word_len(&self) -> usize {
        let spaces = self.chars.iter().rev().take_while(|c| c.is_whitespace()).count();
        let word = self.chars.iter().rev().skip(spaces).take_while(|c| !c.is_whitespace()).count();
        spaces + word
    }
}

/// 略過一個 ESC 序列（CSI `ESC [ … final`、SS3 `ESC O x`、單獨 ESC），回傳下一個索引。
fn skip_escape(bytes: &[u8], i: usize) -> usize {
    match bytes.get(i + 1) {
        Some(b'[') => {
            let mut j = i + 2;
            while j < bytes.len() && !(0x40..=0x7e).contains(&bytes[j]) {
                j += 1;
            }
            (j + 1).min(bytes.len())
        }
        Some(b'O') => (i + 3).min(bytes.len()),
        _ => i + 1,
    }
}

/// 終端欄寬：東亞寬字元與常見 emoji 佔 2 欄，其餘 1 欄。
pub(crate) fn char_cols(c: char) -> usize {
    let u = c as u32;
    let wide = matches!(u,
        0x1100..=0x115F | 0x2E80..=0x303E | 0x3041..=0x33FF | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF | 0xA000..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF
        | 0xFE30..=0xFE4F | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1F64F | 0x1F900..=0x1F9FF | 0x20000..=0x3FFFD);
    if wide { 2 } else { 1 }
}

#[cfg(test)]
mod tests;
