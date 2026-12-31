//! 帶樣式的文字與依顯示寬度折行。

use oh_my_moda_ui::theme::Style;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// 一段樣式相同的文字。
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Span {
    pub text: String,
    pub style: Style,
}

pub(super) type Row = Vec<Span>;

/// Tab 停在這個數字的倍數（與 Claude Code 相同）。
const TAB: usize = 8;

pub(super) fn span(text: &str, style: Style) -> Span {
    Span { text: text.to_string(), style }
}

/// 接在 `row` 後面；樣式相同就併入最後一段。
pub(super) fn push(row: &mut Row, text: &str, style: Style) {
    match row.last_mut() {
        _ if text.is_empty() => {}
        Some(last) if last.style == style => last.text.push_str(text),
        _ => row.push(span(text, style)),
    }
}

/// 依序切出畫面上的字（含其後的組合字元）與寬度；折行不會切開它們。Tab 由呼叫端先換成空白。
fn graphemes(text: &str) -> impl Iterator<Item = (&str, usize)> {
    text.graphemes(true).map(|g| {
        let mut chars = g.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => (g, c.width().unwrap_or(0)),
            // 組合 emoji、U+FE0F 等要看整串才知道寬度。
            _ => (g, g.width()),
        }
    })
}

/// 單行文字的顯示寬度。
pub(super) fn width(text: &str) -> usize {
    if text.bytes().all(|b| matches!(b, b' '..=b'~')) {
        return text.len();
    }
    graphemes(text).map(|(_, cells)| cells).sum()
}

pub(super) fn row_width(row: &[Span]) -> usize {
    row.iter().map(|s| width(&s.text)).sum()
}

/// 不可折斷的片段（一個英文單字、網址或一個中文字）、一串空白或換行。
struct Piece<'a> {
    text: &'a str,
    width: usize,
    /// 不能與前一個片段分開（同一個單字的樣式不同，或組合 emoji）。
    joined: bool,
}

/// 依序切出 `text` 的片段。
fn pieces(text: &[Span]) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    // 前一個字：全形字的前後都可以換列，其餘只能在空白處。
    let (mut wide, mut space, mut connector) = (false, true, false);
    for Span { text, .. } in text {
        let mut rest = text.as_str();
        while let Some(first) = rest.chars().next() {
            let ascii = ascii_word(rest);
            let (len, cells, joined);
            if ascii > 0 {
                (len, cells, joined) = (ascii, ascii, !space && (!wide || connector));
                (wide, space, connector) = (false, false, false);
            } else if first == ' ' {
                len = rest.bytes().position(|b| b != b' ').unwrap_or(rest.len());
                (cells, joined) = (len, false);
                (wide, space, connector) = (false, true, false);
            } else if first == '\n' {
                (len, cells, joined) = (1, 0, false);
                (wide, space, connector) = (false, true, false);
            } else {
                let (grapheme, width) = graphemes(rest).next().unwrap_or((rest, 0));
                (len, cells) = (grapheme.len(), width);
                let attached = cells == 0 || connector;
                joined = !space && (attached || (cells == 1 && !wide));
                wide = if attached { wide } else { cells == 2 };
                (space, connector) = (false, grapheme.ends_with('\u{200d}'));
            }
            out.push(Piece { text: &rest[..len], width: cells, joined });
            rest = &rest[len..];
        }
    }
    out
}

/// 開頭有幾個 ASCII 字；最後一個後面接組合字元時不算在內。
fn ascii_word(text: &str) -> usize {
    let len = text.bytes().position(|b| !b.is_ascii_graphic()).unwrap_or(text.len());
    let combined = text[len..].chars().next().is_some_and(|c| !c.is_ascii() && c.width().unwrap_or(0) == 0);
    if combined { len.saturating_sub(1) } else { len }
}

/// 不可折斷的最長片段的寬度。
pub(super) fn longest_word(text: &[Span]) -> usize {
    let (mut longest, mut current) = (0, 0);
    for p in pieces(text) {
        current = if p.joined { current + p.width } else { p.width };
        if !p.text.starts_with([' ', '\n']) {
            longest = longest.max(current);
        }
    }
    longest
}

