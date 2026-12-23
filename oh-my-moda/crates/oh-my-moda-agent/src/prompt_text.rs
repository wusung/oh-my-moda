//! 把不可信文字（模型、工具、設定檔、repo、路徑）轉成可安全放進提示的內容（D-180）。
//!
//! 使用者依提示決定是否放行，提示必須讓人看到真正的內容：
//! - 控制、雙向與隱形字元改以 `\x1b`、`\u{202e}` 這種看得見的寫法顯示；
//! - 多行內容完整顯示，第二行起縮排；
//! - 依終端寬度自行折行並縮排，終端不會自動換行，內容因此到不了行首、無法冒充另一個提示。
//!
//! 只用於顯示；執行、規則比對與紀錄一律使用原文。

use std::io::IsTerminal;

/// 續行的縮排。
pub const INDENT: &str = "    ";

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
pub(crate) fn is_invisible(c: char) -> bool {
    matches!(c,
        '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{17b4}' | '\u{17b5}'
        | '\u{180b}'..='\u{180f}' | '\u{200b}'..='\u{200f}' | '\u{2060}'..='\u{206f}' | '\u{3164}'
        | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fffb}' | '\u{1bca0}'..='\u{1bca3}'
        | '\u{1d173}'..='\u{1d17a}' | '\u{e0000}'..='\u{e0fff}')
}

/// 回傳 `label` 接上可安全顯示的 `untrusted`。`label` 是程式自己的文字，原樣輸出。
/// stdout、stderr 都不是終端時不折行（例如 `purge` 的輸出導向檔案）。
pub fn prompt_text(label: &str, untrusted: &str) -> String {
    fold(label, untrusted, width())
}

/// 同 [`prompt_text`]，但固定只有一行（選單項目）：換行顯示為 `\x0a`，放不下的部分以 `...` 代替。
pub fn prompt_line(label: &str, untrusted: &str) -> String {
    one_line(label, untrusted, width())
}

/// 一個欄位：同 [`prompt_text`]，但換行顯示為 `\x0a`，續行比 [`INDENT`] 多縮一層，
/// 因此以 `INDENT` 開頭的列一定是新欄位。
pub fn prompt_field(label: &str, untrusted: &str) -> String {
    let rows = fold_rows(label, &untrusted.replace('\n', r"\x0a"), &INDENT.repeat(2), width());
    rows.into_iter().map(|row| row.text).collect::<Vec<_>>().join("\n")
}

/// 終端寬度；stdout、stderr 都不是終端時不限寬度。
pub fn width() -> usize {
    let on_terminal = std::io::stdout().is_terminal() || std::io::stderr().is_terminal();
    if on_terminal { crate::tool_render::terminal_width() } else { usize::MAX }
}

fn one_line(label: &str, untrusted: &str, width: usize) -> String {
    const MORE: &str = "...";
    let text = untrusted.replace('\n', r"\x0a");
    let shown = fold(label, &text, width);
    if !shown.contains('\n') {
        return shown;
    }
    let shown = fold(label, &text, width.saturating_sub(MORE.len()));
    shown.split('\n').next().unwrap_or_default().to_string() + MORE
}

fn fold(label: &str, untrusted: &str, width: usize) -> String {
    let rows = fold_rows(label, untrusted, INDENT, width);
    rows.into_iter().map(|row| row.text).collect::<Vec<_>>().join("\n")
}

/// 折行後的一列。
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Row {
    pub text: String,
    /// 這一列用掉的 `untrusted` 字元數，包含結束這一列的換行。
    pub chars: usize,
}

/// 把可安全顯示的 `untrusted` 接在 `prefix` 之後並折行；第二列起以 `indent` 開頭。
/// `prefix` 原樣放在第一列，必須是程式自己的文字或已轉換過的內容。
pub(crate) fn fold_rows(prefix: &str, untrusted: &str, indent: &str, width: usize) -> Vec<Row> {
    let mut col = columns(prefix.rsplit('\n').next().unwrap_or_default());
    let mut rows = Vec::new();
    let mut row = Row { text: prefix.to_string(), chars: 0 };
    for c in untrusted.chars() {
        // 一般 ASCII 佔大多數且必定原樣顯示、佔一欄，不逐字配置字串。
        if matches!(c, ' '..='~') && (col < width || col <= indent.len()) {
            row.text.push(c);
            row.chars += 1;
            col += 1;
            continue;
        }
        let shown = visible(c);
        let mut end = shown.chars().fold(col, advance);
        if c == '\n' || (end > width && col > indent.len()) {
            row.chars += usize::from(c == '\n');
            rows.push(std::mem::replace(&mut row, Row { text: indent.to_string(), chars: 0 }));
            col = indent.len();
            if c == '\n' {
                continue;
            }
            end = shown.chars().fold(col, advance);
        }
        row.text.push_str(&shown);
        row.chars += 1;
        col = end;
    }
    rows.push(row);
    rows
}

/// 單行文字在終端佔用的欄數。
pub(crate) fn columns(line: &str) -> usize {
    line.chars().fold(0, advance)
}

/// 工具標頭用：與提示相同的寫法，但不折行；換行顯示為 `\x0a`。
pub(crate) fn visible_inline(untrusted: &str) -> String {
    untrusted.replace('\n', r"\x0a").chars().map(visible).collect()
}

fn visible(c: char) -> String {
    match c {
        c if !is_terminal_control(c) && !is_invisible(c) => c.to_string(),
        c if (c as u32) < 0xa0 => format!("\\x{:02x}", c as u32),
        c => format!("\\u{{{:x}}}", c as u32),
    }
}

/// 在第 `col` 欄印出 `c` 之後的欄位。非 ASCII 至少算兩格：emoji 變體與 ambiguous 字元的寬度
/// 因終端而異，低估會讓終端自動換行，高估只是提早折行。
pub(crate) fn advance(col: usize, c: char) -> usize {
    match c {
        '\t' => (col / 8 + 1) * 8,
        c if c.is_ascii() => col + 1,
        c => col + console::measure_text_width(c.encode_utf8(&mut [0; 4])).max(2),
    }
}

#[cfg(test)]
mod tests;
