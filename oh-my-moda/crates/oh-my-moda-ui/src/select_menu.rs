//! 方向鍵＋Enter 選單（REQ-203 OQ-2：≥3 選項不用單鍵 y/n）。
//!
//! - ↑／↓（含 `ESC O A/B` 應用模式）移動游標，Enter 確認目前項；
//! - 數字鍵 `1`～`9` 直接選該項（對標 Claude Code 選單）；
//! - Ctrl+C／Ctrl+D／EOF 取消，回傳 `None`。
//!
//! 讀鍵經 [`crate::stdin_gate`] 的 `Prompt`：期間 Esc 監看器讓出 stdin，選單顯示之前
//! 輸入的內容不會成為選擇（D-149）。非 TTY 由呼叫端略過，不輸出控制碼（NFR-203-03）。

use crate::stdin_gate::Prompt;
use std::io::{self, Write};

/// 單一按鍵解析結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Enter,
    Digit(u8),
    /// ASCII 字母（`select_with_key` 用來比對指定鍵，例如 `x`）。
    Letter(u8),
    Cancel,
    Other,
}

/// 逾時判定用的讀取結果（見 [`read_key_within`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Timed {
    Byte(u8),
    Timeout,
    Eof,
}

/// ESC 之後等待後續位元組的時間；超過即視為單獨的 Esc（SA-191 裁決 A）。
pub const ESC_WAIT: std::time::Duration = std::time::Duration::from_millis(50);

/// [`select_with_key`] 的結束原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pressed {
    /// Enter 或數字鍵選定。
    Enter,
    /// 指定的字母鍵（例如 `x`）。
    Key,
}

/// 與 [`read_key`] 相同，但 ESC 之後以 [`ESC_WAIT`] 判定：單獨的 ESC 是 `Cancel`，
/// 不會吃掉下一個鍵。`next` 收到 `None` 表示不限時等待，收到 `Some(d)` 表示最多等 `d`。
pub fn read_key_within(next: &mut dyn FnMut(Option<std::time::Duration>) -> io::Result<Timed>) -> io::Result<Option<Key>> {
    let b = match next(None)? {
        Timed::Byte(b) => b,
        _ => return Ok(None),
    };
    Ok(Some(match b {
        b'\r' | b'\n' => Key::Enter,
        0x03 | 0x04 => Key::Cancel,
        b'1'..=b'9' => Key::Digit(b - b'0'),
        b'a'..=b'z' | b'A'..=b'Z' => Key::Letter(b),
        0x1b => match next(Some(ESC_WAIT))? {
            Timed::Timeout => Key::Cancel,
            Timed::Eof => return Ok(None),
            Timed::Byte(b'O') => match next(Some(ESC_WAIT))? {
                Timed::Byte(b'A') => Key::Up,
                Timed::Byte(b'B') => Key::Down,
                Timed::Eof => return Ok(None),
                _ => Key::Other,
            },
            Timed::Byte(b'[') => match csi_key(next)? {
                Some(key) => key,
                None => return Ok(None),
            },
            Timed::Byte(_) => Key::Other,
        },
        _ => Key::Other,
    }))
}

/// CSI 序列（`ESC [` 之後）讀到結尾位元組（0x40–0x7e）為止：參數（0x20–0x3f）不會漏到下一個鍵。
/// 只有沒有參數且結尾為 `A`／`B` 才是上下鍵；其餘與中途逾時都是 `Other`。EOF 回 `None`。
fn csi_key(next: &mut dyn FnMut(Option<std::time::Duration>) -> io::Result<Timed>) -> io::Result<Option<Key>> {
    let mut params = 0usize;
    loop {
        match next(Some(ESC_WAIT))? {
            Timed::Eof => return Ok(None),
            Timed::Timeout => return Ok(Some(Key::Other)),
            Timed::Byte(b @ 0x40..=0x7e) => {
                return Ok(Some(match (params, b) {
                    (0, b'A') => Key::Up,
                    (0, b'B') => Key::Down,
                    _ => Key::Other,
                }));
            }
            Timed::Byte(0x20..=0x3f) => params += 1,
            Timed::Byte(_) => return Ok(Some(Key::Other)),
        }
    }
}

/// 同 [`select`]，但另可按 `key`（字母，大小寫不分）選定目前游標項，並以 Esc 單獨取消。
/// 回傳 `(索引, 原因)`；取消或 EOF 回 `None`。
pub fn select_with_key(show: impl FnOnce() -> io::Result<()>, options: &[String], key: u8) -> io::Result<Option<(usize, Pressed)>> {
    let mut prompt = Prompt::open()?;
    show()?;
    let mut out = io::stdout();
    draw(&mut out, options, 0, false)?;
    let raw = crossterm::terminal::enable_raw_mode().is_ok();
    let result = run_with_key(&mut prompt, &mut out, options, key);
    if raw {
        let _ = crossterm::terminal::disable_raw_mode();
    }
    writeln!(out)?;
    out.flush()?;
    result
}

fn run_with_key(prompt: &mut Prompt, out: &mut io::Stdout, options: &[String], key: u8) -> io::Result<Option<(usize, Pressed)>> {
    let mut next = |wait: Option<std::time::Duration>| prompt.read_timed(wait);
    let mut cursor = 0;
    loop {
        let Some(k) = read_key_within(&mut next)? else { return Ok(None) };
        if let Key::Letter(b) = k {
            if b.eq_ignore_ascii_case(&key) {
                return Ok(Some((cursor, Pressed::Key)));
            }
        }
        match step(cursor, options.len(), k) {
            Step::Moved(c) => {
                cursor = c;
                draw(out, options, cursor, true)?;
            }
            Step::Chosen(i) => {
                draw(out, options, i, true)?;
                return Ok(Some((i, Pressed::Enter)));
            }
            Step::Cancelled => return Ok(None),
            Step::Ignored => {}
        }
    }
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
/// `show` 印出選單前的說明；它執行之前輸入的內容不會成為選擇。
pub fn select(show: impl FnOnce() -> io::Result<()>, options: &[String]) -> io::Result<Option<usize>> {
    let mut prompt = Prompt::open()?;
    show()?;
    let mut out = io::stdout();
    draw(&mut out, options, 0, false)?;
    let raw = crossterm::terminal::enable_raw_mode().is_ok();
    let result = run(&mut prompt, &mut out, options);
    if raw {
        let _ = crossterm::terminal::disable_raw_mode();
    }
    writeln!(out)?;
    out.flush()?;
    result
}

fn run(prompt: &mut Prompt, out: &mut io::Stdout, options: &[String]) -> io::Result<Option<usize>> {
    let mut next = |wait: Option<std::time::Duration>| prompt.read_timed(wait);
    let mut cursor = 0;
    loop {
        let Some(key) = read_key_within(&mut next)? else { return Ok(None) };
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
