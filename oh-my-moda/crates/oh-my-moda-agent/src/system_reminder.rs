//! 以系統提醒送給模型的文字（REQ-004 FR-004-13）。
//!
//! 內容可能來自 hook 或外部服務：移除控制字元並轉義其中的標記，內容才不會脫離標示範圍。

use crate::prompt_text::is_invisible;
use crate::terminal_text::strip_terminal_controls;

const NAME: &str = "system-reminder";

/// 包成一段系統提醒。
pub(crate) fn wrap(text: &str) -> String {
    format!("<{NAME}>\n{}\n</{NAME}>", escape(&strip_terminal_controls(text)))
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for (i, c) in text.char_indices() {
        match c {
            '<' if is_marker(&text[i + 1..]) => out.push_str("&lt;"),
            _ => out.push(c),
        }
    }
    out
}

/// `<` 之後是否為開始或結束標記；中間的空白與看不見的字元不影響判斷。
fn is_marker(rest: &str) -> bool {
    let mut letters = rest
        .chars()
        .filter(|c| *c != '/' && !c.is_whitespace() && !is_invisible(*c))
        .flat_map(char::to_lowercase);
    NAME.chars().all(|want| letters.next() == Some(want))
}

#[cfg(test)]
mod tests;
