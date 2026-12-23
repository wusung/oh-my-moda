//! 表格：欄寬依顯示寬度計算。放不下時先在儲存格內折行，仍放不下就逐列列出 `欄名: 內容`。
//! 任何情況都保留每一格的內容。

use super::inline;
use super::wrap::{longest_word, push, row_width, span, wrap, Row};
use oh_my_moda_ui::theme::Style;

/// 一格折行後超過這個列數就改為逐欄列出（與 Claude Code 相同）。
const MAX_CELL_ROWS: usize = 4;
/// 每欄最小的寬度（與 Claude Code 相同）。
const MIN_COLUMN: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Align {
    /// 沒有指定：表頭置中，內容靠左。
    Default,
    Left,
    Center,
    Right,
}

/// `|---|:-:|`：每欄的對齊方式。
pub(super) fn delimiter(line: &str) -> Option<Vec<Align>> {
    if !line.contains('-') || !line.bytes().all(|b| matches!(b, b'|' | b'-' | b':' | b' ' | b'\t')) {
        return None;
    }
    let cell = |cell: &String| {
        let dashes = cell.trim_start_matches(':').trim_end_matches(':');
        let valid = !dashes.is_empty() && dashes.bytes().all(|b| b == b'-') && cell.len() - dashes.len() <= 2;
        valid.then_some(match (cell.starts_with(':'), cell.ends_with(':')) {
            (true, true) => Align::Center,
            (true, false) => Align::Left,
            (false, true) => Align::Right,
            (false, false) => Align::Default,
        })
    };
    cells(line).iter().map(cell).collect()
}

/// 切成儲存格；`\|` 是內容。
pub(super) fn cells(line: &str) -> Vec<String> {
    let line = line.trim();
    let line = line.strip_prefix('|').unwrap_or(line);
    let mut out = Vec::new();
    let mut cell = String::new();
    let mut parts = line.split('|').peekable();
    while let Some(part) = parts.next() {
        match part.strip_suffix('\\').filter(|_| parts.peek().is_some()) {
            Some(escaped) => cell += &format!("{escaped}|"),
            None => out.push((std::mem::take(&mut cell) + part).trim().to_string()),
        }
    }
    if !cell.is_empty() {
        out.push(cell.trim().to_string());
    }
    if out.len() > 1 && line.ends_with('|') && out.last().is_some_and(String::is_empty) {
        out.pop();
    }
    out
}

/// 排成寬度不超過 `width` 的列。
pub(super) fn layout(header: &str, aligns: &[Align], rows: &[String], width: usize, base: Style) -> Vec<Row> {
    // Tab 與段落一樣先換成空白，否則寬度算不準、框線對不齊。
    let parse = |line: &str| -> Vec<Row> { cells(line).iter().map(|c| inline::parse(&c.replace('\t', "    "), base)).collect() };
    let header = parse(header);
    let rows: Vec<Vec<Row>> = rows.iter().map(|r| parse(r)).collect();
    boxed(&header, aligns, &rows, width, base).unwrap_or_else(|| listed(&header, &rows, width, base))
}

/// 以框線繪製；放不下時回傳 `None`。
fn boxed(header: &[Row], aligns: &[Align], rows: &[Vec<Row>], width: usize, base: Style) -> Option<Vec<Row>> {
    // 格數多於表頭的列：補上沒有名稱的欄。
    let count = rows.iter().map(Vec::len).max().unwrap_or(0).max(header.len());
    let room = width.checked_sub(3 * count + 1)?;
    let widths = column_widths(header, rows, count, room)?;
    let bars: Vec<String> = widths.iter().map(|w| "─".repeat(w + 2)).collect();
    let rule = |left: &str, middle: &str, right: &str| vec![span(&format!("{left}{}{right}", bars.join(middle)), base)];
    let between = rule("├", "┼", "┤");
    let align = |i: usize| aligns.get(i).copied().unwrap_or(Align::Default);
    let mut out = vec![rule("┌", "┬", "┐")];
    let head = |i| if align(i) == Align::Default { Align::Center } else { align(i) };
    out.extend(line_up(header, &widths, head, base)?);
    for row in rows {
        out.push(between.clone());
        out.extend(line_up(row, &widths, align, base)?);
    }
    if rows.is_empty() {
        out.push(between.clone());
    }
    out.push(rule("└", "┴", "┘"));
    Some(out)
}

