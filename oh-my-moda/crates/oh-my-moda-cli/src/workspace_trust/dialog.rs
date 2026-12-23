//! 信任對話框的畫面（REQ-293 B 節）。

use super::keys::{Key, Keys};
use oh_my_moda_agent::prompt_text::prompt_text;
use std::io::{self, Write};
use std::path::Path;

const LEARN_MORE: &str = "https://github.com/wusung/oh-my-moda/blob/main/docs/usage.md";
const YES: &str = "Yes, I trust this folder";
const TOO_SMALL: &str = "Enlarge the terminal window to answer the folder trust question (esc cancels).";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Choice {
    Yes,
    No,
    Cancel,
}

pub(super) struct Dialog<'a> {
    pub(super) folder: &'a Path,
    /// 已信任上層，只差專案的 `allow` 規則（FR-293-09）。
    pub(super) parent_only: bool,
    /// 家目錄：Yes 只在本次有效（FR-293-08）。
    pub(super) session_only: bool,
}

impl Dialog<'_> {
    fn lines(&self, yes: bool) -> Vec<String> {
        let mut lines = vec!["Trust this folder?".to_string()];
        lines.extend(prompt_text("", &self.folder.to_string_lossy()).split('\n').map(str::to_string));
        if self.parent_only {
            lines.push("An earlier Yes doesn't cover it. Yes lets it pre-approve tools.".into());
        } else {
            lines.push(format!("Files here can run code without asking. Learn more: {LEARN_MORE}"));
        }
        if self.session_only {
            lines.push("This is your home folder, so Yes lasts for this session only.".into());
        }
        let no = if self.parent_only { "No, continue without its permissions" } else { "No, exit" };
        for (label, selected) in [(no, !yes), (YES, yes)] {
            lines.push(format!("{} {label}", if selected { "❯" } else { " " }));
        }
        lines.push("enter to confirm · esc to cancel".into());
        lines
    }
}

/// 終端機的 (列數, 欄數)；`None`＝無法得知。
type Size = Option<(usize, usize)>;

/// `lines` 在寬度 `cols` 下佔用的列數。
fn height(lines: &[String], cols: usize) -> usize {
    lines.iter().map(|l| wrapped_rows(l, cols)).sum()
}

/// 一行依顯示寬度折成的列數；行尾放不下的全形字整個移到下一列。
fn wrapped_rows(line: &str, cols: usize) -> usize {
    let (mut rows, mut used) = (1, 0);
    for c in line.chars() {
        let width = console::measure_text_width(c.encode_utf8(&mut [0; 4]));
        if used > 0 && used + width > cols {
            rows += 1;
            used = 0;
        }
        used += width;
    }
    rows
}

fn fits(lines: &[String], size: Size) -> bool {
    size.is_none_or(|(rows, cols)| height(lines, cols) <= rows)
}

/// 顯示對話框並等待回答。顯示之前輸入的內容不算回答。
pub(super) fn run(dialog: &Dialog) -> io::Result<Choice> {
    let mut keys = Keys::open()?;
    let mut out = io::stdout();
    let mut size = keys.size();
    let mut yes = false;
    let mut drawn = draw(&mut out, dialog, yes, size, None)?;
    let choice = loop {
        let key = keys.next()?;
        let now = keys.size();
        let resized = now != size;
        size = now;
        let answerable = fits(&dialog.lines(yes), size);
        match key {
            Some(Key::Cancel) => break Choice::Cancel,
            _ if !answerable => yes = false, // 看不到完整內容時不接受回答
            Some(Key::Enter) if !resized => break if yes { Choice::Yes } else { Choice::No },
            Some(Key::Up) => yes = false,
            Some(Key::Down) => yes = true,
            Some(Key::Enter | Key::Other) | None => {}
        }
        if resized || key.is_some() {
            drawn = draw(&mut out, dialog, yes, size, (!resized).then_some(drawn))?;
        }
    };
    write!(out, "\r\n")?;
    out.flush()?;
    Ok(choice)
}

/// 重畫整個對話框，回傳佔用的列數。`previous` 為上次的列數；大小改變後無法得知，改為清除畫面。
fn draw(out: &mut impl Write, dialog: &Dialog, yes: bool, size: Size, previous: Option<usize>) -> io::Result<usize> {
    let mut lines = dialog.lines(yes);
    if !fits(&lines, size) {
        lines = vec![TOO_SMALL.to_string()];
    }
    match previous {
        Some(rows) if rows > 1 => write!(out, "\r\x1b[{}A\x1b[J", rows - 1)?,
        Some(_) => write!(out, "\r\x1b[J")?,
        None => write!(out, "\r\x1b[2J\x1b[H")?,
    }
    write!(out, "{}", lines.join("\r\n"))?;
    out.flush()?;
    Ok(height(&lines, size.map_or(usize::MAX, |(_, cols)| cols)))
}

#[cfg(test)]
mod tests;
