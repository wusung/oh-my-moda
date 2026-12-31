//! 會讓畫面與實際內容不同的字元。提示的顯示（D-180）與唯讀命令的判定（D-172）共用這一份定義。

/// 不得原樣輸出到終端的字元：換行與 Tab 以外的 C0、DEL、C1、雙向控制、行／段分隔與 BOM。
pub fn is_terminal_control(c: char) -> bool {
    match c {
        '\n' | '\t' => false,
        '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}' => true,
        _ => c.is_control(),
    }
}

/// 看不見的字元（Unicode Default_Ignorable_Code_Point，另加行間註解 U+FFF9～U+FFFB）。
/// emoji 常用的 U+FE00～U+FE0F 除外。零寬連接符等在一般輸出屬正常內容，因此只在提示中轉換。
pub fn is_invisible(c: char) -> bool {
    matches!(c,
        '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{17b4}' | '\u{17b5}'
        | '\u{180b}'..='\u{180f}' | '\u{200b}'..='\u{200f}' | '\u{2060}'..='\u{206f}' | '\u{3164}'
        | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fffb}' | '\u{1bca0}'..='\u{1bca3}'
        | '\u{1d173}'..='\u{1d17a}' | '\u{e0000}'..='\u{e0fff}')
}

/// 提示中會改以 `\x1b`、`\u{202e}` 這種寫法顯示的字元。
pub fn is_hidden(c: char) -> bool {
    is_terminal_control(c) || is_invisible(c)
}

/// 把 [`is_hidden`] 的字元與換行、Tab 換成空白，並去掉頭尾空白（REQ-096 FR-096-02）。
pub fn without_hidden(text: &str) -> String {
    let shown: String = text
        .chars()
        .map(|c| if is_hidden(c) || c.is_control() { ' ' } else { c })
        .collect();
    shown.trim().to_string()
}

#[cfg(test)]
mod tests;
