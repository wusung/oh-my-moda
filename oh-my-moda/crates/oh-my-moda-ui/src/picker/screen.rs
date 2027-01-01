//! 獨占畫面的選單：標題、說明、分頁列、清單、按鍵提示列。

use super::keys::Key;
use super::list::List;
use super::text::{fit, single_line};
use crate::theme::{ColorDepth, Style};
use std::time::{Duration, Instant};

/// `Ctrl+C` 第二次要在這段時間內才關閉（沿用 `Ctrl+D` 的時限）。
const CONFIRM: Duration = Duration::from_millis(800);

#[derive(Debug, Default)]
pub struct Tabs {
    pub labels: Vec<String>,
    pub active: usize,
}

#[derive(Debug)]
pub struct Screen {
    pub title: String,
    pub lead: Vec<String>,
    pub list: List,
    pub tabs: Option<Tabs>,
    /// 單字母熱鍵（例如 `s`）。
    pub hotkeys: &'static [char],
    /// `←`／`→` 調整目前項目（例如 effort）。
    pub adjust: bool,
    pub numbered: bool,
    pub footer: String,
    /// 第一次 `Ctrl+C` 的時間。
    armed: Option<Instant>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Pick(usize),
    Hot(char, usize),
    Adjust(usize, i8),
    /// 切到第 n 個分頁；呼叫端換掉清單內容。
    Tab(usize),
    Close,
}

impl Screen {
    pub fn new(title: String, list: List, footer: String) -> Self {
        Self { title, lead: Vec::new(), list, tabs: None, hotkeys: &[], adjust: false, numbered: false, footer, armed: None }
    }

    pub fn press(&mut self, key: Key, now: Instant) -> Option<Event> {
        let armed = self.armed.take();
        let cursor = self.list.cursor;
        match key {
            Key::Interrupt if armed.is_some_and(|at| now.saturating_duration_since(at) < CONFIRM) => Some(Event::Close),
            Key::Interrupt => {
                self.armed = Some(now);
                None
            }
            Key::Esc => Some(Event::Close),
            Key::Up | Key::Down => {
                self.list.step(key == Key::Down);
                None
            }
            Key::Enter => cursor.map(Event::Pick),
            Key::Left | Key::Right if self.adjust => cursor.map(|i| Event::Adjust(i, if key == Key::Left { -1 } else { 1 })),
            Key::Right | Key::Tab => self.switch_tab(true),
            Key::Left | Key::BackTab => self.switch_tab(false),
            Key::Char(c) => self.character(c),
            Key::Other => None,
        }
    }

    /// 超過時限後收回 `Ctrl+C` 的提示；回傳是否需要重畫。
    pub fn expire(&mut self, now: Instant) -> bool {
        let expired = self.armed.is_some_and(|at| now.saturating_duration_since(at) >= CONFIRM);
        if expired {
            self.armed = None;
        }
        expired
    }

    fn switch_tab(&mut self, forward: bool) -> Option<Event> {
        let tabs = self.tabs.as_mut().filter(|t| !t.labels.is_empty())?;
        let len = tabs.labels.len();
        tabs.active = (tabs.active + if forward { 1 } else { len - 1 }) % len;
        Some(Event::Tab(tabs.active))
    }

    fn character(&mut self, c: char) -> Option<Event> {
        if let Some(&hot) = self.hotkeys.iter().find(|h| h.eq_ignore_ascii_case(&c)) {
            return self.list.cursor.map(|i| Event::Hot(hot, i));
        }
        let index = (c.to_digit(10).filter(|_| self.numbered)? as usize).checked_sub(1)?;
        self.list.items.get(index).filter(|item| item.enabled)?;
        self.list.cursor = Some(index);
        Some(Event::Pick(index))
    }

    /// 最多 `height` 列。高度不足時先省略說明行，清單至少保留一列。
    pub fn rows(&mut self, width: usize, height: usize, depth: ColorDepth) -> Vec<String> {
        let line = |text: &str, style: Style| style.paint(&fit(&single_line(text), width), depth);
        let dim = Style { dim: true, ..Style::default() };
        let mut rows = vec![line(&self.title, Style { bold: true, ..Style::default() })];
        let fixed = 2 + usize::from(self.tabs.is_some());
        let lead = height.saturating_sub(fixed + 1).min(self.lead.len());
        rows.extend(self.lead.iter().take(lead).map(|text| line(text, Style::default())));
        if let Some(tabs) = &self.tabs {
            let labels: Vec<String> = tabs
                .labels
                .iter()
                .enumerate()
                .map(|(i, label)| if i == tabs.active { format!("[{label}]") } else { format!(" {label} ") })
                .collect();
            rows.push(line(&labels.join(" "), Style::default()));
        }
        let room = height.saturating_sub(rows.len() + 1).max(1);
        rows.extend(self.list.render(width, room, depth, self.numbered));
        let footer = if self.armed.is_some() { "ctrl+c again to close" } else { &self.footer };
        rows.push(line(footer, dim));
        rows.truncate(height);
        rows
    }
}
