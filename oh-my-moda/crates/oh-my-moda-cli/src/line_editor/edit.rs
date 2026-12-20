//! REQ-285 行編輯迴圈：從讀鍵佇列取事件、編輯緩衝、增量回顯，直到送出或結束。
//!
//! - 可列印字元立即回顯（FR-285-02）；Backspace 刪一個完整字元並抹除其寬度（FR-285-03）。
//! - Enter 送出整行；提示模式且未預先輸入時，同一次讀取（貼上爆發）中的換行併入同一
//!   單元，交給 REQ-201 的多行判斷（AC-201-05）。
//! - Ctrl-C：有內容清空；空輸入第一次顯示提示、緊接再按結束（FR-285-06）。
//! - Ctrl-D：空輸入第一次顯示提示、800 ms 內再按結束（FR-285-07）；有內容時不動作。
//! - 其他按鍵（方向鍵、Tab、Esc…）已由解碼器整段吃掉，這裡丟棄（FR-285-09）。

use super::buffer::LineBuffer;
use super::decode::Input;
use super::draw::{self, CLEAR_TO_EOL, NEWLINE};
use super::reader::{self, Item};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::time::{Duration, Instant};

/// Ctrl-D 兩次之間的時限（對標 Claude Code）。
pub const CTRL_D_WINDOW: Duration = Duration::from_millis(800);
/// 空輸入第一次 Ctrl-C 的提示。
pub const CTRL_C_HINT: &str = "Press Ctrl-C again to exit";
/// 空輸入第一次 Ctrl-D 的提示。
pub const CTRL_D_HINT: &str = "Press Ctrl-D again to exit";
/// 測試用：設定為非空值時，提示模式送出一行即 panic（AC-285-08 (f)）。
pub const TEST_PANIC_ENV: &str = "OMMD_TEST_PANIC_ON_SUBMIT";

/// 讀取模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// REPL 提示；`merge_burst`＝同一次讀取中的多行併為一個單元。
    Prompt { merge_burst: bool },
    /// 回合中的確認提示（權限 y/n 等）：Ctrl-C 中斷回合並回 EOF。
    Reply,
}

/// 讀取結果。
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// 送出的文字（含結尾 `\n`）。
    Line(String),
    /// 結束 session（兩次 Ctrl-C／Ctrl-D、stdin EOF）或確認提示被取消。
    Exit,
}

struct Editor {
    mode: Mode,
    buf: LineBuffer,
    /// 貼上爆發中已送出換行的前幾行。
    chunk: String,
    ctrl_c_armed: bool,
    last_ctrl_d: Option<Instant>,
    hint_shown: bool,
}

/// 執行一次行編輯。
pub fn edit(mode: Mode) -> Outcome {
    reader::set_reading(true);
    let mut ed = Editor {
        mode,
        buf: LineBuffer::new(),
        chunk: String::new(),
        ctrl_c_armed: false,
        last_ctrl_d: None,
        hint_shown: false,
    };
    let outcome = loop {
        let Some(item) = reader::next() else {
            draw::out(NEWLINE);
            break Outcome::Exit;
        };
        if let Some(done) = ed.handle(item) {
            break done;
        }
    };
    reader::set_reading(false);
    outcome
}

impl Editor {
    fn echo(&self, item: &Item, s: &str) {
        if !item.echoed {
            draw::out(s);
        }
    }

    fn show_hint(&mut self, msg: &str) {
        draw::out(&draw::hint(msg));
        self.hint_shown = true;
    }

    fn is_empty(&self) -> bool {
        self.buf.is_empty() && self.chunk.is_empty()
    }

    fn handle(&mut self, item: Item) -> Option<Outcome> {
        if self.hint_shown {
            draw::out(CLEAR_TO_EOL);
            self.hint_shown = false;
        }
        let key = match &item.input {
            Input::Paste(text) => {
                self.ctrl_c_armed = false;
                let shown = self.buf.insert_paste(text);
                self.echo(&item, &shown);
                return None;
            }
            Input::Key(k) => *k,
        };
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl && key.code == KeyCode::Char('c') {
            return self.ctrl_c(&item);
        }
        self.ctrl_c_armed = false;
        match key {
            KeyEvent { code: KeyCode::Char('d'), .. } if ctrl => self.ctrl_d(&item),
            KeyEvent { code: KeyCode::Enter, .. } => self.enter(&item),
            KeyEvent { code: KeyCode::Backspace, .. } => {
                if let Some(w) = self.buf.backspace() {
                    self.echo(&item, &draw::erase(w));
                }
                None
            }
            KeyEvent { code: KeyCode::Char(c), modifiers, .. }
                if !modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                let shown = self.buf.insert_char(c);
                self.echo(&item, &shown);
                None
            }
            _ => None,
        }
    }

    fn enter(&mut self, item: &Item) -> Option<Outcome> {
        self.echo(item, NEWLINE);
        let line = self.buf.take();
        if self.mode == (Mode::Prompt { merge_burst: true }) && !item.echoed && reader::continues_batch(item.batch) {
            self.chunk.push_str(&line);
            self.chunk.push('\n');
            return None;
        }
        if matches!(self.mode, Mode::Prompt { .. }) && std::env::var_os(TEST_PANIC_ENV).is_some_and(|v| !v.is_empty()) {
            panic!("{TEST_PANIC_ENV}: test-triggered panic after submit");
        }
        Some(Outcome::Line(format!("{}{line}\n", std::mem::take(&mut self.chunk))))
    }

    fn ctrl_c(&mut self, item: &Item) -> Option<Outcome> {
        if self.mode == Mode::Reply {
            reader::fire_interrupt();
            draw::out(NEWLINE);
            return Some(Outcome::Exit);
        }
        if !self.is_empty() {
            let w = self.buf.clear();
            self.chunk.clear();
            self.echo(item, &draw::erase(w));
            self.ctrl_c_armed = false;
            return None;
        }
        if self.ctrl_c_armed {
            draw::out(NEWLINE);
            return Some(Outcome::Exit);
        }
        self.ctrl_c_armed = true;
        self.show_hint(CTRL_C_HINT);
        None
    }

    fn ctrl_d(&mut self, item: &Item) -> Option<Outcome> {
        if self.mode == Mode::Reply || !self.is_empty() {
            return None;
        }
        if let Some(prev) = self.last_ctrl_d {
            if item.at.saturating_duration_since(prev) <= CTRL_D_WINDOW {
                draw::out(NEWLINE);
                return Some(Outcome::Exit);
            }
        }
        self.last_ctrl_d = Some(item.at);
        self.show_hint(CTRL_D_HINT);
        None
    }
}
