//! 提問卡：一次問一到多題，以鍵盤作答（SA-187）。畫面文字由呼叫端的 `render` 提供。
//!
//! 讀鍵經 [`crate::stdin_gate`] 的 `Prompt`，提問顯示之前的輸入不會成為答案。

use crate::stdin_gate::Prompt;
use std::io::{self, Write};

mod keys;
mod state;

pub use keys::Key;
pub use state::{Card, Chosen, Entry, Outcome, Question};

/// 顯示提問並讀鍵，直到送出或取消。`None` 是取消或 EOF。
///
/// `render` 回傳的每一列都不可超過終端寬度，否則自動換行會使重畫錯位。
pub fn ask(questions: Vec<Question>, render: &dyn Fn(&Card) -> Vec<String>) -> io::Result<Option<Card>> {
    let mut prompt = Prompt::open()?;
    let mut card = Card::new(questions);
    let mut out = io::stdout();
    let mut drawn = 0;
    draw(&mut out, &render(&card), &mut drawn)?;
    let raw = RawMode::enable();
    let submitted = run(&mut prompt, &mut out, &mut card, render, &mut drawn);
    drop(raw);
    writeln!(out)?;
    out.flush()?;
    Ok(submitted?.then_some(card))
}

/// 回傳是否送出。
fn run(
    prompt: &mut Prompt,
    out: &mut io::Stdout,
    card: &mut Card,
    render: &dyn Fn(&Card) -> Vec<String>,
    drawn: &mut usize,
) -> io::Result<bool> {
    let mut next = |wait| prompt.read_timed(wait);
    loop {
        let Some(key) = keys::read(&mut next)? else { return Ok(false) };
        match card.press(key) {
            Outcome::Continue => draw(out, &render(card), drawn)?,
            Outcome::Submit => return Ok(true),
            Outcome::Cancel => return Ok(false),
        }
    }
}

/// 存在期間為 raw mode；任何離開方式都會還原。
struct RawMode(bool);

impl RawMode {
    fn enable() -> Self {
        Self(crossterm::terminal::enable_raw_mode().is_ok())
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        if self.0 {
            let _ = crossterm::terminal::disable_raw_mode();
        }
    }
}

/// 蓋掉上次畫的 `drawn` 列。列數變少時以空白列補足；不用 `\x1b[J`，會清掉固定底部區。
fn draw(out: &mut impl Write, rows: &[String], drawn: &mut usize) -> io::Result<()> {
    if *drawn > 0 {
        write!(out, "\x1b[{drawn}A")?;
    }
    let total = rows.len().max(*drawn);
    for i in 0..total {
        write!(out, "\r\x1b[2K{}\r\n", rows.get(i).map_or("", String::as_str))?;
    }
    *drawn = total;
    out.flush()
}

#[cfg(test)]
mod tests;
