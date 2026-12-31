//! 底部區各列的內容（純函式，不碰終端）。

use super::edit::Shown;
use super::{divider, menu, question, queue};
use crate::dialogue;
use console::{measure_text_width, strip_ansi_codes, truncate_str};
use oh_my_moda_ui::line_editor::rows as input_line;
use oh_my_moda_ui::theme::{Color, ColorDepth};
use unicode_segmentation::UnicodeSegmentation;

/// 對話區至少保留的列數。
const MIN_CONTENT_ROWS: u16 = 4;
/// 單列輸入、單列狀態時的底部區列數。
const BASE_ROWS: u16 = 6;
const MIN_COLS: u16 = 20;
const QUEUE_WHILE_ASKING: usize = 4;
/// 顯示選單時，對話區在最矮的終端仍保留的列數。
const CONTENT_WITH_MENU: usize = 2;

/// 底部區要顯示的內容。
#[derive(Debug, Default, Clone)]
pub(super) struct Content {
    pub progress: String,
    /// 輸入列提示符，例如 `❯ `；工作中以次要色顯示。
    pub label: String,
    /// 會話名稱（原文），顯示在上分隔線右端。
    pub name: Option<String>,
    pub input: Shown,
    /// 排隊中的訊息（D-198）。
    pub queue: Vec<String>,
    /// 佇列已滿，剛才的 Enter 沒有排入。
    pub queue_full: bool,
    /// 核准詢問顯示中：排隊區最多佔 [`QUEUE_WHILE_ASKING`] 列，空間留給詢問。
    pub asking: bool,
    /// 核准選單；顯示期間沒有進度列。
    pub menu: Option<menu::View>,
    /// 閒置時的詢問（SA-336）；有選單時不顯示。
    pub question: Option<question::Question>,
    pub status: Vec<String>,
    pub mode: String,
    /// 工作中：由底部區自己畫游標（實際游標在對話區）。
    pub draw_caret: bool,
    pub depth: ColorDepth,
}

/// 排好的底部區：由上到下的列，與輸入游標位置（列索引、欄索引，0 起算）。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct Layout {
    pub rows: Vec<String>,
    pub caret: (u16, u16),
    /// 詢問完整顯示在畫面上。
    pub asked: bool,
}

/// 終端大小是否放得下底部區。
pub(super) fn fits((cols, rows): (u16, u16)) -> bool {
    cols >= MIN_COLS && rows >= BASE_ROWS + MIN_CONTENT_ROWS
}

pub(super) fn compose(c: &Content, (cols, rows): (u16, u16)) -> Layout {
    let width = cols as usize;
    let label = if c.draw_caret { dialogue::paint(Color::Muted, &c.label, c.depth) } else { c.label.clone() };
    let divider = |name| dialogue::paint(Color::Divider, &divider::top(name, width), c.depth);
    let spare = rows.saturating_sub(BASE_ROWS + MIN_CONTENT_ROWS) as usize;
    let mut status: Vec<String> = c.status.iter().take(1 + spare / 3).map(|s| fit(s, width)).collect();
    if status.is_empty() {
        status.push(String::new());
    }
    let mut max_input = 1 + spare - (status.len() - 1);
    let menu = c.menu.as_ref().map(|menu| {
        // 分隔線與模式列共 3 列、輸入列至少 1 列；選單優先，其次是狀態列，剩下的給輸入列與排隊區。
        let room = (rows as usize).saturating_sub(CONTENT_WITH_MENU + 4);
        let shown = menu.rows(width, room.min(menu.height(width)), c.depth);
        status.truncate(room.saturating_sub(shown.len()));
        max_input = (1 + spare).saturating_sub(status.len() + shown.len() - 2).max(1);
        shown
    });
    // 詢問優先於輸入列的多列與排隊區，但保留最少的對話區。
    let room = (rows as usize).saturating_sub(CONTENT_WITH_MENU + BASE_ROWS as usize + status.len().saturating_sub(1));
    let question = c.question.as_ref().filter(|_| menu.is_none()).map(|q| question::rows(q, width, room, c.depth));
    let (question, asked) = question.unwrap_or_default();
    max_input = max_input.saturating_sub(question.len()).max(1);
    let (input, caret) = if c.input.text.is_empty() && !c.queue.is_empty() {
        let indent = measure_text_width(&c.label);
        let hint = queue::hint(width.saturating_sub(indent + 1), c.draw_caret, c.depth);
        (vec![format!("{label}{hint}")], (0, indent as u16))
    } else {
        input_rows(&label, &c.input, width, max_input.min(input_limit(rows)), c.draw_caret)
    };
    // 排隊區用輸入列與狀態列以外的空間；佇列已滿的提示優先，沒有空間時暫代進度列。
    let mut room = max_input - input.len();
    let mut out = Vec::new();
    let mut progress = dialogue::progress(&c.progress, c.depth);
    if c.queue_full && room > 0 {
        out.push(fit(queue::FULL, width));
        room -= 1;
    } else if c.queue_full {
        progress = queue::FULL.to_string();
    }
    let queue = queue::rows(&c.queue, width, if c.asking { room.min(QUEUE_WHILE_ASKING) } else { room }, c.depth);
    out.extend(queue);
    match menu {
        Some(menu) => out.extend(menu),
        None => out.push(fit(&progress, width)),
    }
    out.extend(question);
    out.push(divider(c.name.as_deref()));
    let caret = (out.len() as u16 + caret.0, caret.1);
    out.extend(input);
    out.push(divider(None));
    out.extend(status);
    out.push(fit(&c.mode, width));
    Layout { rows: out, caret, asked }
}

