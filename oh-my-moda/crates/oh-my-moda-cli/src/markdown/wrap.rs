//! 帶樣式的文字與依顯示寬度折行。

use oh_my_moda_ui::theme::Style;
use std::borrow::Cow;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// 一段樣式相同的文字。
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Span {
    pub text: String,
    pub style: Style,
}

pub(super) type Row = Vec<Span>;

/// 程式碼的 Tab 停在這個數字的倍數（與 Claude Code 相同）。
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
    style: Style,
    width: usize,
    /// 不能與前一個片段分開（同一個單字的樣式不同，或組合 emoji）。
    joined: bool,
}

/// 依序切出 `text` 的片段。
fn pieces(text: &[Span]) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    // 前一個字：全形字的前後都可以換列，其餘只能在空白處。
    let (mut wide, mut space, mut connector) = (false, true, false);
    for Span { text, style } in text {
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
            out.push(Piece { text: &rest[..len], style: *style, width: cells, joined });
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

/// 折成寬度不超過 `width` 的列；`\n` 一律換列。優先在空白處換列，折行處的空白不顯示；
/// 中文字之間可以換列，超過整列寬度的單字才會切開。
pub(super) fn wrap(text: &[Span], width: usize) -> Vec<Row> {
    let mut wrapper = Wrapper { width: width.max(2), rows: Vec::new(), row: Row::new(), col: 0, space: None, word: Vec::new(), word_width: 0 };
    for piece in pieces(text) {
        if !piece.joined {
            wrapper.end_word();
        }
        match piece.text.as_bytes()[0] {
            b'\n' => wrapper.new_row(),
            b' ' => wrapper.space = Some(piece),
            _ => {
                wrapper.word_width += piece.width;
                wrapper.word.push(piece);
            }
        }
    }
    wrapper.end_word();
    wrapper.new_row();
    wrapper.rows
}

/// 折行的進行狀態：`word` 是還沒決定放在哪一列的片段，`space` 是它前面的空白。
struct Wrapper<'a> {
    width: usize,
    rows: Vec<Row>,
    row: Row,
    col: usize,
    space: Option<Piece<'a>>,
    word: Vec<Piece<'a>>,
    word_width: usize,
}

impl Wrapper<'_> {
    /// 把 `word` 放進目前這一列，放不下就換列。
    fn end_word(&mut self) {
        if self.word.is_empty() {
            return;
        }
        let gap = self.space.as_ref().map_or(0, |s| s.width);
        if self.col > 0 && self.col + gap + self.word_width > self.width {
            self.new_row();
        }
        let space = self.space.take();
        let mut word = std::mem::take(&mut self.word);
        for piece in space.iter().chain(&word) {
            if self.col + piece.width <= self.width {
                push(&mut self.row, piece.text, piece.style);
                self.col += piece.width;
            } else {
                self.split(piece);
            }
        }
        word.clear();
        self.word = word;
        self.word_width = 0;
    }

    /// 超過整列寬度的片段逐字放入。
    fn split(&mut self, piece: &Piece) {
        for (grapheme, cells) in graphemes(piece.text) {
            if self.col > 0 && self.col + cells > self.width {
                self.new_row();
            }
            push(&mut self.row, grapheme, piece.style);
            self.col += cells;
        }
    }

    /// 結束這一列；列尾的空白不顯示。
    fn new_row(&mut self) {
        self.space = None;
        self.col = 0;
        self.rows.push(std::mem::take(&mut self.row));
    }
}

/// 折一行程式碼：保留空白，在空白處換列；超過整列寬度的字才切開。剛好在列尾換列的那個空白不顯示。
pub(super) fn wrap_code(text: &str, style: Style, width: usize) -> Vec<Row> {
    let width = width.max(2);
    let text = expand_tabs(text);
    let (mut rows, mut row, mut col) = (Vec::new(), String::new(), 0);
    for (i, word) in text.split(' ').enumerate() {
        if i > 0 {
            if col < width {
                row.push(' ');
                col += 1;
            } else {
                rows.push(std::mem::take(&mut row));
                col = 0;
            }
        }
        let cells = self::width(word);
        if col + cells <= width {
            row.push_str(word);
            col += cells;
            continue;
        }
        // 放在這一列會比從下一列開始多折一次時，從下一列開始。
        let here = (cells - (width - col)).div_ceil(width);
        if col > 0 && (cells <= width || cells.div_ceil(width) - 1 < here) {
            rows.push(std::mem::take(&mut row));
            col = 0;
        }
        for (grapheme, cells) in graphemes(word) {
            if col > 0 && col + cells > width {
                rows.push(std::mem::take(&mut row));
                col = 0;
            }
            row.push_str(grapheme);
            col += cells;
        }
    }
    rows.push(row);
    rows.iter().map(|r| if r.is_empty() { Row::new() } else { vec![span(r, style)] }).collect()
}

fn expand_tabs(text: &str) -> Cow<'_, str> {
    if !text.contains('\t') {
        return Cow::Borrowed(text);
    }
    let (mut out, mut col) = (String::new(), 0);
    for (i, part) in text.split('\t').enumerate() {
        if i > 0 {
            let spaces = TAB - col % TAB;
            out.push_str(&" ".repeat(spaces));
            col += spaces;
        }
        out.push_str(part);
        col += width(part);
    }
    Cow::Owned(out)
}
