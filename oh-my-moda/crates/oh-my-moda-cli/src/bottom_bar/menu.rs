//! 核准選單（REQ-316 FR-316-08、26）：畫在底部區，取代進度列，最後一列的按鍵提示緊貼上分隔線。
//!
//! 按鍵由 `stdin_gate::menu` 處理，這裡只負責畫面。

use super::{active, bar, layout, resize, term, BUSY};
use crate::dialogue::paint;
use crate::input_queue;
use console::{measure_text_width, truncate_str};
use oh_my_moda_config::terminal_chars::is_terminal_control;
use oh_my_moda_ui::stdin_gate::menu::{Host, Input, Menu, Shown};
use oh_my_moda_ui::theme::{Color, ColorDepth};
use std::sync::atomic::Ordering;
use unicode_segmentation::UnicodeSegmentation;

/// 問題、選項與按鍵提示。
#[derive(Debug, Default, Clone)]
pub(super) struct View {
    pub menu: Menu,
    pub shown: Shown,
}

const HINT: &str = " tab to amend · esc to cancel";
const HINT_EDITING: &str = " enter to submit · esc to cancel";
const HINT_DRAFTING: &str = " Send or clear your message to answer";
/// 問題的續列；縮排比問題深，看得出是同一句。
const QUESTION_INDENT: &str = "   ";

impl View {
    /// 最多 `max` 列（至少 3）。放不下時先縮短問題，再以 `↑ N more lines` 代替看不到的選項；
    /// 問題、游標所在的選項與按鍵提示一定保留；規則無效的原因在放得下時才顯示。
    pub fn rows(&self, width: usize, max: usize, depth: ColorDepth) -> Vec<String> {
        let options = &self.menu.options;
        let room = max.saturating_sub(1).max(2); // 按鍵提示一列
        let notice = self.menu.notice.as_ref().filter(|_| room >= options.len() + 2);
        let others = options.len() + usize::from(notice.is_some());
        let mut out = question(&self.menu.question, width, room.saturating_sub(others).max(1));
        out.extend(notice.map(|reason| fit(&format!(" {}", one_line(reason)), width)));
        out.extend(self.options(width, room - out.len(), depth));
        out.push(match self.shown {
            Shown::Opening => String::new(), // 還不能回答；保留一列，版面不跳動
            Shown::Drafting => paint(Color::Muted, &fit(HINT_DRAFTING, width), depth),
            Shown::Cursor { editing, .. } => paint(Color::Muted, &fit(if editing.is_some() { HINT_EDITING } else { HINT }, width), depth),
        });
        out
    }

    fn cursor(&self) -> Option<usize> {
        if let Shown::Cursor { index, .. } = self.shown { Some(index) } else { None }
    }

    fn options(&self, width: usize, room: usize, depth: ColorDepth) -> Vec<String> {
        let options = &self.menu.options;
        let current = self.cursor().unwrap_or(0);
        // 看不到的選項各佔一列說明；只剩一列時只有游標所在的選項。
        let (mut first, mut last) = (0, options.len());
        while last - first + usize::from(first > 0) + usize::from(last < options.len()) > room && last - first > 1 {
            if last - 1 > current { last -= 1 } else { first += 1 }
        }
        let more = |arrow, hidden| paint(Color::Muted, &fit(&format!("   {arrow} {hidden} more lines"), width), depth);
        let mut out = Vec::new();
        if first > 0 && room > 1 {
            out.push(more('↑', first));
        }
        for (i, label) in options.iter().enumerate().take(last).skip(first) {
            let selected = self.cursor() == Some(i);
            let row = self.option(&format!(" {} {}. ", if selected { "❯" } else { " " }, i + 1), i, label, width);
            out.push(if selected { paint(Color::Accent, &row, depth) } else { row });
        }
        if last < options.len() && out.len() < room {
            out.push(more('↓', options.len() - last));
        }
        out
    }

    /// 一個選項；附加說明接在後面，規則直接在選項文字內。輸入中太長時只顯示游標附近，看得到正在打的字。
    fn option(&self, mark: &str, item: usize, label: &str, width: usize) -> String {
        let caret = match self.shown {
            Shown::Cursor { index, editing } if index == item => editing,
            _ => None,
        };
        let (before, raw) = match self.menu.inputs.get(item) {
            Some(Input::Amend(text)) if caret.is_some() || !text.is_empty() => (format!("{mark}{label} › "), text),
            Some(Input::Rule { prefix, text }) => (format!("{mark}{prefix}"), text),
            _ => return fit(&format!("{mark}{label}"), width),
        };
        let text = one_line(raw);
        match caret {
            // `one_line` 可能改變位元組長度，游標位置要用轉換後的前段計算。
            Some(at) => fit_around(&before, &text, one_line(raw.get(..at).unwrap_or(raw)).len(), width),
            None => fit(&format!("{before}{text}"), width),
        }
    }

    /// 完整顯示需要的列數。
    pub fn height(&self, width: usize) -> usize {
        question(&self.menu.question, width, usize::MAX).len() + usize::from(self.menu.notice.is_some()) + self.menu.options.len() + 1
    }
}

