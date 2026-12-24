//! 外部來源的文字印到終端機前的跳脫：設定檔、外掛清單等內容不得改寫畫面或偽造輸出。

/// 不得原樣印出的字元：控制字元（C0、DEL、C1，含換行）、改變文字方向的字元、行／段分隔與 BOM。
pub fn is_unprintable(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}')
}

/// 把 [`is_unprintable`] 的字元換成 `\n`、`\u{1b}` 之類的寫法，結果一定是單行。
pub fn printable(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if is_unprintable(c) {
            out.extend(c.escape_default());
        } else {
            out.push(c);
        }
    }
    out
}

/// 序列化成單行 JSON，字串中 [`is_unprintable`] 的字元一律寫成 `\uXXXX`；解析後的值不變。
/// 字串的結果也是合法的 YAML 雙引號字串。
pub fn printable_json(value: &impl serde::Serialize) -> serde_json::Result<String> {
    let json = serde_json::to_string(value)?;
    // 這些字元只會出現在字串內，而且都在 BMP。
    let escape = |c: char| if is_unprintable(c) { format!("\\u{:04x}", u32::from(c)) } else { c.to_string() };
    Ok(json.chars().map(escape).collect())
}

#[cfg(test)]
mod tests;
