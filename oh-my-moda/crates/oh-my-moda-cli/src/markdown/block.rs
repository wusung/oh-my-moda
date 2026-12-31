//! 逐行的區塊解析與排版。每收到一行就前進一步，輸出已確定的列；已輸出的列之後不會改變。
//!
//! 引用與清單是堆疊（[`Container`]），層數有上限；段落與表格要等結束才能確定，先留在 `held`。

use super::inline;
use super::line::{self, Fence, ListMarker};
use super::number;
use super::table::{self, Align};
use super::wrap::{expand_tabs, push, row_width, span, wrap, wrap_code, Row};
use oh_my_moda_ui::theme::{ColorDepth, Style};
use std::borrow::Cow;

/// 回覆的縮排：第一列接在 `● ` 之後，其餘各列縮排兩格。
const MARGIN: &str = "  ";
/// 引用與清單的一層至少佔幾格。
const LEVEL: usize = 2;
/// 引用與清單最多幾層；更深的符號原樣顯示。
const MAX_LEVELS: usize = 16;
/// 內容至少保留的寬度。
const MIN_WIDTH: usize = 8;

#[derive(Clone, Debug)]
enum Container {
    /// 編號用來分辨前後兩個引用是否同一個。
    Quote(usize),
    Item(Item),
}

#[derive(Clone, Debug)]
struct Item {
    /// 內容在原文的縮排；縮排不足的行不屬於這個項目。
    offset: usize,
    kind: char,
    number: Option<u64>,
    /// 清單由 0 開始。
    from_zero: bool,
    /// 還沒印出的符號，例如 `- `。
    marker: Option<String>,
    marker_width: usize,
}

#[derive(Clone, Debug)]
enum Leaf {
    None,
    Paragraph(Vec<String>),
    Fence { fence: Fence, indent: usize, started: bool },
    /// 以縮排表示的程式碼；`blanks` 是還不確定是否屬於內容的空白行數。
    Indented { blanks: usize },
    Html,
    Table { header: String, aligns: Vec<Align>, rows: Vec<String> },
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Text,
    Heading,
    /// 程式碼：不受清單縮排影響。
    Code,
    Table,
}

/// 前一個區塊。
#[derive(Clone, Debug)]
struct Previous {
    kind: Kind,
    /// 所在的引用。
    quotes: Vec<usize>,
    /// 最內層是清單項目。
    listed: bool,
}

#[derive(Clone, Debug)]
pub(super) struct Blocks {
    width: usize,
    colors: ColorDepth,
    containers: Vec<Container>,
    leaf: Leaf,
    out: Vec<String>,
    /// 已輸出過第一列。
    started: bool,
    previous: Option<Previous>,
    /// 前一個區塊之後有空白行。
    blank: bool,
    /// 目前的項目接續同一個清單：項目之間不空列。
    sibling: bool,
    quotes: usize,
    /// 已收到、還沒輸出的完整行。
    held: String,
}

impl Blocks {
    pub fn new(width: usize, colors: ColorDepth) -> Self {
        Self {
            width,
            colors,
            containers: Vec::new(),
            leaf: Leaf::None,
            out: Vec::new(),
            started: false,
            previous: None,
            blank: false,
            sibling: false,
            quotes: 0,
            held: String::new(),
        }
    }

    pub fn held(&self) -> &str {
        &self.held
    }

    pub fn set_width(&mut self, width: usize) {
        self.width = width;
    }

    /// 把 `text` 當作段落的後半段排版；目前的區塊是表格時回傳空的。
    pub fn paragraph_tail(&self, text: String) -> Vec<String> {
        if matches!(self.leaf, Leaf::Table { .. }) {
            return Vec::new();
        }
        let mut tail = Self::new(self.width, self.colors);
        tail.started = true;
        tail.leaf = Leaf::Paragraph(vec![text]);
        tail.finish();
        tail.take()
    }

    pub fn take(&mut self) -> Vec<String> {
        std::mem::take(&mut self.out)
    }

    pub fn finish(&mut self) {
        self.close_to(0);
        self.held.clear();
    }