/// 問題在空白處折行，最多 `max` 列；放不下時縮短，仍以 `?` 結尾。
fn question(text: &str, width: usize, max: usize) -> Vec<String> {
    let mut rows = vec![" ".to_string()];
    for word in text.split_inclusive(' ') {
        let used = measure_text_width(rows.last().map_or("", String::as_str));
        if used + measure_text_width(word.trim_end()) >= width && !rows.last().is_some_and(|row| row.trim().is_empty()) {
            rows.push(QUESTION_INDENT.to_string());
        }
        for ch in word.chars() {
            let used = measure_text_width(rows.last().map_or("", String::as_str));
            if used + measure_text_width(ch.encode_utf8(&mut [0; 4])) >= width {
                if ch == ' ' {
                    continue; // 折行處放不下的空白不顯示
                }
                rows.push(QUESTION_INDENT.to_string());
            }
            if let Some(row) = rows.last_mut() {
                row.push(ch);
            }
        }
    }
    if rows.len() > max {
        rows.truncate(max.max(1));
        if let Some(row) = rows.last_mut() {
            *row = format!("{}…?", truncate_str(row.trim_end(), width.saturating_sub(3), ""));
        }
    }
    rows.into_iter().map(|row| row.trim_end().to_string()).collect()
}

fn fit(text: &str, width: usize) -> String {
    cut(text, width.saturating_sub(1))
}

/// 超過 `max` 才縮短；`truncate_str` 在剛好等寬時也會把最後一個字換成 `…`。
fn cut(text: &str, max: usize) -> String {
    if measure_text_width(text) <= max { text.to_string() } else { truncate_str(text, max, "…").into_owned() }
}

/// 換行、雙向控制與其他控制字元顯示為空白。
fn one_line(text: &str) -> String {
    text.chars().map(|ch| if ch.is_control() || is_terminal_control(ch) { ' ' } else { ch }).collect()
}

/// `before` 加上 `text`，游標（位元組位置 `caret`）反白；放不下時 `text` 只留游標附近，省略處以 `…`
/// 表示，且至少分到一半寬度。游標在結尾時反白一個空白，可以用到保留的最後一欄。
fn fit_around(before: &str, text: &str, caret: usize, width: usize) -> String {
    let width = width.saturating_sub(1);
    let needed = measure_text_width(text);
    let room = width.saturating_sub(measure_text_width(before)).max(needed.min(width / 2));
    let before = cut(before, width.saturating_sub(room));
    // 游標所在的 cluster；結尾時是空的。
    let (from, to) = text
        .grapheme_indices(true)
        .map(|(at, cluster)| (at, at + cluster.len()))
        .find(|&(_, end)| caret < end)
        .unwrap_or((text.len(), text.len()));
    let (start, end) = if needed <= room { (0, text.len()) } else { window(text, from, to, room) };
    let under = if from == to { " " } else { &text[from..to] };
    let head = if start > 0 { "…" } else { "" };
    let tail = if end < text.len() { "…" } else { "" };
    format!("{before}{head}{}\x1b[7m{under}\x1b[27m{}{tail}", &text[start..from], &text[to..end])
}

/// 放不下時顯示的範圍，一定含游標的 `from..to`；每個 `…` 佔一欄。優先顯示結尾，其次開頭。
fn window(text: &str, from: usize, to: usize, room: usize) -> (usize, usize) {
    let start = suffix_start(text, room.saturating_sub(1));
    if start <= from {
        return (start, text.len());
    }
    let end = prefix_end(text, room.saturating_sub(1));
    if to <= end {
        return (0, end);
    }
    (suffix_start(&text[..to], room.saturating_sub(2)).min(from), to)
}

/// 寬度不超過 `max` 的最長結尾從哪裡開始。
fn suffix_start(text: &str, max: usize) -> usize {
    let mut used = 0;
    text.grapheme_indices(true)
        .rev()
        .take_while(|(_, cluster)| {
            used += measure_text_width(cluster);
            used <= max
        })
        .last()
        .map_or(text.len(), |(at, _)| at)
}

/// 寬度不超過 `max` 的最長開頭到哪裡為止。
fn prefix_end(text: &str, max: usize) -> usize {
    let mut used = 0;
    text.grapheme_indices(true)
        .take_while(|(_, cluster)| {
            used += measure_text_width(cluster);
            used <= max
        })
        .last()
        .map_or(0, |(at, cluster)| at + cluster.len())
}

/// 由 `stdin_gate::menu` 呼叫的函式。
pub(super) fn host() -> Host {
    Host { rows_above, draw, idle, absorb: || input_queue::absorb(true) }
}

/// 只有回合進行中、底部區在使用時才顯示選單。
fn usable() -> bool {
    BUSY.load(Ordering::SeqCst) && active()
}

fn rows_above(menu: &Menu) -> Option<usize> {
    let size = term::size().filter(|size| usable() && layout::fits(*size))?;
    let mut content = bar().content.clone();
    content.menu = Some(View { menu: menu.clone(), shown: Shown::Cursor { index: 0, editing: None } });
    Some(usize::from(size.1).saturating_sub(layout::compose(&content, size).rows.len()))
}

fn draw(menu: &Menu, shown: Shown) -> bool {
    if !usable() {
        return false;
    }
    let mut b = bar();
    b.content.menu = Some(View { menu: menu.clone(), shown });
    b.load_input();
    if !b.hide_while_resizing() {
        b.paint();
    }
    drop(b);
    active()
}

fn idle() -> bool {
    resize::tick_prompt();
    usable()
}

#[cfg(test)]
mod tests;
