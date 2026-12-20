//! 方向鍵＋Enter 選單（REQ-203 OQ-2：≥3 選項不用單鍵 y/n）。
//!
//! - ↑／↓（含 `ESC O A/B` 應用模式）移動游標，Enter 確認目前項；
//! - 數字鍵 `1`～`9` 直接選該項（對標 Claude Code 選單）；
//! - Ctrl+C／Ctrl+D／EOF 取消，回傳 `None`。
//!
//! 讀鍵經 [`crate::stdin_gate`]：持有 `PromptGuard` 期間 Esc 監看器讓出 stdin，
//! 監看器先讀到的預先輸入（pending）優先取用。非 TTY 由呼叫端略過，不輸出控制碼（NFR-203-03）。

use std::io::{self, Read, Write};

/// 單一按鍵解析結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Enter,
    Digit(u8),
    Cancel,
    Other,
}

/// 狀態機一步的結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// 游標移到新位置（需重繪）。
    Moved(usize),
    /// 選定第 n 項（0 起算）。
    Chosen(usize),
    /// 取消。
    Cancelled,
    /// 無作用。
    Ignored,
}

/// 依目前游標與按鍵決定下一步（純函式，供測試）。
pub fn step(cursor: usize, len: usize, key: Key) -> Step {
    match key {
        Key::Up if len > 0 => Step::Moved(if cursor == 0 { len - 1 } else { cursor - 1 }),
        Key::Down if len > 0 => Step::Moved((cursor + 1) % len),
        Key::Enter if len > 0 => Step::Chosen(cursor),
        Key::Digit(d) if d >= 1 && (d as usize) <= len => Step::Chosen(d as usize - 1),
        Key::Cancel => Step::Cancelled,
        _ => Step::Ignored,
    }
}

/// 從位元組來源解析一個按鍵；來源耗盡回 `None`。
pub fn read_key(next: &mut dyn FnMut() -> io::Result<Option<u8>>) -> io::Result<Option<Key>> {
    let Some(b) = next()? else { return Ok(None) };
    Ok(Some(match b {
        b'\r' | b'\n' => Key::Enter,
        0x03 | 0x04 => Key::Cancel,
        b'1'..=b'9' => Key::Digit(b - b'0'),
        0x1b => match next()? {
            Some(b'[') | Some(b'O') => match next()? {
                Some(b'A') => Key::Up,
                Some(b'B') => Key::Down,
                _ => Key::Other,
            },
            None => return Ok(None),
            _ => Key::Other,
        },
        _ => Key::Other,
    }))
}

/// 一列選項文字（游標列以 `❯` 標示，其餘兩格空白）。
pub fn option_line(index: usize, label: &str, selected: bool) -> String {
    let marker = if selected { "❯" } else { " " };
    format!("{marker} {}. {label}", index + 1)
}

/// 互動選單：raw mode 讀鍵、原地重繪。回傳選定索引；取消或 EOF 回 `None`。
pub fn select(options: &[String]) -> io::Result<Option<usize>> {
    let _guard = crate::stdin_gate::PromptGuard::new();
    let mut out = io::stdout();
    draw(&mut out, options, 0, false)?;
    let raw = crossterm::terminal::enable_raw_mode().is_ok();
    let result = run(&mut out, options);
    if raw {
        let _ = crossterm::terminal::disable_raw_mode();
    }
    writeln!(out)?;
    out.flush()?;
    result
}

fn run(out: &mut io::Stdout, options: &[String]) -> io::Result<Option<usize>> {
    let mut pending = crate::stdin_gate::take_pending_bytes().into_iter();
    let mut next = move || -> io::Result<Option<u8>> {
        if let Some(b) = pending.next() {
            return Ok(Some(b));
        }
        let mut buf = [0u8; 1];
        match io::stdin().lock().read(&mut buf)? {
            0 => Ok(None),
            _ => Ok(Some(buf[0])),
        }
    };
    let mut cursor = 0;
    loop {
        let Some(key) = read_key(&mut next)? else { return Ok(None) };
        match step(cursor, options.len(), key) {
            Step::Moved(c) => {
                cursor = c;
                draw(out, options, cursor, true)?;
            }
            Step::Chosen(i) => {
                draw(out, options, i, true)?;
                return Ok(Some(i));
            }
            Step::Cancelled => return Ok(None),
            Step::Ignored => {}
        }
    }
}

/// 繪製選項；`redraw` 時先把游標移回第一列並逐列清除（raw mode 下用 `\r\n`）。
fn draw(out: &mut io::Stdout, options: &[String], cursor: usize, redraw: bool) -> io::Result<()> {
    if redraw && !options.is_empty() {
        write!(out, "\x1b[{}A", options.len())?;
    }
    for (i, label) in options.iter().enumerate() {
        write!(out, "\r\x1b[2K{}\r\n", option_line(i, label, i == cursor))?;
    }
    out.flush()
}

#[cfg(test)]
mod tests;