    /// 處理一行（不含換行）。
    pub fn line(&mut self, line: &str) {
        self.step(line);
        let marker = |c: &Container| matches!(c, Container::Item(item) if item.marker.is_some());
        if matches!(self.leaf, Leaf::Paragraph(_) | Leaf::Table { .. }) || self.containers.iter().any(marker) {
            self.held.push_str(line);
            self.held.push('\n');
        } else {
            self.held.clear();
        }
    }

    fn step(&mut self, line: &str) {
        let (depth, col, rest) = self.matched(line);
        let inside = depth == self.containers.len();
        if inside && self.verbatim(&rest) {
            return;
        }
        if line::is_blank(&rest) {
            self.close_to(depth);
            self.blank = true;
            return;
        }
        let Some((rest, opened)) = self.open_blocks(depth, col, rest) else { return };
        match &mut self.leaf {
            // 引用、清單內的段落可以省略下一行的符號與縮排。
            Leaf::Paragraph(lines) if !opened => return lines.push(line::trim_end(&rest).to_string()),
            Leaf::Table { rows, .. } if !opened && inside => return rows.push(rest.into_owned()),
            _ => {}
        }
        self.close_to(if opened { self.containers.len() } else { depth });
        // 行首的空白照原樣顯示（與 Claude Code 相同）。
        self.leaf = Leaf::Paragraph(vec![line::trim_end(&rest).to_string()]);
    }

