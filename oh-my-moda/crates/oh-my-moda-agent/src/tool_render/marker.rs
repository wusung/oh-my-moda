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
    /// 前一段輸出是工具呼叫或使用者訊息，下一個標頭之前要空一列。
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
    print(text, Color::Muted, repaintable);
}

/// 印出已結束的呼叫的標頭（重播）；`failed` 為 `None` 表示沒有結果。
pub(super) fn print_finished(text: &str, failed: Option<bool>) {
    print(text, failed.map_or(Color::Muted, |failed| if failed { Color::Error } else { Color::Success }), false);
}

fn print(text: &str, marker: Color, repaintable: bool) {
    let mut state = state();
    let gap = if state.after_tool { "\n" } else { "" };
    println!("{gap}{} {text}", painted(marker, ColorDepth::for_stdout()));
    let printed = terminal_output::note();
    *state = State { running: repaintable.then_some(printed), after_tool: true };
}

/// 工具結束：更新標記。必須在印出結果之前呼叫。
pub(super) fn settle(failed: bool) {
    let depth = ColorDepth::for_stdout();
    let running = state().running.take().filter(|_| depth != ColorDepth::None);
    if let (Some(printed), Some(repaint)) = (running, REPAINT.get()) {
        let marker = painted(if failed { Color::Error } else { Color::Success }, depth);
        // 與動畫、詢問共用同一個鎖：詢問期間不寫入（D-163）。
        oh_my_moda_ui::progress_line::unless_prompting(|| repaint(&marker, printed));
    }
}

/// 印出工具呼叫以外的對話內容之後呼叫。
pub(super) fn other_block() {
    *state() = State { running: None, after_tool: false };
    terminal_output::note();
}

/// 印出使用者訊息之後呼叫：接著的第一個標頭之前要空一列（REQ-315 FR-315-02）。
pub fn user_message_shown() {
    *state() = State { running: None, after_tool: true };
    terminal_output::note();
}

/// 登記在對話區顯示使用者訊息的函式；沒有登記時不做事。只有第一次有效。
static USER_ECHO: OnceLock<fn(&str)> = OnceLock::new();

/// 登記對話區使用者訊息顯示函式（CLI 的 [`bottom_bar::echo_user`]）；沒有登記時 `user_echo` 不做事。
pub fn set_user_echo(echo: fn(&str)) {
    let _ = USER_ECHO.set(echo);
}

/// 在對話區顯示使用者訊息；沒有登記時不做事（SA-355 commit 2 補正）。
pub fn user_echo(text: &str) {
    if let Some(echo) = USER_ECHO.get() {
        echo(text);
    }
}

/// 執行一個回合。結束、失敗或中斷（future 被丟棄）時都重設：之後印出的是最終回覆或使用者訊息，
/// 下一回合的第一個標頭之前不空列。`shown` 為否（子代理、`-p`）時不影響畫面狀態。
pub(crate) async fn turn<F: Future>(shown: bool, run: F) -> F::Output {
    let _reset = shown.then(|| Reset); // 不用 `then_some`：條件為否時它會丟棄 `Reset` 而觸發重設
    run.await
}

struct Reset;

impl Drop for Reset {
    fn drop(&mut self) {
        other_block();
    }
}
