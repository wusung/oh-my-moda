//! 可捲動、上下循環的清單。

use super::text::{columns, fit, single_line};
use crate::theme::{ColorDepth, Style};

/// 清單的一列。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Item {
    pub label: String,
    pub note: String,
    /// 目前生效的值，以 `✔` 標示（FR-286-03）。
    pub current: bool,
    pub enabled: bool,
}

#[derive(Debug)]
pub struct List {
    pub items: Vec<Item>,
    /// 沒有可選的項目時為 `None`。
    pub cursor: Option<usize>,
    top: usize,
}

impl List {
    /// 游標停在目前值，沒有時停在第一個可選的項目。
    pub fn new(items: Vec<Item>) -> Self {
        let cursor = items.iter().position(|i| i.current && i.enabled).or_else(|| items.iter().position(|i| i.enabled));
        Self { items, cursor, top: 0 }
    }

    /// 上下移動一項；到頂、底循環，跳過 `enabled=false`。
    pub fn step(&mut self, down: bool) {
        let (Some(from), len) = (self.cursor, self.items.len()) else { return };
        let stride = if down { 1 } else { len.saturating_sub(1) };
        let next = (1..=len).map(|n| (from + n * stride) % len).find(|&i| self.items.get(i).is_some_and(|item| item.enabled));
        self.cursor = next.or(self.cursor);
    }

    /// 過濾結果改變：游標回到第一個可選的項目。
    pub fn replace(&mut self, items: Vec<Item>) {
        self.cursor = items.iter().position(|i| i.enabled);
        self.items = items;
        self.top = 0;
    }

    /// 最多 `height` 列、每列最多 `width` 欄。游標永遠可見。
    pub fn rows(&mut self, width: usize, height: usize, depth: ColorDepth) -> Vec<String> {
        self.render(width, height, depth, false)
    }

    pub(super) fn render(&mut self, width: usize, height: usize, depth: ColorDepth, numbered: bool) -> Vec<String> {
        let len = self.items.len();
        if len == 0 || height == 0 {
            return Vec::new();
        }
        // 高度小於 3 時放不下「more」列。
        let marks = height >= 3;
        self.scroll(height, marks);
        let shown = window(len, self.top, height, marks);
        let dim = Style { dim: true, ..Style::default() };
        let mut rows = Vec::new();
        if marks && self.top > 0 {
            rows.push(dim.paint(&fit(&format!("  ↑ {} more", self.top), width), depth));
        }
        rows.extend((self.top..self.top + shown).map(|i| self.row(i, width, depth, numbered)));
        let below = len - self.top - shown;
        if marks && below > 0 {
            rows.push(dim.paint(&fit(&format!("  ↓ {below} more"), width), depth));
        }
        rows
    }

    fn scroll(&mut self, height: usize, marks: bool) {
        let len = self.items.len();
        self.top = self.top.min(len.saturating_sub(1));
        if let Some(cursor) = self.cursor {
            self.top = self.top.min(cursor);
            while cursor >= self.top + window(len, self.top, height, marks) {
                self.top += 1;
            }
        }
        // 高度變大或項目變少時，底部不留空。
        while self.top > 0 && len - (self.top - 1) <= height - usize::from(marks && self.top > 1) {
            self.top -= 1;
        }
    }

    fn row(&self, index: usize, width: usize, depth: ColorDepth, numbered: bool) -> String {
        let Some(item) = self.items.get(index) else { return String::new() };
        let selected = self.cursor == Some(index);
        let number = if numbered { format!("{}. ", index + 1) } else { String::new() };
        let check = if item.current { " ✔" } else { "" };
        let head = format!("{} {number}{}{check}", if selected { "❯" } else { " " }, single_line(&item.label));
        let head = fit(&head, width);
        let style = Style { bold: selected, dim: !item.enabled, ..Style::default() };
        let mut row = style.paint(&head, depth);
        let room = width.saturating_sub(columns(&head) + 2);
        if !item.note.is_empty() && room > 1 {
            let note = fit(&single_line(&item.note), room);
            row.push_str("  ");
            row.push_str(&Style { dim: true, ..Style::default() }.paint(&note, depth));
        }
        row
    }
}

/// 從 `top` 起放得下幾個項目（扣掉上下的「more」列）。
fn window(len: usize, top: usize, height: usize, marks: bool) -> usize {
    let rest = len - top;
    if !marks {
        return rest.min(height);
    }
    let room = height - usize::from(top > 0);
    if rest <= room { rest } else { room - 1 }
}
