//! 非 Unix（Windows）：以 crossterm raw mode 讀按鍵，不回顯（沿用 D-040 的做法）。

use super::{decode, show, Answer, Ask};
use crate::stdin_gate;
use crossterm::event::{poll, read, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, is_raw_mode_enabled};
use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// 丟棄輸入時，安靜這麼久才算貼上的內容已全部到達。
const QUIET: Duration = Duration::from_millis(60);
/// 丟棄輸入的時間上限。
const DISCARD_LIMIT: Duration = Duration::from_secs(1);

/// 存在期間終端在 raw mode、不回顯；見模組說明。
pub struct SecretPrompt {
    deadline: Instant,
    closed: bool,
}

impl SecretPrompt {
    /// 進入 raw mode。無法確認已進入時為錯誤，此時不得提示或讀取。
    pub fn open(timeout: Duration) -> io::Result<Self> {
        enable_raw_mode()?;
        if !is_raw_mode_enabled()? {
            let _ = disable_raw_mode();
            return Err(io::Error::other("the console kept echo on"));
        }
        Ok(Self { deadline: Instant::now() + timeout, closed: false })
    }

    /// 每 100 毫秒檢查一次 `stop`；變成 true 時回 `Ok(None)`，不再讀取輸入。
    fn read_line(&mut self, stop: &AtomicBool) -> io::Result<Option<Answer>> {
        let mut line = String::new();
        loop {
            if stop.load(Ordering::Relaxed) {
                return Ok(None);
            }
            let remaining = self.deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Ok(Some(Answer::TimedOut));
            }
            if !poll(remaining.min(Duration::from_millis(100)))? {
                continue;
            }
            match read()? {
                Event::Key(k) if k.kind != KeyEventKind::Release => match k.code {
                    KeyCode::Enter => return Ok(Some(decode(line.into_bytes()))),
                    KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => return Ok(Some(Answer::Interrupted)),
                    KeyCode::Char(c) => line.push(c),
                    KeyCode::Backspace => {
                        line.pop();
                    }
                    _ => {}
                },
                Event::Paste(text) => line.push_str(&text),
                _ => {}
            }
        }
    }

    /// 同 `ask`，但 `stop` 變成 true 時回 `None`。
    pub fn ask_until(&mut self, out: &mut dyn Write, prompt: &str, stop: &AtomicBool) -> Option<Answer> {
        show(out, prompt);
        self.read_line(stop).unwrap_or(Some(Answer::Closed))
    }
}

impl Ask for SecretPrompt {
    fn ask(&mut self, out: &mut dyn Write, prompt: &str) -> Answer {
        self.ask_until(out, prompt, &AtomicBool::new(false)).unwrap_or(Answer::Closed)
    }

    fn end_line(&mut self, out: &mut dyn Write, shown: &str) {
        show(out, &format!("{shown}\n"));
    }

    fn accept(&mut self) {
        if !std::mem::replace(&mut self.closed, true) {
            let _ = disable_raw_mode();
        }
    }
}

impl Drop for SecretPrompt {
    fn drop(&mut self) {
        if self.closed {
            return;
        }
        stdin_gate::take_pending_bytes();
        let limit = Instant::now() + DISCARD_LIMIT;
        while Instant::now() < limit && poll(QUIET).unwrap_or(false) {
            let _ = read();
        }
        let _ = disable_raw_mode();
    }
}
