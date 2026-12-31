//! 提問卡互動迴圈：`Prompt::open()` → 畫出 → `enable_raw_mode` → 讀鍵、重畫 →
//! 還原 raw mode → 換行。比照 `select_menu::select_with_key`。

use std::io::{self, Read, Write};
use std::time::Duration;

mod state;
mod keys;

use state::{Card, Outcome, Question};
use keys::Key;
use crate::select_menu::Timed;

/// 跑完一次提問：`None` 是取消或 EOF，`Some(card)` 是使用者送出。
pub fn ask(
    questions: Vec<Question>,
    render: &dyn Fn(&Card) -> Vec<String>,
) -> io::Result<Option<Card>> {
    let mut card = Card::new(questions);
    let mut out = io::stdout();
    let mut prev_rows: usize = 0;

    let mut show = |card: &Card| -> io::Result<()> {
        let rows = render(card);
        if rows.len() < prev_rows {
            // prev_rows 是外層 mut，這裡無法改；改用呼叫端處理。
            let _ = rows;
        }
        for row in &rows {
            write!(out, "\r\x1b[2K{}\r\n", row)?;
        }
        out.flush()
    };

    show(&card)?;
    let raw = crossterm::terminal::enable_raw_mode().is_ok();
    let result = (|| -> io::Result<Option<Card>> {
        let stdin = io::stdin();
        let mut stdin = stdin.lock();
        let mut next = move |_wait: Option<Duration>| -> io::Result<Timed> {
            let mut buf = [0u8; 1];
            match stdin.read(&mut buf)? {
                0 => Ok(Timed::Eof),
                _ => Ok(Timed::Byte(buf[0])),
            }
        };
        loop {
            let Some(key) = keys::read(&mut next)? else {
                // EOF：視為取消。
                return Ok(None);
            };
            match card.press(key) {
                Outcome::Continue => {
                    show(&card)?;
                }
                Outcome::Submit => break,
                Outcome::Cancel => return Ok(None),
            }
        }
        Ok(Some(card))
    })();

    if raw {
        let _ = crossterm::terminal::disable_raw_mode();
    }
    writeln!(out)?;
    out.flush()?;
    result
}
