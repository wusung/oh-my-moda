//! `AskUserQuestion` 的畫面紀錄（SA-187）：作答摘要取代工具標頭與原始結果。

use serde_json::Value;

use super::file_preview::FilePreview;
use super::result::{print_rows, render_tool_result, Look};
use super::{interactive_tty, marker, render_tool_call};
use crate::prompt_text::visible_inline;
use crate::tool::ask_user_question::NAME;

/// 印出摘要；`rows` 為每題一列（不含項目符號）。非 TTY 不動作。
pub(crate) fn render_question_summary(title: &str, rows: &[String], failed: bool) {
    if !interactive_tty() {
        return;
    }
    let look = Look::current();
    marker::print_finished(title, Some(failed));
    print_rows(look, &summary_lines(look, rows));
}

/// 題目與答案來自模型與使用者：換行併成空格，控制字元改為可見。
fn summary_lines(look: Look, rows: &[String]) -> Vec<String> {
    let dot = if look.utf8 { "·" } else { "-" };
    rows.iter()
        .flat_map(|row| {
            let row = row.replace("\r\n", " ").replace(['\r', '\n'], " ");
            look.line(&format!("{dot} {}", visible_inline(&row)))
        })
        .collect()
}

/// 工具執行完。提問工具成功時摘要已由工具印出；失敗時補上標頭，照一般結果顯示。
pub(crate) fn render_outcome(tool_name: &str, args: &Value, raw: &str, is_error: bool, file: Option<FilePreview>) {
    if tool_name == NAME {
        if !is_error {
            return;
        }
        render_tool_call(tool_name, args);
    }
    render_tool_result(raw, is_error, file);
}

#[cfg(test)]
mod tests;