/// 各欄寬度，總和不超過 `room`；有單字放不進去時回傳 `None`。
fn column_widths(header: &[Row], rows: &[Vec<Row>], count: usize, room: usize) -> Option<Vec<usize>> {
    let (mut natural, mut least) = (vec![MIN_COLUMN; count], vec![MIN_COLUMN; count]);
    for row in std::iter::once(header).chain(rows.iter().map(Vec::as_slice)) {
        for (i, cell) in row.iter().enumerate() {
            natural[i] = row_width(cell).max(natural[i]);
            least[i] = longest_word(cell).max(least[i]);
        }
    }
    let capped = |cap: usize| -> Vec<usize> { natural.iter().zip(&least).map(|(n, l)| (*n).min(cap).max(*l)).collect() };
    let fits = |widths: &[usize]| widths.iter().fold(0usize, |sum, w| sum.saturating_add(*w)) <= room;
    if fits(&natural) {
        return Some(natural);
    }
    // 只縮較寬的欄：找出放得下的最大上限，再把餘數分給還不夠寬的欄。
    let cap = (1..=room).rev().find(|cap| fits(&capped(*cap)))?;
    let mut widths = capped(cap);
    let mut spare = room - widths.iter().sum::<usize>();
    for (w, n) in widths.iter_mut().zip(&natural) {
        if spare > 0 && *w < *n {
            *w += 1;
            spare -= 1;
        }
    }
    Some(widths)
}

/// 一列表格（可能折成多列）；任何一格超過 [`MAX_CELL_ROWS`] 列時回傳 `None`。
fn line_up(row: &[Row], widths: &[usize], align: impl Fn(usize) -> Align, base: Style) -> Option<Vec<Row>> {
    let wrapped: Vec<Vec<Row>> = row.iter().zip(widths).map(|(cell, w)| wrap(cell, *w)).collect();
    let height = wrapped.iter().map(Vec::len).max().unwrap_or(1);
    if height > MAX_CELL_ROWS {
        return None;
    }
    let empty = Row::new();
    let lines = (0..height).map(|line| {
        let mut out = Row::new();
        for (i, width) in widths.iter().enumerate() {
            let text = wrapped.get(i).and_then(|cell| cell.get(line)).unwrap_or(&empty);
            let spare = width.saturating_sub(row_width(text));
            let left = match align(i) {
                Align::Default | Align::Left => 0,
                Align::Center => spare / 2,
                Align::Right => spare,
            };
            push(&mut out, &format!("│ {}", " ".repeat(left)), base);
            text.iter().for_each(|s| push(&mut out, &s.text, s.style));
            push(&mut out, &" ".repeat(spare - left + 1), base);
        }
        push(&mut out, "│", base);
        out
    });
    Some(lines.collect())
}

/// 逐列列出 `欄名: 內容`，列與列之間以橫線分隔。
fn listed(header: &[Row], rows: &[Vec<Row>], width: usize, base: Style) -> Vec<Row> {
    let mut out = Vec::new();
    let none = Vec::new();
    for (n, row) in rows.iter().chain(rows.is_empty().then_some(&none)).enumerate() {
        if n > 0 {
            out.push(vec![span(&"─".repeat(width), base)]);
        }
        // 第一列列出全部欄名；之後缺少的格沒有內容，不重複列出。
        let count = if n == 0 { row.len().max(header.len()) } else { row.len() };
        for i in 0..count {
            let mut line = Row::new();
            if let Some(name) = header.get(i).filter(|name| !name.is_empty()) {
                name.iter().for_each(|s| push(&mut line, &s.text, Style { bold: true, ..s.style }));
                push(&mut line, ":", Style { bold: true, ..base });
                push(&mut line, " ", base);
            }
            row.get(i).into_iter().flatten().for_each(|s| push(&mut line, &s.text, s.style));
            out.extend(wrap(&line, width));
        }
    }
    out
}
