//! 恢復會話時重播先前的對話（REQ-010 FR-010-16、18；SA-335）：格式與進行中相同，但工具不執行，
//! 標記直接以最後的顏色印出。

use serde_json::Value;

use super::result::{Look, display_text, print_rows, result_rows};
use super::{header, interactive_tty, marker, render_assistant_text};

/// 助手文字。
pub fn replay_assistant_text(text: &str) {
    render_assistant_text(text);
}

/// 一次工具呼叫與其結果。`result` 為（內容, 錯誤標記）；`None` 表示沒有結果，顯示 `Interrupted`。
pub fn replay_tool_call(name: &str, args: &Value, result: Option<(&str, bool)>) {
    if !interactive_tty() {
        return;
    }
    marker::print_finished(&header::header_line(name, args), result.map(|(_, is_error)| is_error));
    let look = Look::current();
    let rows = match result {
        Some((raw, is_error)) => result_rows(&display_text(raw), is_error, look),
        None => vec![look.muted("Interrupted")],
    };
    print_rows(look, &rows);
}