    /// 這一行仍屬於前幾層容器、這些容器的符號佔幾欄，以及其後的內容。
    fn matched<'a>(&self, line: &'a str) -> (usize, usize, Cow<'a, str>) {
        let (mut rest, mut col) = (Cow::Borrowed(line), 0);
        for (depth, container) in self.containers.iter().enumerate() {
            let next = match container {
                Container::Quote(_) => quoted(&rest),
                Container::Item(_) if line::is_blank(&rest) => Some(String::new()),
                Container::Item(item) => {
                    (line::indent(&rest) >= item.offset).then(|| line::strip_indent(&rest, item.offset).into_owned())
                }
            };
            let Some(next) = next else { return (depth, col, rest) };
            col += match container {
                Container::Quote(_) => quote_width(&rest),
                Container::Item(item) => item.offset,
            };
            rest = Cow::Owned(next);
        }
        (self.containers.len(), col, rest)
    }

    /// 程式碼與 HTML 區塊的內容；回傳是否已處理。
    fn verbatim(&mut self, rest: &str) -> bool {
        let blank = line::is_blank(rest);
        match &mut self.leaf {
            Leaf::Fence { fence, indent, started } => {
                if line::indent(rest) < 4 && line::closes_fence(line::trim(rest), fence) {
                    self.leaf = Leaf::None;
                    return true;
                }
                let style = !fence.language;
                let content = line::strip_indent(rest, *indent);
                if !std::mem::replace(started, true) {
                    self.begin(Kind::Code);
                }
                self.code(&content, style);
                true
            }
            Leaf::Indented { blanks } if blank => {
                *blanks += 1;
                true
            }
            Leaf::Indented { blanks } if line::indent(rest) >= 4 => {
                for _ in 0..std::mem::take(blanks) {
                    self.code("", true);
                }
                self.code(&line::strip_indent(rest, 4), true);
                true
            }
            Leaf::Indented { blanks } => {
                self.blank = *blanks > 0;
                self.leaf = Leaf::None;
                false
            }
            Leaf::Html if !blank => {
                self.raw(rest);
                true
            }
            _ => false,
        }
    }

    /// 處理行首的區塊符號；`rest` 從原文的第 `col` 欄開始。整行都處理完時回傳 `None`，否則回傳剩下的文字，以及是否開了新的容器。
    fn open_blocks<'a>(&mut self, mut depth: usize, mut col: usize, mut rest: Cow<'a, str>) -> Option<(Cow<'a, str>, bool)> {
        let mut opened = false;
        loop {
            let paragraph = !opened && matches!(self.leaf, Leaf::Paragraph(_));
            let indent = line::indent(&rest);
            if indent >= 4 {
                if paragraph {
                    break;
                }
                self.close_to(depth);
                self.leaf = Leaf::Indented { blanks: 0 };
                self.begin(Kind::Code);
                self.code(&line::strip_indent(&rest, 4), true);
                return None;
            }
            let text = line::trim_start(&rest).to_string();
            let nested = self.may_nest(depth);
            if let Some(content) = quoted(&rest).filter(|_| nested) {
                self.close_to(depth);
                self.quotes += 1;
                col += quote_width(&rest);
                self.containers.push(Container::Quote(self.quotes));
                rest = Cow::Owned(content);
            } else if paragraph && depth == self.containers.len() && self.underline(&text) {
                return None;
            } else if self.single_line(depth, indent, &text) {
                return None;
            } else if let Some(marker) = line::list_marker(&text).filter(|m| nested && self.may_open(m, &text, depth, paragraph)) {
                rest = Cow::Owned(self.open_item(marker, &text, indent, col, depth));
                if let Some(Container::Item(item)) = self.containers.last() {
                    col += item.offset;
                }
            } else {
                break;
            }
            depth += 1;
            opened = true;
            if line::is_blank(&rest) {
                return None;
            }
        }
        Some((rest, opened))
    }

    /// 第 `depth` 層還放得下引用或清單。
    fn may_nest(&self, depth: usize) -> bool {
        let cells = |c: &Container| if let Container::Item(item) = c { item.marker_width } else { LEVEL };
        let used: usize = self.containers[..depth].iter().map(cells).sum();
        depth == 0 || (depth < MAX_LEVELS && MARGIN.len() + used + LEVEL + MIN_WIDTH <= self.width)
    }

    /// 標題、圍欄、分隔線、HTML 區塊的第一行。
    fn single_line(&mut self, depth: usize, indent: usize, text: &str) -> bool {
        if let Some((level, content)) = line::heading(text) {
            self.close_to(depth);
            self.heading(level, content);
        } else if let Some(fence) = line::fence(text) {
            self.close_to(depth);
            self.leaf = Leaf::Fence { fence, indent, started: false };
        } else if line::is_rule(text) {
            self.close_to(depth);
            self.begin(Kind::Text);
            self.raw("---");
        } else if line::starts_html(text) {
            self.close_to(depth);
            self.leaf = Leaf::Html;
            self.begin(Kind::Text);
            self.raw(text);
        } else {
            return false;
        }
        true
    }

    /// 段落的下一行讓段落變成標題或表格。
    fn underline(&mut self, text: &str) -> bool {
        let Leaf::Paragraph(lines) = &mut self.leaf else { return false };
        if let Some(level) = line::setext(text) {
            let title = lines.join("\n");
            self.leaf = Leaf::None;
            self.heading(level, &title);
            return true;
        }
        let header = lines.last().filter(|l| l.contains('|') || text.contains('|'));
        let Some((header, aligns)) = header.cloned().zip(table::delimiter(text)) else { return false };
        if table::cells(&header).len() != aligns.len() {
            return false;
        }
        lines.pop();
        if !lines.is_empty() {
            // 表頭之前的文字是一般段落，現在就能輸出。
            let source = self.held.lines().next_back().unwrap_or_default().to_string() + "\n";
            self.flush();
            self.held = source;
        }
        self.leaf = Leaf::Table { header, aligns, rows: Vec::new() };
        true
    }

    /// 段落中間的一行能不能開始清單（CommonMark：不能是空項目，編號必須從 1 開始）。
    /// 清單項目內的編號可以從任何數字開始（與 Claude Code 相同）。
    fn may_open(&self, marker: &ListMarker, text: &str, depth: usize, paragraph: bool) -> bool {
        let next_item = matches!(self.containers.get(depth), Some(Container::Item(_)));
        let nested = matches!(self.containers[..depth].last(), Some(Container::Item(_)));
        let starts = (nested || marker.number.is_none_or(|n| n == 1)) && !line::is_blank(&text[marker.len..]);
        !paragraph || next_item || starts
    }

    /// 開始一個清單項目，回傳項目的內容。外層容器佔 `col` 欄，符號再縮排 `indent` 欄。
    fn open_item(&mut self, marker: ListMarker, text: &str, indent: usize, col: usize, depth: usize) -> String {
        let before = match self.containers.get(depth) {
            Some(Container::Item(item)) if item.kind == marker.kind => Some((item.number, item.from_zero)),
            _ => None,
        };
        self.close_to(depth);
        let (number, from_zero) = match before {
            Some((number, from_zero)) => (number.map(|n| n + 1), from_zero),
            None => (marker.number, marker.number == Some(0)),
        };
        // 符號後的 Tab 停在哪一欄，取決於符號的位置。
        let content = line::expand_indent(&text[marker.len..], col + indent + marker.len);
        let spaces = line::indent(&content);
        let spaces = if line::is_blank(&content) || spaces > 4 { 1 } else { spaces };
        let level = self.containers.iter().rev().take_while(|c| matches!(c, Container::Item(_))).count();
        let shown = number::marker(number, level, from_zero);
        self.sibling = before.is_some();
        self.containers.push(Container::Item(Item {
            offset: indent + marker.len + spaces,
            kind: marker.kind,
            number,
            from_zero,
            marker_width: shown.len(),
            marker: Some(shown),
        }));
        line::strip_indent(&content, spaces).into_owned()
    }

    /// 結束目前的區塊，並關閉第 `depth` 層以內的容器。
    fn close_to(&mut self, depth: usize) {
        self.flush();
        let pending = |c: &Container| matches!(c, Container::Item(item) if item.marker.is_some());
        if self.containers.iter().skip(depth).any(pending) {
            // 沒有內容的項目仍要顯示符號。
            self.begin(Kind::Text);
            self.emit(Row::new(), Kind::Text);
        }
        self.containers.truncate(depth);
    }

    /// 輸出段落或表格。
    fn flush(&mut self) {
        match std::mem::replace(&mut self.leaf, Leaf::None) {
            Leaf::Paragraph(lines) => {
                self.begin(Kind::Text);
                self.text(&lines.join("\n"), Style::default());
            }
            Leaf::Table { header, aligns, rows } => {
                self.begin(Kind::Table);
                let (room, base) = (self.room(Kind::Table), self.base());
                for row in table::layout(&header, &aligns, &rows, room, base) {
                    self.emit(row, Kind::Table);
                }
            }
            Leaf::Indented { blanks } => self.blank |= blanks > 0,
            Leaf::None | Leaf::Fence { .. } | Leaf::Html => {}
        }
    }

    fn heading(&mut self, level: usize, content: &str) {
        self.begin(Kind::Heading);
        let first = level == 1;
        self.text(content, Style { bold: true, italic: first, underline: first, ..Style::default() });
    }

    fn text(&mut self, text: &str, style: Style) {
        let base = Style { italic: style.italic || self.base().italic, ..style };
        for row in wrap(&expand_tabs(inline::parse(text, base)), self.room(Kind::Text)) {
            self.emit(row, Kind::Text);
        }
    }

    /// 原樣顯示的一行（HTML、分隔線）。
    fn raw(&mut self, text: &str) {
        let text = expand_tabs(vec![span(text, self.base())]);
        for row in wrap(&text, self.room(Kind::Text)) {
            self.emit(row, Kind::Text);
        }
    }

    fn code(&mut self, text: &str, colored: bool) {
        let style = if colored { inline::code_style(self.base()) } else { self.base() };
        for row in wrap_code(text, style, self.room(Kind::Code)) {
            self.emit(row, Kind::Code);
        }
    }

    /// 引用內的文字為斜體。
    fn base(&self) -> Style {
        Style { italic: self.containers.iter().any(|c| matches!(c, Container::Quote(_))), ..Style::default() }
    }

    fn room(&self, kind: Kind) -> usize {
        self.width.saturating_sub(MARGIN.len() + row_width(&self.prefix(kind))).max(MIN_WIDTH)
    }

    /// 區塊的第一列之前：必要時空一列，並先印出不能與內容同列的清單符號。
    fn begin(&mut self, kind: Kind) {
        let quotes: Vec<usize> =
            self.containers.iter().filter_map(|c| if let Container::Quote(id) = c { Some(*id) } else { None }).collect();
        let listed = matches!(self.containers.last(), Some(Container::Item(_)));
        if let Some(Previous { kind: before, quotes: old, listed }) = &self.previous {
            // 清單後緊接的引用不空列。
            let follows = quotes.len() > old.len() && *listed && !self.blank && quotes.starts_with(old);
            // 同一個清單的下一個項目不因前一項內有引用而空列。
            let changed = *old != quotes && !follows && !self.sibling;
            let forced = *before == Kind::Heading || *before == Kind::Table || kind == Kind::Table || changed;
            if forced || (self.blank && !self.sibling) {
                let common = old.iter().zip(&quotes).take_while(|(a, b)| a == b).count();
                let mut gap = vec![span(&"▎ ".repeat(common), quote_style())];
                trim_end(&mut gap);
                self.write(gap);
            }
        }
        (self.blank, self.sibling) = (false, false);
        self.previous = Some(Previous { kind, quotes, listed });
        let pending = |c: &Container| matches!(c, Container::Item(item) if item.marker.is_some());
        let Some(last) = self.containers.iter().rposition(pending) else { return };
        let quoted = self.containers[last..].iter().any(|c| matches!(c, Container::Quote(_)));
        if quoted || matches!(kind, Kind::Code | Kind::Table) {
            let inner = self.containers.split_off(last + 1);
            self.emit(Row::new(), Kind::Text);
            self.containers.extend(inner);
        }
    }

    /// 這一列前面的引用符號、清單符號與縮排。程式碼、表格與引用不受外層清單的縮排影響（與 Claude Code 相同）。
    fn prefix(&self, kind: Kind) -> Row {
        let mut row = Row::new();
        let last_quote = self.containers.iter().rposition(|c| matches!(c, Container::Quote(_)));
        for (i, container) in self.containers.iter().enumerate() {
            match container {
                Container::Quote(_) => push(&mut row, "▎ ", quote_style()),
                Container::Item(Item { marker: Some(marker), .. }) => push(&mut row, marker, self.base()),
                Container::Item(_) if matches!(kind, Kind::Code | Kind::Table) || last_quote > Some(i) => {}
                Container::Item(item) => push(&mut row, &" ".repeat(item.marker_width), Style::default()),
            }
        }
        row
    }

    fn emit(&mut self, content: Row, kind: Kind) {
        let mut row = self.prefix(kind);
        for container in &mut self.containers {
            if let Container::Item(item) = container {
                item.marker = None;
            }
        }
        if content.is_empty() {
            trim_end(&mut row);
        }
        content.iter().for_each(|s| push(&mut row, &s.text, s.style));
        self.write(row);
    }

    /// 輸出一列：加上縮排與樣式。
    fn write(&mut self, row: Row) {
        let margin = if !self.started || row.is_empty() { "" } else { MARGIN };
        let text: String = row.iter().map(|s| s.style.paint(&s.text, self.colors)).collect();
        self.out.push(format!("{margin}{text}"));
        self.started = true;
        self.held.clear();
    }
}

fn trim_end(row: &mut Row) {
    while let Some(last) = row.last_mut() {
        last.text.truncate(last.text.trim_end().len());
        if !last.text.is_empty() {
            return;
        }
        row.pop();
    }
}

fn quote_style() -> Style {
    Style { dim: true, ..Style::default() }
}

/// `>` 與其後的一個空白連同前面的縮排佔幾欄；`line` 是引用的一行。
fn quote_width(line: &str) -> usize {
    let blank = line::trim_start(line)[1..].starts_with([' ', '\t']);
    line::indent(line) + 1 + usize::from(blank)
}

/// 引用的一行：去掉 `>` 與其後的一個空白。
fn quoted(line: &str) -> Option<String> {
    let text = Some(line).filter(|l| line::indent(l) < 4).map(line::trim_start)?.strip_prefix('>')?;
    Some(if text.starts_with([' ', '\t']) { line::strip_indent(text, 1).into_owned() } else { text.to_string() })
}
