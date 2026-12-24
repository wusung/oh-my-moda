//! statusLine 在互動畫面上的顯示（REQ-076 FR-076-03、AC-076-01/04）。
//!
//! 使用固定底部區（SA-210）時交給它的狀態列顯示。逐行輸出時，
//! 每次顯示提示框前，把最近一次輸出印在分隔線上方（已設定 statusLine 時至少
//! 保留一列）。停在提示框時若有新輸出，用 ESC 7／ESC 8 存回游標，就地改寫
//! 這幾列，不動使用者正在輸入的那一列；腳本慢或卡住時畫面維持上一次輸出。

use super::sanitize::{fit_rows, sanitize};
use std::io::{self, IsTerminal, Write};
use std::sync::Mutex;

#[derive(Debug, Default)]
struct State {
    /// 最近一次消毒後的輸出。
    output: String,
    /// 每次新輸出遞增。
    generation: u64,
    /// 已顯示到畫面的 generation。
    shown: u64,
    /// 上次提示框前保留的列數。
    reserved: usize,
    /// 目前停在提示框（可就地改寫）。
    at_prompt: bool,
    padding: usize,
}

/// 顯示狀態；worker 與主執行緒共用。
#[derive(Debug, Default)]
pub struct Display {
    state: Mutex<State>,
}

/// 終端大小（欄, 列）；非 TTY 或回報 0 時 80x24。
pub fn term_size() -> (u16, u16) {
    match crossterm::terminal::size() {
        Ok((c, r)) if c > 0 && r > 0 => (c, r),
        _ => (80, 24),
    }
}

impl Display {
    /// 設定每列左側的額外空白（`padding`）。
    pub fn set_padding(&self, padding: usize) {
        self.lock().padding = padding;
    }

    /// worker 回報新輸出：消毒後保存；停在提示框時就地改寫。
    pub fn on_output(&self, raw: &str) {
        let mut st = self.lock();
        st.output = sanitize(raw);
        st.generation += 1;
        if crate::bottom_bar::active() {
            st.shown = st.generation;
            crate::bottom_bar::set_status(fit_rows(&st.output, st.padding, u16::MAX));
        } else if st.at_prompt {
            redraw(&mut st);
        }
    }

    /// 提示框前印出狀態列；`configured=false` 時不印也不保留列。
    pub fn print_block(&self, configured: bool) {
        let mut st = self.lock();
        st.at_prompt = false;
        if !configured {
            st.reserved = 0;
            return;
        }
        if crate::bottom_bar::active() {
            st.reserved = 0;
            st.shown = st.generation;
            crate::bottom_bar::set_status(fit_rows(&st.output, st.padding, u16::MAX));
            return;
        }
        let (cols, rows) = term_size();
        let mut lines = fit_rows(&st.output, st.padding, cols);
        lines.truncate(((rows as usize) / 2).max(1));
        if lines.is_empty() {
            lines.push(String::new());
        }
        let mut out = io::stdout().lock();
        for line in &lines {
            let _ = writeln!(out, "{line}\x1b[0m");
        }
        let _ = out.flush();
        st.reserved = lines.len();
        st.shown = st.generation;
    }

    /// 提示框已印出：之後的新輸出可就地改寫；期間已有新輸出則立即改寫。
    pub fn enter_prompt(&self) {
        let mut st = self.lock();
        st.at_prompt = true;
        if st.shown != st.generation {
            redraw(&mut st);
        }
    }

    /// 離開提示框（已讀到輸入）：停止就地改寫。
    pub fn leave_prompt(&self) {
        self.lock().at_prompt = false;
    }

    /// 上次提示框前保留的列數。
    pub fn reserved(&self) -> usize {
        self.lock().reserved
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// 就地改寫保留的列：游標位於提示列，狀態列在其上方 `reserved + 1`（分隔線）列。
fn redraw(st: &mut State) {
    st.shown = st.generation;
    let (cols, rows) = term_size();
    if st.reserved == 0 || st.reserved + 2 >= rows as usize || !io::stdout().is_terminal() {
        return;
    }
    let mut lines = fit_rows(&st.output, st.padding, cols);
    lines.resize(st.reserved, String::new());
    let mut buf = format!("\x1b7\x1b[{}A\r", st.reserved + 1);
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            buf.push_str("\x1b[1B\r");
        }
        buf.push_str("\x1b[2K");
        buf.push_str(line);
        buf.push_str("\x1b[0m");
    }
    buf.push_str("\x1b8");
    let mut out = io::stdout().lock();
    let _ = out.write_all(buf.as_bytes());
    let _ = out.flush();
}
