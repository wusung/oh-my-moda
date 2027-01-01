//! 單行化與依顯示欄數截斷。

use unicode_width::UnicodeWidthChar;

/// 外部內容（模型名稱、外掛說明、MCP 訊息）轉成單行：控制字元與改變排列方向的字元換成空白。
pub(super) fn single_line(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() || matches!(c, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}') { ' ' } else { c })
        .collect()
}

/// 截到最多 `width` 欄，超過時以 `…` 結尾；寬字元不切半。`text` 須已單行化。
pub(super) fn fit(text: &str, width: usize) -> String {
    if columns(text) <= width {
        return text.to_string();
    }
    let Some(room) = width.checked_sub(1) else { return String::new() };
    let mut used = 0;
    let mut out: String = text
        .chars()
        .take_while(|c| {
            used += c.width().unwrap_or(0);
            used <= room
        })
        .collect();
    out.push('…');
    out
}

/// 顯示欄數。逐字元加總，與 [`fit`] 的算法一致。
pub(super) fn columns(text: &str) -> usize {
    text.chars().map(|c| c.width().unwrap_or(0)).sum()
}