/// 暫時區的文字列數上限；`bar` 是底部區的列數。
///
/// 暫時區加上底部區不超過終端高度的一半：終端縮窄時每一列可能折成兩列，超出畫面的列會進入捲動紀錄，
/// 之後清不掉。
/// 對話區至少留下開頭的空白列、與進度列之間的空白列，以及一列已確定的內容。
fn preview_rows(rows: u16, bar: usize) -> usize {
    let rows = rows as usize;
    let limit = (rows / 2).saturating_sub(bar);
    limit.clamp(1, rows.saturating_sub(bar + 3).max(1))
}

/// 暫時區要顯示的列：開頭的空白列保留，文字超過上限時只留最後幾列。
pub(super) fn preview(all: &[String], (cols, rows): (u16, u16), bar: usize) -> Vec<String> {
    let (gap, text) = all.split_at(usize::from(all.first().is_some_and(String::is_empty)));
    let skip = text.len().saturating_sub(preview_rows(rows, bar));
    gap.iter().chain(&text[skip..]).map(|row| truncate_str(row, cols as usize, "").into_owned()).collect()
}

pub(super) fn fit(s: &str, width: usize) -> String {
    truncate_str(s, width.saturating_sub(1), "…").into_owned()
}

/// 依顯示寬度折成多列（`\n` 換列、略過控制字元），每列不超過 `avail` 欄；另回傳最後一列的寬度。
pub(super) fn wrap(text: &str, avail: usize) -> (Vec<String>, usize) {
    let mut lines = vec![String::new()];
    let mut used = 0;
    for ch in text.chars() {
        if ch == '\n' {
            lines.push(String::new());
            used = 0;
            continue;
        }
        let ch = if ch == '\t' { ' ' } else { ch };
        if ch.is_control() {
            continue;
        }
        let w = measure_text_width(ch.encode_utf8(&mut [0; 4]));
        if used + w > avail {
            lines.push(String::new());
            used = 0;
        }
        if let Some(line) = lines.last_mut() {
            line.push(ch);
        }
        used += w;
    }
    (lines, used)
}

/// 輸入列可用的欄數。
pub(super) fn input_width(label: &str, cols: u16) -> usize {
    (cols as usize).saturating_sub(measure_text_width(label) + 1).max(2)
}

/// 輸入列最多顯示幾列：終端列數的一半減 5，最少 3（FR-335-11）。
fn input_limit(rows: u16) -> usize {
    (usize::from(rows) / 2).saturating_sub(5).max(3)
}

/// 輸入文字折成多列：第一列接提示符，其餘縮排對齊；超過 `max` 列時捲動到游標列盡量居中。
fn input_rows(label: &str, input: &Shown, width: usize, max: usize, draw_caret: bool) -> (Vec<String>, (u16, u16)) {
    let indent = measure_text_width(label);
    let avail = width.saturating_sub(indent + 1).max(2);
    let lines = input_line::wrap(&input.text, avail);
    let (row, column) = input_line::locate(&input.text, &lines, input.caret, avail);
    let shown = lines.len().min(max.max(1));
    let top = row.saturating_sub(shown / 2).min(lines.len() - shown);
    let pad = " ".repeat(indent);
    let rows: Vec<String> = lines
        .iter()
        .enumerate()
        .skip(top)
        .take(shown)
        .map(|(i, line)| {
            let mut text = clip(&input_line::visible(&input.text, line), avail);
            if draw_caret && i == row {
                text = with_caret(&text, column);
            }
            format!("{}{text}", if i == top { label } else { pad.as_str() })
        })
        .collect();
    (rows, ((row - top) as u16, (indent + column) as u16))
}

/// 折行處放不下的空白不顯示。
fn clip(text: &str, avail: usize) -> String {
    let mut used = 0;
    let fits = |cluster: &&str| {
        used += input_line::cells(cluster);
        used <= avail
    };
    text.graphemes(true).take_while(fits).collect()
}

/// 第 `column` 欄的字反白；游標在文字之後時反白一個空白。
fn with_caret(text: &str, column: usize) -> String {
    let mut used = 0;
    for (at, cluster) in text.grapheme_indices(true) {
        if used >= column {
            let end = at + cluster.len();
            return format!("{}\x1b[7m{cluster}\x1b[27m{}", &text[..at], &text[end..]);
        }
        used += input_line::cells(cluster);
    }
    format!("{text}\x1b[7m \x1b[0m")
}

/// 終端縮放後（會重排過長列），輸入游標到底部區第一列的列距。
pub(super) fn rows_above_caret(old: &Layout, cols: u16) -> u16 {
    let cols = cols.max(1) as usize;
    let above: usize = old.rows[..old.caret.0 as usize]
        .iter()
        .map(|r| wrapped_rows(r, cols))
        .sum();
    (above + old.caret.1 as usize / cols) as u16
}

/// 一列重排成 `cols` 欄後佔幾列；全形字放不進列尾時整個移到下一列。
pub(super) fn wrapped_rows(row: &str, cols: usize) -> usize {
    let (mut rows, mut used) = (1, 0);
    for ch in strip_ansi_codes(row).chars() {
        let w = measure_text_width(ch.encode_utf8(&mut [0; 4]));
        if used + w > cols {
            rows += 1;
            used = 0;
        }
        used += w;
    }
    rows
}

#[cfg(test)]
mod tests;
