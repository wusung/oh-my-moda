//! 移除模型文字中的終端控制字元與控制序列（D-181；與 Claude Code 相同，直接移除而不轉寫）。
//!
//! 只用於終端顯示：輸出不是終端、JSON 輸出、會話紀錄與複製的內容一律使用原文。
//! 等待使用者決定的提示改用 [`crate::prompt_text`]，讓使用者看得到控制字元。
//! 程式自己的顏色在過濾之後才加上。

use std::borrow::Cow;
use std::io::IsTerminal;

use crate::prompt_text::is_terminal_control;

/// 字串序列（OSC、DCS、SOS、PM、APC）的長度上限；未結束的序列最多吞掉這麼多字元。
const MAX_STRING: usize = 4096;
/// CSI 參數的長度上限。
const MAX_CSI: usize = 256;

/// 過濾器在序列中的位置；數字是序列已吞掉的字元數。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum State {
    #[default]
    Text,
    /// ESC 之後。
    Escape,
    /// ESC 加中間字元（例如 `ESC ( B`）之後。
    Intermediate,
    Csi(usize),
    /// OSC、DCS、SOS、PM、APC 的內容。
    String(usize),
}

/// 有狀態的過濾器：逐段輸出時沿用同一個，序列切在任何位置結果都相同。
#[derive(Clone, Debug, Default)]
pub struct TerminalFilter {
    state: State,
    /// [`Self::push_bytes`] 上一段結尾不完整的 UTF-8 字元。
    partial: Vec<u8>,
}

impl TerminalFilter {
    /// 過濾下一段文字，回傳可輸出到終端的部分。
    pub fn push(&mut self, text: &str) -> String {
        text.chars().filter(|c| self.keep(*c)).collect()
    }

    /// 同 [`Self::push`]，輸入為位元組；多位元組字元可以切在兩段之間，無效的 UTF-8 顯示為 U+FFFD。
    pub fn push_bytes(&mut self, bytes: &[u8]) -> String {
        let mut data = std::mem::take(&mut self.partial);
        data.extend_from_slice(bytes);
        if let Some(chunk) = data.utf8_chunks().last() {
            let tail = chunk.invalid();
            // `error_len` 為 `None` 表示結尾只是還沒收完，不是無效。
            if std::str::from_utf8(tail).is_err_and(|e| e.error_len().is_none()) {
                self.partial = tail.to_vec();
            }
        }
        data.truncate(data.len() - self.partial.len());
        self.push(&String::from_utf8_lossy(&data))
    }

    /// 更新狀態，並回傳 `c` 是否為要顯示的字元。
    fn keep(&mut self, c: char) -> bool {
        // 換行結束任何序列；ESC、C1 開始新的序列；CAN、SUB 取消序列。
        let next = match c {
            '\n' | '\u{18}' | '\u{1a}' => Some(State::Text),
            '\x1b' => Some(State::Escape),
            '\u{9b}' => Some(State::Csi(0)),
            '\u{90}' | '\u{98}' | '\u{9d}'..='\u{9f}' => Some(State::String(0)),
            '\u{80}'..='\u{9f}' => Some(State::Text),
            _ => None,
        };
        if let Some(next) = next {
            self.state = next;
            return c == '\n';
        }
        let (state, in_sequence) = match (self.state, c) {
            (State::Text, _) => (State::Text, false),
            (State::String(_), '\x07') => (State::Text, true),
            (State::String(n), _) if n < MAX_STRING => (State::String(n + 1), true),
            (State::String(_), _) => (State::Text, false),
            // 終端在 ESC、CSI 序列中遇到其他控制字元時照樣執行並繼續該序列；這裡只略過控制字元。
            (state, c) if c != '\t' && c.is_ascii_control() => (state, true),
            (State::Escape, '[') => (State::Csi(0), true),
            (State::Escape, ']' | 'P' | 'X' | '^' | '_') => (State::String(0), true),
            (State::Escape | State::Intermediate, ' '..='/') => (State::Intermediate, true),
            (State::Escape | State::Intermediate, '0'..='~') => (State::Text, true),
            (State::Csi(n), ' '..='?') if n < MAX_CSI => (State::Csi(n + 1), true),
            (State::Csi(_), '@'..='~') => (State::Text, true),
            // 序列中不該出現的字元：序列到此為止，該字元屬於正常文字。
            _ => (State::Text, false),
        };
        self.state = state;
        !in_sequence && !is_terminal_control(c)
    }
}

/// 移除一段完整文字中的控制字元與控制序列；CRLF 變成 LF。
pub fn strip_terminal_controls(text: &str) -> String {
    TerminalFilter::default().push(text)
}

/// 要印到 stdout 的模型文字：stdout 是終端時過濾，否則維持原文。
pub fn for_stdout(text: &str) -> Cow<'_, str> {
    filter_if(std::io::stdout().is_terminal(), text)
}

/// 要印到 stderr 的模型文字：stderr 是終端時過濾，否則維持原文。
pub fn for_stderr(text: &str) -> Cow<'_, str> {
    filter_if(std::io::stderr().is_terminal(), text)
}

fn filter_if(on_terminal: bool, text: &str) -> Cow<'_, str> {
    if on_terminal { Cow::Owned(strip_terminal_controls(text)) } else { Cow::Borrowed(text) }
}

#[cfg(test)]
mod tests;
