//! 對話區與底部區的樣式（REQ-315 FR-315-02～05）。
//!
//! 使用者訊息只由 [`user_message`] 呈現：即時輸入、排隊後送出與 `--resume` 重播共用；
//! 排隊區（FR-308-02）以同樣的 [`user_rows`]、[`user_row`] 呈現，文字改為次要色。顏色來自 [`oh_my_moda_ui::theme`]。

use crate::render;
use oh_my_moda_agent::terminal_text::strip_terminal_controls;
use oh_my_moda_config::settings::PermissionMode;
use oh_my_moda_ui::theme::{Color, ColorDepth, Style};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthChar;

/// 使用者訊息的前綴（FR-207-02）。
pub const USER_PREFIX: &str = "❯ ";
/// 後續列的縮排，與前綴同寬。
const INDENT: &str = "  ";
const VARIATION: char = '\u{fe0f}';

/// 互動畫面的顏色能力；stdin 或 stdout 不是終端時沒有樣式。
pub fn depth() -> ColorDepth {
    if render::interactive() { ColorDepth::for_stdout() } else { ColorDepth::None }
}

pub(crate) fn paint(color: Color, text: &str, depth: ColorDepth) -> String {
    Style { foreground: Some(color), ..Style::default() }.paint(text, depth)
}

/// 使用者訊息：`❯ ` 開頭，後續列縮排兩格，每列的底色填滿終端寬度。沒有結尾換行。
pub fn user_message(text: &str, cols: usize, depth: ColorDepth) -> String {
    let rows = user_rows(text, cols);
    rows.iter().map(|row| user_row(row, Color::MessageText, depth)).collect::<Vec<_>>().join("\n")
}

/// 替 [`user_rows`] 的一列加上樣式，文字用 `color`。
pub(crate) fn user_row(row: &str, color: Color, depth: ColorDepth) -> String {
    let background = Style { background: Some(Color::MessageBackground), ..Style::default() };
    // 寫字之前先以底色清到行尾：不必補空白，也就不會自動換行而多出一列。
    let fill = match background.sgr(depth) {
        sgr if sgr.is_empty() => sgr,
        sgr => format!("{sgr}\x1b[K\x1b[0m"),
    };
    let (head, rest) = row.split_at(if row.starts_with(USER_PREFIX) { USER_PREFIX.len() } else { INDENT.len() });
    let part = |color, text| Style { foreground: Some(color), ..background }.paint(text, depth);
    format!("{fill}{}{}", part(Color::Muted, head), part(color, rest))
}

/// 訊息折成各列，含前綴與縮排，不含樣式，右側留一欄（同 CC）；控制字元先移除（D-181）。
pub(crate) fn user_rows(text: &str, cols: usize) -> Vec<String> {
    let text = strip_terminal_controls(text).replace('\t', "    ");
    let width = cols.saturating_sub(INDENT.len() + 1).max(2);
    let lines = text.split('\n').flat_map(|line| wrap(line, width));
    lines.enumerate().map(|(i, line)| format!("{}{line}", if i == 0 { USER_PREFIX } else { INDENT })).collect()
}

/// 一個字素的欄數。組合 emoji 取各字的總和：有些終端不合併顯示，寧可提早折行也不超出。
fn cells(grapheme: &str) -> usize {
    grapheme.chars().map(|c| if c == VARIATION { 1 } else { c.width().unwrap_or(0) }).sum()
}

/// 一行折成寬度不超過 `width` 的各列：優先在空白處換列，全形字之間可以換列，過長的單字才切開。
fn wrap(line: &str, width: usize) -> Vec<String> {
    let mut rows = vec![String::new()];
    let mut used = 0;
    let mut word: Vec<(&str, usize)> = Vec::new();
    for grapheme in line.graphemes(true) {
        let cells = cells(grapheme);
        if grapheme != " " && cells < 2 {
            word.push((grapheme, cells));
            continue;
        }
        place(&mut rows, &mut used, &mut word, width);
        if grapheme != " " {
            place(&mut rows, &mut used, &mut vec![(grapheme, cells)], width);
        } else if used < width {
            rows.last_mut().expect("至少一列").push(' ');
            used += 1;
        } // 折行處放不下的空白不顯示
    }
    place(&mut rows, &mut used, &mut word, width);
    rows
}

/// 把 `word` 放進最後一列，放不下就換列；比整列還長時逐字素切開。
fn place(rows: &mut Vec<String>, used: &mut usize, word: &mut Vec<(&str, usize)>, width: usize) {
    let total: usize = word.iter().map(|(_, cells)| cells).sum();
    let mut fresh = *used > 0 && *used + total > width;
    for (grapheme, cells) in word.drain(..) {
        if fresh || (*used > 0 && *used + cells > width) {
            rows.push(String::new());
            *used = 0;
            fresh = false;
        }
        rows.last_mut().expect("至少一列").push_str(grapheme);
        *used += cells;
    }
}

/// 進度列：符號與動詞用強調色，括號用次要色。
pub(crate) fn progress(line: &str, depth: ColorDepth) -> String {
    let (verb, detail) = line.split_at(line.find('(').unwrap_or(line.len()));
    format!("{}{}", paint(Color::Accent, verb, depth), paint(Color::Muted, detail, depth))
}

/// 在對話區印出中斷列，並與下一則訊息空一列；逐行輸出的提示符前已有空白列，不再多印。
pub fn show_interrupted(text: &str) {
    println!("{}", interrupted(text, depth()));
    if crate::bottom_bar::active() {
        println!();
    }
}

/// 中斷列。
fn interrupted(text: &str, depth: ColorDepth) -> String {
    Style { italic: true, foreground: Some(Color::Muted), ..Style::default() }.paint(text, depth)
}

/// 錯誤訊息：錯誤色斜體，折行的續列縮排兩格。`text` 須已移除控制字元。沒有結尾換行。
pub fn error_message(text: &str, cols: usize, depth: ColorDepth) -> String {
    let style = Style { italic: true, foreground: Some(Color::Error), ..Style::default() };
    let rows = wrap(text, cols.saturating_sub(INDENT.len() + 1).max(2));
    rows.iter().map(|row| style.paint(row.trim_end(), depth)).collect::<Vec<_>>().join(&format!("\n{INDENT}"))
}

/// 模式列：縮排之後的模式名稱依模式上色，其後為次要色。
pub fn mode_row(mode: PermissionMode, row: &str, depth: ColorDepth) -> String {
    let color = match mode {
        PermissionMode::Manual => Color::Muted,
        PermissionMode::Plan => Color::ModePlan,
        PermissionMode::Accept | PermissionMode::AcceptEdits => Color::ModeAcceptEdits,
        PermissionMode::Auto => Color::ModeAuto,
        PermissionMode::BypassPermissions | PermissionMode::DontAsk => Color::Error,
    };
    let (indent, row) = row.split_at(if row.starts_with(render::MODE_INDENT) { render::MODE_INDENT.len() } else { 0 });
    let name = Some(render::mode_indicator(mode)).filter(|name| row.starts_with(name)).map_or(0, str::len);
    let (name, rest) = row.split_at(name);
    format!("{indent}{}{}", paint(color, name, depth), paint(Color::Muted, rest, depth))
}

#[cfg(test)]
mod tests;
