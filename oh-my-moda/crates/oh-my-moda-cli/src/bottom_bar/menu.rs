//! 核准選單（REQ-316 FR-316-08、26）：畫在底部區，取代進度列，最後一列的按鍵提示緊貼上分隔線。
//!
//! 按鍵由 `stdin_gate::menu` 處理，這裡只負責畫面。

use super::{active, bar, layout, resize, term, BUSY};
use crate::dialogue::paint;
use crate::input_queue;
use console::{measure_text_width, truncate_str};
use oh_my_moda_ui::stdin_gate::menu::{Host, Menu, Shown};
use oh_my_moda_ui::theme::{Color, ColorDepth};
use std::sync::atomic::Ordering;

/// 按鍵提示：一般、編輯中、草稿。
const HINT: &str = " tab to amend · esc to cancel";
const HINT_EDITING: &str = " enter to submit · esc to cancel";
const HINT_DRAFTING: &str = " Send or clear your message to answer";
/// 附加說明與規則前的分隔符。
const AMEND_SEP: &str = " › ";
/// 問題的續列；縮排比問題深，看得出是同一句。
const QUESTION_INDENT: &str = "   ";

/// 選單畫面狀態。
#[derive(Debug, Clone)]
pub(super) struct View {
    pub menu: Menu,
    pub shown: Shown,
}

impl View {
    /// 最多 `max` 列（至少 3）。放不下時先縮短問題，再以 `↑ N more lines` 代替看不到的選項；
    /// 問題、游標所在的選項與按鍵提示一定保留。
    pub fn rows(&self, width: usize, max: usize, depth: ColorDepth) -> Vec<String> {
        let options = &self.menu.options;
        let room = max.saturating_sub(1).max(2); // 按鍵提示一列
        let mut out = question(&self.menu.question, width, room.saturating_sub(options.len()).max(1));
        out.extend(self.options(width, room - out.len(), depth));
        out.push(match self.shown {
            Shown::Opening => String::new(), // 還不能回答；保留一列，版面不跳動
            Shown::Drafting => paint(Color::Muted, &fit(HINT_DRAFTING, width), depth),
            Shown::Cursor { editing, .. } => {
                paint(Color::Muted, &fit(if editing { HINT_EDITING } else { HINT }, width), depth)
            }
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
            let row = if selected {
                selected_row(label, self.inline_text(), width)
            } else {
                format!(" {} {}. {label}", " ", i + 1)
            };
            out.push(if selected { paint(Color::Accent, &row, depth) } else { row });
        }
        if last < options.len() && out.len() < room {
            out.push(more('↓', options.len() - last));
        }
        out
    }

    /// 完整顯示需要的列數。
    pub fn height(&self, width: usize) -> usize {
        question(&self.menu.question, width, usize::MAX).len() + self.menu.options.len() + 1
    }

    /// 回傳該選項目前應內聯顯示的文字：編輯中的附加說明，或規則項的規則文字。
    fn inline_text(&self) -> Option<&str> {
        match self.shown {
            Shown::Cursor { editing, .. } if editing => self.menu.inline_text.as_deref(),
            Shown::Cursor { index, .. } => self
                .menu
                .rule
                .as_ref()
                .filter(|(i, _)| *i == index)
                .map(|(_, t)| t.as_str()),
            _ => None,
        }
    }
}

/// 游標所在選項：附加說明或規則文字顯示在同一列（` ❯ 1. Yes › 文字`）。
/// 太長時顯示結尾，前面用 `…`，讓使用者看得到正在打的字。
fn selected_row(label: &str, inline: Option<&str>, width: usize) -> String {
    let mut row = format!(" ❯ 1. {label}");
    if let Some(text) = inline.filter(|t| !t.is_empty()) {
        row.push_str(AMEND_SEP);
        row.push_str(text);
    }
    truncate_keep_end(&row, width)
}

/// 顯示結尾：超長時前面用 `…`，不超長則原樣。
fn truncate_keep_end(text: &str, width: usize) -> String {
    if measure_text_width(text) <= width {
        return text.to_string();
    }
    if width == 0 {
        return String::new();
    }
    let ellipsis = "…";
    let mut remaining = width.saturating_sub(measure_text_width(ellipsis));
    let mut kept: Vec<char> = Vec::new();
    for ch in text.chars().rev() {
        let cw = measure_text_width(&ch.to_string());
        if cw > remaining {
            break;
        }
        remaining -= cw;
        kept.push(ch);
    }
    let mut out = String::from(ellipsis);
    for ch in kept.into_iter().rev() {
        out.push(ch);
    }
    out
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
    truncate_str(text, width.saturating_sub(1), "…").into_owned()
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
    content.menu = Some(View { menu: menu.clone(), shown: Shown::Cursor { index: 0, editing: false } });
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