/// 折成寬度不超過 `width` 的列；`\n` 一律換列，列尾的空白不顯示。
pub(super) fn wrap(text: &[Span], width: usize) -> Vec<Row> {
    let mut rows = fill(text, width);
    for row in &mut rows {
        while let Some(last) = row.last_mut() {
            last.text.truncate(last.text.trim_end_matches(' ').len());
            if !last.text.is_empty() {
                break;
            }
            row.pop();
        }
    }
    rows
}

/// 折一行程式碼：與文字相同，但保留列尾的空白。
pub(super) fn wrap_code(text: &str, style: Style, width: usize) -> Vec<Row> {
    fill(&expand_tabs(vec![span(text, style)]), width)
}

/// 只在空白處換列；一段沒有空白的文字（中文也是）整段移到下一列，超過整列寬度才切開。
/// 剛好在列尾換列的那個空白不顯示（與 Claude Code 相同）。
fn fill(text: &[Span], width: usize) -> Vec<Row> {
    let mut filler = Filler { width: width.max(2), rows: Vec::new(), row: Row::new(), col: 0 };
    let mut word = Vec::new();
    for Span { text, style } in text {
        let mut rest = text.as_str();
        while let Some(at) = rest.find([' ', '\n']) {
            word.push((&rest[..at], *style));
            filler.word(&mut word);
            if rest[at..].starts_with(' ') {
                filler.space(*style);
            } else {
                filler.new_row();
            }
            rest = &rest[at + 1..];
        }
        word.push((rest, *style));
    }
    filler.word(&mut word);
    filler.new_row();
    filler.rows
}

/// 折行的進行狀態；`col` 是目前這一列的寬度。
struct Filler {
    width: usize,
    rows: Vec<Row>,
    row: Row,
    col: usize,
}

impl Filler {
    fn new_row(&mut self) {
        self.rows.push(std::mem::take(&mut self.row));
        self.col = 0;
    }

    fn space(&mut self, style: Style) {
        if self.col < self.width {
            push(&mut self.row, " ", style);
            self.col += 1;
        } else {
            self.new_row();
        }
    }

    /// 放入兩個空白之間的文字，並清空 `word`。
    fn word(&mut self, word: &mut Vec<(&str, Style)>) {
        let cells: usize = word.iter().map(|(text, _)| width(text)).sum();
        let left = self.width.saturating_sub(self.col);
        if cells > left {
            // 放在這一列會比從下一列開始多折一次時，從下一列開始。
            let here = (cells - left).div_ceil(self.width);
            if self.col > 0 && (cells <= self.width || cells.div_ceil(self.width) - 1 < here) {
                self.new_row();
            }
        }
        for (text, style) in word.drain(..) {
            let cells = width(text);
            if self.col + cells <= self.width {
                push(&mut self.row, text, style);
                self.col += cells;
            } else {
                self.split(text, style);
            }
        }
    }

    /// 超過整列寬度的文字逐字放入。
    fn split(&mut self, text: &str, style: Style) {
        for (grapheme, cells) in graphemes(text) {
            if self.col > 0 && self.col + cells > self.width {
                self.new_row();
            }
            push(&mut self.row, grapheme, style);
            self.col += cells;
        }
    }
}

/// 把 Tab 換成空白，停在 [`TAB`] 的倍數；欄數從每一行的內容開頭算起。
pub(super) fn expand_tabs(text: Row) -> Row {
    if !text.iter().any(|s| s.text.contains('\t')) {
        return text;
    }
    let (mut out, mut col) = (Row::new(), 0);
    for Span { text, style } in &text {
        for part in text.split_inclusive(['\t', '\n']) {
            let body = part.trim_end_matches(['\t', '\n']);
            push(&mut out, body, *style);
            col += width(body);
            if part.ends_with('\t') {
                let spaces = TAB - col % TAB;
                push(&mut out, &" ".repeat(spaces), *style);
                col += spaces;
            } else if part.ends_with('\n') {
                push(&mut out, "\n", *style);
                col = 0;
            }
        }
    }
    out
}
