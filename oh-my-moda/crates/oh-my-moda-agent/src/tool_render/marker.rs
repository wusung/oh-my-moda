//! 工具標頭的標記：執行中為次要色，結束後在原位改成成功色或錯誤色（REQ-315 FR-315-08）。
//!
//! 只在標頭正好是游標上方那一列時改：標頭印出之後有任何其他輸出就放棄，標記維持次要色。
//! 其他輸出由 [`terminal_output`] 計數；底部區的狀態由 UI 登記的重畫函式檢查。

use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use oh_my_moda_config::terminal_output;
use oh_my_moda_ui::theme::{Color, ColorDepth, Style};

use super::bullet_glyph;

/// 重畫游標上方那一列的第一格。參數是標記，以及標頭印出時的輸出次數；次數已變就不重畫。
type Repaint = fn(&str, u64);

static REPAINT: OnceLock<Repaint> = OnceLock::new();
static STATE: Mutex<State> = Mutex::new(State { running: None, after_tool: false });

struct State {
    /// 可以更新的標頭：印出當時的輸出次數。
    running: Option<u64>,
    /// 前一段輸出是工具呼叫，下一個標頭之前要空一列。
    after_tool: bool,
}

/// 登記重畫函式；沒有登記時標記不更新。只有第一次有效。
pub fn set_marker_repaint(repaint: Repaint) {
    let _ = REPAINT.set(repaint);
}

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn painted(color: Color, depth: ColorDepth) -> String {
    Style { foreground: Some(color), ..Style::default() }.paint(bullet_glyph(), depth)
}

/// 印出一列標頭；`text` 接在標記之後。
pub(super) fn print_header(text: &str, repaintable: bool) {
    let mut state = state();
    let gap = if state.after_tool { "\n" } else { "" };
    println!("{gap}{} {text}", painted(Color::Muted, ColorDepth::for_stdout()));
    let printed = terminal_output::note();
    *state = State { running: repaintable.then_some(printed), after_tool: true };
}

/// 工具結束：更新標記。必須在印出結果之前呼叫。
pub(super) fn settle(failed: bool) {
    let depth = ColorDepth::for_stdout();
    let running = state().running.take().filter(|_| depth != ColorDepth::None);
    if let (Some(printed), Some(repaint)) = (running, REPAINT.get()) {
        repaint(&painted(if failed { Color::Error } else { Color::Success }, depth), printed);
    }
}

/// 印出工具呼叫以外的對話內容之後呼叫。
pub(super) fn other_block() {
    *state() = State { running: None, after_tool: false };
    terminal_output::note();
}
